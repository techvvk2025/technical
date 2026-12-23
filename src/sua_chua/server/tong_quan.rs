//! Số liệu trang Tổng quan MAINTENANCE REQUIRED. Quyền xem và nhóm trạng thái dùng chung với danh sách (`repo.rs`).

use super::repo::{self, Actor};
use super::service;
use crate::components::ui::day::Day;
use crate::components::ui::tong_quan::due_label;
use crate::components::ui::{OverviewRow, TodoItem, Tone};
use crate::server::auth::users::AuthUser;
use crate::sua_chua::api::{RepairFilter, RepairItem, RepairOverview, TAB_WAITING};
use crate::sua_chua::logic;
use chrono::{NaiveDate, NaiveDateTime};
use leptos::prelude::ServerFnError;
use sqlx::PgPool;

const ROWS_MAX: i64 = crate::components::ui::tong_quan::ROWS_MAX;

pub async fn load(main: &PgPool, a: &Actor, f: &RepairFilter, today: NaiveDate) -> Result<RepairOverview, sqlx::Error> {
    let waiting_tab = RepairFilter { tab: TAB_WAITING.to_string(), ..Default::default() };
    let (sum, closed, pending, (new_total, new)) = tokio::try_join!(
        repo::summary(main, a),
        repo::closed_count(main, a, f),
        repo::export_items(main, a, &waiting_tab, ROWS_MAX),
        repo::reported_items(main, a, f, ROWS_MAX),
    )?;
    let period = repo::period_of(f);
    Ok(RepairOverview {
        waiting: sum.waiting,
        in_progress: sum.in_progress,
        pending_approval: sum.pending_approval,
        ky: period.map(|p| p.ky.label()).unwrap_or_default(),
        label: period.map(|p| p.label()).unwrap_or_default(),
        closed,
        pending_rows: pending.iter().map(|i| OverviewRow { cells: vec![i.code.clone(), content(i), i.location.clone(), i.claimer.clone().unwrap_or_default(), status(i)], tone: tone(&i.status), href: None }).collect(),
        new_total,
        new_rows: new.iter().map(|i| OverviewRow { cells: vec![i.code.clone(), content(i), i.department.clone(), status(i), when(&i.reported_at, today)], tone: tone(&i.status), href: None }).collect(),
    })
}

/// Ô "Cần xử lý hôm nay": mỗi phiếu một dòng, Quá hạn được ưu tiên hơn Chờ xử lý / Đang chờ duyệt.
pub async fn viec_hom_nay(user: &AuthUser, kinds: &[&str]) -> Result<Vec<TodoItem>, ServerFnError> {
    let tabs = service::open_items(user, 5000).await?;
    let today = crate::server::auto_plan::today_vn();
    let tab_kinds = ["suachua.open", "", "suachua.waiting"];
    Ok(tabs.iter().zip(tab_kinds).flat_map(|(items, k)| items.iter().filter_map(move |i| todo(i, k, kinds, today))).collect())
}

/// Bong bóng thông báo: số phiếu được xem có thay đổi do người khác làm sau `tu`.
pub async fn bong_bong(user: &AuthUser, tu: chrono::DateTime<chrono::Utc>) -> Result<i64, ServerFnError> {
    let main = crate::server::db::pool();
    let loi = |e: sqlx::Error| ServerFnError::new(e.to_string());
    repo::dem_moi(main, &service::actor(user).await.map_err(loi)?, tu).await.map_err(loi)
}

fn todo(i: &RepairItem, tab_kind: &str, kinds: &[&str], today: NaiveDate) -> Option<TodoItem> {
    let due = NaiveDateTime::parse_from_str(&i.reported_at, "%d/%m/%Y %H:%M").ok()? + chrono::Duration::days(logic::limit_days(&i.priority));
    let (status, tone) = if i.age_level == 2 && kinds.contains(&"suachua.overdue") {
        let days = (today - due.date()).num_days();
        (if days > 0 { format!("Quá hạn {days} ngày") } else { "Quá hạn".to_string() }, Tone::Late)
    } else if kinds.contains(&tab_kind) {
        (if tab_kind == "suachua.open" { "Chờ xử lý".to_string() } else { status(i) }, tone(&i.status))
    } else {
        return None;
    };
    Some(TodoItem {
        at: due.format("%Y-%m-%d %H:%M").to_string(),
        work: content(i),
        due: due_label(Day::from(due.date()), Day::from(today)),
        status,
        tone,
        href: Some("/sua-chua".into()),
    })
}

fn status(i: &RepairItem) -> String {
    logic::status_text(&i.status, i.confirm_status.as_deref(), i.pending.as_deref())
}

/// "Tên thiết bị / chỗ hỏng · mô tả".
fn content(i: &RepairItem) -> String {
    [i.target.trim(), i.description.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn tone(status: &str) -> Tone {
    match status {
        "OPEN" => Tone::Warn,
        "PROPOSE_SCRAP" => Tone::Late,
        "IN_PROGRESS" | "DONE" => Tone::Ok,
        _ => Tone::Plain,
    }
}

/// "dd/mm/yyyy HH:MM" -> hôm nay "HH:MM", năm nay "dd/mm", năm khác "dd/mm/yyyy".
fn when(full: &str, today: NaiveDate) -> String {
    let (date, time) = full.split_once(' ').unwrap_or((full, ""));
    if date == today.format("%d/%m/%Y").to_string() {
        time.to_string()
    } else {
        date.strip_suffix(&today.format("/%Y").to_string()).unwrap_or(date).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viec_qua_han_va_theo_loai() {
        let t = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let i = |priority: &str, status: &str, at: &str, age_level| RepairItem { target: "Máy".into(), priority: priority.into(), status: status.into(), reported_at: at.into(), age_level, ..item() };
        let run = |i: &RepairItem, tab: &str, k: &[&str]| todo(i, tab, k, t).map(|x| (x.due, x.status));
        let old = i("WEEKLY", "OPEN", "14/12/2026 09:00", 2);
        assert_eq!(run(&old, "suachua.open", &["suachua.overdue", "suachua.open"]), Some(("21/12".into(), "Quá hạn 2 ngày".into())));
        assert_eq!(run(&old, "suachua.open", &["suachua.open"]), Some(("21/12".into(), "Chờ xử lý".into())));
        assert_eq!(run(&i("URGENT", "IN_PROGRESS", "22/12/2026 09:00", 2), "", &["suachua.overdue"]), Some(("Hôm nay".into(), "Quá hạn".into())));
        assert_eq!(run(&i("MONTHLY", "WAITING_PARTS", "20/12/2026 09:00", 0), "suachua.waiting", &["suachua.overdue"]), None);
        assert_eq!(run(&i("MONTHLY", "WAITING_PARTS", "20/12/2026 09:00", 0), "suachua.waiting", &["suachua.waiting"]), Some(("19/01/2027".into(), "Thiếu vật tư".into())));
    }

    fn item() -> RepairItem {
        RepairItem { id: String::new(), code: String::new(), target: String::new(), equipment_code: None, category: String::new(), location: String::new(), description: String::new(), quantity: 1, unit: String::new(), priority: String::new(), status: String::new(), confirm_status: None, department: String::new(), requester: String::new(), reported_at: String::new(), claimer: None, claimed_at: None, closed_at: None, age_level: 0, photos: 0, pending: None, assigner: None, reply: None, allowed: Default::default(), can_detail: false }
    }

    #[test]
    fn luc_bao_ghi_gon() {
        let t = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        assert_eq!(when("23/12/2026 09:12", t), "09:12");
        assert_eq!(when("13/12/2026 09:12", t), "13/12");
        assert_eq!(when("23/12/2025 09:12", t), "23/12/2025");
    }
}
