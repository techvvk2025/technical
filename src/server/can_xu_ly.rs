//! Ô "Cần xử lý hôm nay" ở Trang chủ: gom việc từng ứng dụng (mỗi gói tự tính việc của mình), sắp xếp, cài đặt.
//! Một ứng dụng lỗi thì các ứng dụng khác vẫn hiện; tên ứng dụng lỗi chỉ gửi cho Admin.

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;
use serde_json::json;
use sqlx::PgPool;

use crate::api::auth::feature_allowed;
use crate::api::can_xu_ly::{TodoApp, TodoBox, TodoSettings, ROW_COUNT_MAX, TODO_APPS};
use crate::components::ui::day::Day;
use crate::components::ui::tong_quan::{due_label, ROWS_MAX};
use crate::components::ui::{OverviewRow, Period, PeriodQuery, TodoItem, Tone};
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::{self, Device};
use crate::server::db;
use crate::server::maintenance_summary::{self, Job, JobState};

fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

pub async fn load(user: &AuthUser) -> Result<Option<TodoBox>, ServerFnError> {
    let s = settings().await?;
    let mut allowed: Vec<bool> = Vec::new();
    for a in TODO_APPS {
        allowed.push(feature_allowed(user, a.feature).await?);
    }
    if !allowed.contains(&true) {
        return Ok(None);
    }
    let kinds = |key: &str| -> Vec<&'static str> {
        TODO_APPS.iter().zip(&allowed).filter(|(a, ok)| a.key == key && **ok).flat_map(|(a, _)| s.kinds_of(a)).collect()
    };
    let (k_maintenance, k_repairs, k_events, k_records) = (kinds("maintenance"), kinds("suachua"), kinds("events"), kinds("hoso"));
    let (maintenance, repairs, events, records) = tokio::join!(
        async {
            if k_maintenance.is_empty() { Ok(Vec::new()) } else { maintenance_items(db::pool(), &k_maintenance).await.map_err(db_error) }
        },
        async {
            if k_repairs.is_empty() { Ok(Vec::new()) } else { crate::sua_chua::api::viec_hom_nay(user, &k_repairs).await }
        },
        async {
            if k_events.is_empty() { Ok(Vec::new()) } else { crate::event_visual::api::viec_hom_nay(&k_events).await }
        },
        async {
            if k_records.is_empty() { Ok(Vec::new()) } else { crate::ho_so::api::viec_hom_nay(&k_records).await }
        },
    );
    let mut groups: Vec<(&TodoApp, Vec<TodoItem>)> = Vec::new();
    let mut failed = Vec::new();
    for (app, result) in TODO_APPS.iter().zip([maintenance, repairs, events, records]) {
        match result {
            Ok(items) => groups.push((app, items)),
            Err(e) => {
                tracing::warn!("can_xu_ly: {}: {e}", app.key);
                failed.push(app.name.to_string());
            }
        }
    }
    let (total, rows) = arrange(groups, s.by_app);
    Ok(Some(TodoBox { row_count: s.row_count.clamp(1, ROW_COUNT_MAX) as usize, total, rows, failed: if user.role.is_admin() { failed } else { Vec::new() } }))
}

/// Theo hạn: hạn sớm nhất (trễ lâu nhất) lên đầu. Theo ứng dụng: giữ thứ tự ứng dụng, trong mỗi ứng dụng theo hạn.
fn arrange(groups: Vec<(&TodoApp, Vec<TodoItem>)>, by_app: bool) -> (i64, Vec<OverviewRow>) {
    let mut all: Vec<(usize, &str, TodoItem)> =
        groups.into_iter().enumerate().flat_map(|(i, (app, items))| items.into_iter().map(move |t| (i, app.name, t))).collect();
    all.sort_by(|a, b| (if by_app { a.0.cmp(&b.0) } else { std::cmp::Ordering::Equal }).then_with(|| a.2.at.cmp(&b.2.at)).then(a.0.cmp(&b.0)));
    let total = all.len() as i64;
    let rows = all
        .into_iter()
        .take(ROWS_MAX as usize)
        .map(|(_, app, t)| OverviewRow { cells: vec![app.to_string(), t.work, t.due, t.status], tone: t.tone, href: t.href })
        .collect();
    (total, rows)
}

/// Việc bảo trì chưa làm của tháng này: đúng các việc của ô số "Trễ hạn" ở thẻ Bảo trì.
async fn maintenance_items(pool: &PgPool, kinds: &[&str]) -> Result<Vec<TodoItem>, sqlx::Error> {
    let today = auto_plan::today_vn();
    let period: Period = PeriodQuery::default().resolve(Day::from(today));
    let months = maintenance_summary::month_cells(period);
    let (Some(first), Some(last)) = (months.first(), months.last()) else { return Ok(Vec::new()) };
    let devices = auto_plan::load_devices(pool, "", "", first.0, last.1).await?;
    let jobs = maintenance_summary::period_jobs(&devices, &months, today);
    Ok(maintenance_todo(&devices, &jobs, kinds, today))
}

/// Hạn đúng hôm nay ghi "Đến hạn hôm nay" (người dùng chọn 3a, 23/12/2026); số đếm Trễ hạn ở nơi khác giữ nguyên.
fn maintenance_todo(devices: &[Device], jobs: &[Job], kinds: &[&str], today: NaiveDate) -> Vec<TodoItem> {
    jobs.iter()
        .filter(|j| j.state == JobState::Late)
        .filter_map(|j| devices.get(j.device).map(|d| (d, j.date)))
        .filter(|(_, date)| kinds.contains(if *date == today { &"maintenance.today" } else { &"maintenance.late" }))
        .map(|(d, date)| {
            let days = (today - date).num_days();
            let (status, tone) = if days <= 0 { ("Đến hạn hôm nay".to_string(), Tone::Warn) } else { (format!("Trễ hạn {days} ngày"), Tone::Late) };
            TodoItem {
                at: date.to_string(),
                work: format!("{} · {}", d.name, d.code),
                due: due_label(Day::from(date), Day::from(today)),
                status,
                tone,
                href: Some("/bao-tri/tong-quan".into()),
            }
        })
        .collect()
}

pub async fn settings() -> Result<TodoSettings, ServerFnError> {
    read(db::pool()).await.map_err(db_error)
}

async fn read(pool: &PgPool) -> Result<TodoSettings, sqlx::Error> {
    let row: Option<(i32, bool, Vec<String>, Vec<String>)> =
        sqlx::query_as("SELECT row_count, by_app, kinds, apps_off FROM home_todo_settings WHERE id = 1").fetch_optional(pool).await?;
    Ok(row.map(|(row_count, by_app, kinds, apps_off)| TodoSettings { row_count, by_app, kinds, apps_off }).unwrap_or_default())
}

/// Chỉ giữ khóa có trong danh mục.
fn clean(row_count: i32, by_app: bool, kinds: &str, apps_off: &str) -> Result<TodoSettings, String> {
    if !(1..=ROW_COUNT_MAX).contains(&row_count) {
        return Err(format!("Số dòng hiển thị từ 1 đến {ROW_COUNT_MAX}."));
    }
    let picked = |raw: &str, key: &str| raw.split(',').any(|k| k.trim() == key);
    Ok(TodoSettings {
        row_count,
        by_app,
        kinds: TODO_APPS.iter().flat_map(|a| a.kinds).map(|k| k.0).filter(|k| picked(kinds, k)).map(String::from).collect(),
        apps_off: TODO_APPS.iter().map(|a| a.key).filter(|k| picked(apps_off, k)).map(String::from).collect(),
    })
}

pub async fn save(user: &AuthUser, row_count: i32, by_app: bool, kinds: &str, apps_off: &str) -> Result<(), ServerFnError> {
    let after = clean(row_count, by_app, kinds, apps_off).map_err(ServerFnError::new)?;
    write(db::pool(), user.id, &after).await.map_err(db_error)
}

async fn write(pool: &PgPool, actor: sqlx::types::Uuid, after: &TodoSettings) -> Result<(), sqlx::Error> {
    let before = read(pool).await?;
    if before == *after {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO home_todo_settings (id, row_count, by_app, kinds, apps_off, updated_by) VALUES (1, $1, $2, $3, $4, $5) \
         ON CONFLICT (id) DO UPDATE SET row_count = EXCLUDED.row_count, by_app = EXCLUDED.by_app, kinds = EXCLUDED.kinds, \
             apps_off = EXCLUDED.apps_off, updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(after.row_count)
    .bind(after.by_app)
    .bind(&after.kinds)
    .bind(&after.apps_off)
    .bind(actor)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', 'Sửa cài đặt ô \"Cần xử lý hôm nay\"', $2, $3)",
    )
    .bind(actor)
    .bind(json!(before))
    .bind(json!(after))
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(at: &str) -> TodoItem {
        TodoItem { at: at.into(), work: at.into(), due: String::new(), status: String::new(), tone: Tone::Plain, href: None }
    }

    #[test]
    fn sap_xep_theo_han_hoac_theo_ung_dung() {
        let groups = || vec![(&TODO_APPS[0], vec![item("2026-12-20"), item("2026-12-01")]), (&TODO_APPS[3], vec![item("2026-12-10"), item("2025-01-01")])];
        let order = |by_app| arrange(groups(), by_app).1.into_iter().map(|r| r.cells[1].clone()).collect::<Vec<_>>();
        assert_eq!(order(false), ["2025-01-01", "2026-12-01", "2026-12-10", "2026-12-20"]);
        assert_eq!(order(true), ["2026-12-01", "2026-12-20", "2025-01-01", "2026-12-10"]);
        let many = vec![(&TODO_APPS[0], (0..350).map(|_| item("2026-12-01")).collect())];
        let (total, rows) = arrange(many, false);
        assert_eq!((total, rows.len()), (350, 300), "tổng số thật dù chỉ gửi 300 dòng");
    }

    #[test]
    fn bao_tri_hom_nay_va_tre_han() {
        let d = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let device = Device { id: "1".into(), code: "AHU-03".into(), name: "Dàn lạnh".into(), group_name: String::new(), type_label: None, frequency_label: String::new(), frequency_months: 1, last: None, dates: vec![] };
        let job = |date, state| Job { device: 0, month: 0, date, state };
        let jobs = [job(d(23), JobState::Late), job(d(19), JobState::Late), job(d(28), JobState::Upcoming), job(d(1), JobState::Done)];
        let run = |k: &[&str]| maintenance_todo(&[device.clone()], &jobs, k, d(23)).into_iter().map(|t| (t.due, t.status)).collect::<Vec<_>>();
        assert_eq!(run(&["maintenance.today"]), [("Hôm nay".to_string(), "Đến hạn hôm nay".to_string())]);
        assert_eq!(run(&["maintenance.late"]), [("19/12".to_string(), "Trễ hạn 4 ngày".to_string())]);
        assert_eq!(run(&["maintenance.late", "maintenance.today"]).len(), 2);
    }

    #[test]
    fn cai_dat_chi_nhan_khoa_trong_danh_muc() {
        let s = clean(10, true, "hoso.soon,xyz, maintenance.late", "events,abc").unwrap();
        assert_eq!((s.kinds, s.apps_off), (vec!["maintenance.late".to_string(), "hoso.soon".into()], vec!["events".to_string()]));
        assert!(clean(5, false, "", "").unwrap().kinds.is_empty());
        assert!(clean(0, false, "", "").is_err() && clean(51, false, "", "").is_err());
    }
}
