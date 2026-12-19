use super::{internal, pool};
use leptos::prelude::ServerFnError;
use crate::event_visual::api::{DayCol, EventSummary, MonthDay, MonthView, WeekView};
use chrono::{Datelike, Duration, NaiveDate, Utc, Weekday};
/// Các cột cần hiển thị, theo thứ tự hiển thị (A=0, B=1, C=2, ...).
/// C=DATE, D=TIME, E=SỰ KIỆN, G=SẢNH, F=SỐ LƯỢNG KHÁCH
const COLS: [usize; 5] = [2, 3, 4, 6, 5];

// ---------------------------------------------------------------- Lịch tuần từ Google Sheet

/// true: "3/1/2026" là ngày 3 tháng 1 (kiểu Việt Nam). false: là tháng 3 ngày 1 (kiểu Mỹ).
const DATE_DAY_FIRST: bool = true;

const LABELS: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];

fn today_vn() -> NaiveDate {
    (Utc::now() + Duration::hours(7)).date_naive()
}

fn iso(d: NaiveDate) -> (i32, u32) {
    let w = d.iso_week();
    (w.year(), w.week())
}

fn fmt(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn clamp_week(year: i32, week: u32) -> (i32, u32) {
    let mut w = week.clamp(1, 53);
    while w > 1 && NaiveDate::from_isoywd_opt(year, w, Weekday::Mon).is_none() {
        w -= 1;
    }
    (year, w)
}

/// "3/1/2026" -> ngày. Trả None nếu không đọc được (ví dụ dòng tiêu đề).
fn parse_date(s: &str) -> Option<NaiveDate> {
    let mut it = s.trim().split(|c| c == '/' || c == '-' || c == '.');
    let a: u32 = it.next()?.trim().parse().ok()?;
    let b: u32 = it.next()?.trim().parse().ok()?;
    let y: i32 = it.next()?.trim().parse().ok()?;
    let (d, m) = if DATE_DAY_FIRST { (a, b) } else { (b, a) };
    NaiveDate::from_ymd_opt(y, m, d)
}

/// "18:00 - 22:00" -> số phút từ 0h của giờ bắt đầu (1080).
fn start_minutes(s: &str) -> Option<u32> {
    let first = s.trim().split(|c| c == '-' || c == '–').next()?;
    let mut it = first.trim().split(':');
    let h: u32 = it.next()?.trim().parse().ok()?;
    let m: u32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    Some(h * 60 + m)
}

// ---------------------------------------------------------------- Đồng bộ từ nguồn Google Sheet (Cài đặt)

/// Một dòng lịch Banquet đã đọc từ sheet (hoặc từ bảng `banquet_events`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BanquetRow {
    pub date: NaiveDate,
    pub time_text: String,
    pub start_minutes: i32,
    pub event_name: String,
    pub hall: String,
    pub guests: String,
}

/// Lấy đúng các cột cần dùng (xem `COLS`) từ dữ liệu thô của sheet và bỏ dòng trống.
pub fn pick_columns(values: Vec<Vec<String>>) -> Vec<Vec<String>> {
    values
        .into_iter()
        .map(|r| COLS.iter().map(|&i| r.get(i).cloned().unwrap_or_default()).collect())
        .filter(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()))
        .collect()
}

/// Đọc các dòng có ngày hợp lệ (dòng tiêu đề hoặc dòng không có ngày bị bỏ qua). Đầu vào là kết quả của `pick_columns`.
pub fn parse_rows(rows: &[Vec<String>]) -> Vec<BanquetRow> {
    let mut out = Vec::new();
    for r in rows {
        let cell = |i: usize| r.get(i).map(|s| s.trim()).unwrap_or("");
        let Some(date) = parse_date(cell(0)) else { continue };
        out.push(BanquetRow {
            date,
            time_text: cell(1).to_string(),
            start_minutes: start_minutes(cell(1)).unwrap_or(11 * 60) as i32,
            event_name: cell(2).to_string(),
            hall: cell(3).to_string(),
            guests: cell(4).to_string(),
        });
    }
    out
}

/// So dữ liệu trong sheet với dữ liệu đang có: dòng mới, dòng không đổi, dòng sẽ bị xóa (không còn trong sheet).
/// So theo tập nhiều phần tử: hai dòng giống hệt nhau vẫn tính là hai dòng.
#[derive(Debug, PartialEq)]
pub struct BanquetPlan {
    pub new: Vec<BanquetRow>,
    pub removed: Vec<BanquetRow>,
    pub unchanged: usize,
}

pub fn plan(existing: Vec<BanquetRow>, incoming: &[BanquetRow]) -> BanquetPlan {
    let mut pool: std::collections::HashMap<BanquetRow, usize> = std::collections::HashMap::new();
    for r in existing {
        *pool.entry(r).or_insert(0) += 1;
    }
    let mut new = Vec::new();
    let mut unchanged = 0;
    for r in incoming {
        match pool.get_mut(r) {
            Some(n) if *n > 0 => {
                *n -= 1;
                unchanged += 1;
            }
            _ => new.push(r.clone()),
        }
    }
    let mut removed = Vec::new();
    for (r, n) in pool {
        for _ in 0..n {
            removed.push(r.clone());
        }
    }
    new.sort();
    removed.sort();
    BanquetPlan { new, removed, unchanged }
}

fn short_text(r: &BanquetRow) -> String {
    let mut t = format!("{} · {}", r.time_text, r.event_name);
    if !r.hall.is_empty() {
        t.push_str(&format!(" · {}", r.hall));
    }
    t
}

/// Phạm vi các dòng `banquet_events` mà nguồn `$1` được so/xóa: dòng của chính nó, hoặc dòng không rõ nguồn
/// (NULL, nguồn đã xóa, nguồn không còn là loại banquet). Dòng của nguồn Banquet khác đang tồn tại (kể cả đang tắt)
/// không bao giờ bị đụng. Muốn "giữ mãi lịch của nguồn đã xóa" thì bỏ dòng `NOT EXISTS`.
/// `$2` = id của mọi nguồn loại banquet hiện có (đọc ở database chính trước: `banquet_events` thuộc nhóm "tiec", có
/// thể nằm ở database khác, nên không hỏi `sheet_sources` trong cùng câu lệnh).
const SCOPE_SQL: &str = "(source_id = $1 OR source_id IS NULL OR NOT (source_id = ANY($2::uuid[])))";

/// Xem trước (`commit = false`: không ghi gì) hoặc đồng bộ thật (`commit = true`: xóa rồi nạp lại phần lịch của
/// nguồn này trong `banquet_events`, trong một transaction). `values` là dữ liệu thô của sheet.
pub async fn run_rows(
    pool: &sqlx::PgPool,
    actor: sqlx::types::Uuid,
    src: &crate::server::sheet_sources::SheetSourceRow,
    values: Vec<Vec<String>>,
    commit: bool,
) -> Result<crate::api::sheet_sync::SyncPreview, crate::server::sheet_sync::db::SyncError> {
    run_rows_as(pool, actor, src, values, commit, false).await
}

/// `run_rows` that also says whether the scheduler started the run (only labels the stored problem list, TASK-182).
pub async fn run_rows_as(
    pool: &sqlx::PgPool,
    actor: sqlx::types::Uuid,
    src: &crate::server::sheet_sources::SheetSourceRow,
    values: Vec<Vec<String>>,
    commit: bool,
    auto: bool,
) -> Result<crate::api::sheet_sync::SyncPreview, crate::server::sheet_sync::db::SyncError> {
    let result = run_rows_inner(pool, actor, src, values, commit).await;
    crate::server::source_issues::record_outcome(pool, src, auto, commit, &result, &[]).await;
    result
}

async fn run_rows_inner(
    pool: &sqlx::PgPool,
    actor: sqlx::types::Uuid,
    src: &crate::server::sheet_sources::SheetSourceRow,
    values: Vec<Vec<String>>,
    commit: bool,
) -> Result<crate::api::sheet_sync::SyncPreview, crate::server::sheet_sync::db::SyncError> {
    use crate::api::sheet_sync::{SyncLine, SyncPreview, MAX_LIST};
    use crate::server::sheet_sync::db::SyncError;

    let incoming = parse_rows(&pick_columns(values));
    if incoming.is_empty() {
        return Err(SyncError::Blocked(
            "Không đọc được dòng nào có ngày hợp lệ trong sheet, giữ nguyên dữ liệu cũ.".to_string(),
        ));
    }
    // `pool` = database chính (nguồn, nhật ký). Bảng lịch thuộc nhóm "tiec": đọc/ghi ở database của nhóm; ghi thật thì
    // xin quyền ghi (bị từ chối khi nhóm đang chuyển dữ liệu: chỉ xem).
    let banquet_sources: Vec<sqlx::types::Uuid> =
        sqlx::query_scalar("SELECT id FROM sheet_sources WHERE kind = 'banquet'").fetch_all(pool).await?;
    let writer = if commit {
        Some(crate::server::databases::routing::writer_with("tiec", pool).map_err(SyncError::Blocked)?)
    } else {
        None
    };
    let data_pool = writer.as_ref().map(|w| w.pool.clone()).unwrap_or_else(|| crate::server::databases::routing::pool_or("tiec", pool));
    let log_in_tx = writer.as_ref().is_none_or(|w| w.on_main);
    let mut tx = data_pool.begin().await?;
    if !crate::server::sync_lock::try_xact(&mut tx, crate::server::sync_lock::SyncTarget::Banquet).await? {
        return Err(SyncError::Busy); // dropping tx rolls back
    }
    let existing_raw: Vec<(NaiveDate, String, i32, String, String, String, bool)> = sqlx::query_as(&format!(
        "SELECT event_date, time_text, start_minutes, event_name, hall, guests, \
         (source_id IS DISTINCT FROM $1) AS unknown FROM banquet_events WHERE {SCOPE_SQL}"
    ))
    .bind(src.id)
    .bind(&banquet_sources)
    .fetch_all(&mut *tx)
    .await?;
    let unknown_total = existing_raw.iter().filter(|r| r.6).count();
    let existing = existing_raw
        .into_iter()
        .map(|(date, time_text, start_minutes, event_name, hall, guests, _)| BanquetRow {
            date,
            time_text,
            start_minutes,
            event_name,
            hall,
            guests,
        })
        .collect();
    let plan = plan(existing, &incoming);

    if commit {
        sqlx::query(&format!("DELETE FROM banquet_events WHERE {SCOPE_SQL}"))
            .bind(src.id)
            .bind(&banquet_sources)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO banquet_events (source_id, event_date, time_text, start_minutes, event_name, hall, guests) \
             SELECT $1::uuid, u.* FROM UNNEST($2::date[], $3::text[], $4::int4[], $5::text[], $6::text[], $7::text[]) \
             AS u(event_date, time_text, start_minutes, event_name, hall, guests)",
        )
        .bind(src.id)
        .bind(incoming.iter().map(|r| r.date).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.time_text.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.start_minutes).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.event_name.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.hall.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.guests.clone()).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;
        let mut summary = format!(
            "Đồng bộ Banquet từ \"{}\": {} dòng, thêm {}, không đổi {}, xóa {}",
            src.label,
            incoming.len(),
            plan.new.len(),
            plan.unchanged,
            plan.removed.len()
        );
        if unknown_total > 0 {
            summary.push_str(&format!(", thay {unknown_total} dòng cũ chưa rõ nguồn"));
        }
        let log = sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) \
             VALUES ($1, 'sheet_source', $2, 'IMPORT', $3, $4)",
        )
        .bind(actor)
        .bind(src.id)
        .bind(summary)
        .bind(serde_json::json!({
            "kind": "banquet", "rows": incoming.len(), "new": plan.new.len(),
            "unchanged": plan.unchanged, "removed": plan.removed.len(),
            "unknown_replaced": unknown_total,
        }));
        if log_in_tx {
            // nhóm "tiec" ở database chính: lịch và nhật ký trong cùng một transaction như trước
            log.execute(&mut *tx).await?;
            tx.commit().await?;
        } else {
            // nhóm "tiec" ở database khác: ghi nhật ký (database chính) ngay sau khi lịch đã lưu
            tx.commit().await?;
            if let Err(e) = log.execute(pool).await {
                tracing::error!("đồng bộ Banquet: đã lưu lịch nhưng chưa ghi được nhật ký thay đổi: {e}");
            }
        }
        drop(writer);
    } else {
        tx.rollback().await?;
    }

    let message = if commit {
        let mut m = format!(
            "Đã đồng bộ {} dòng Banquet: thêm {}, không đổi {}, xóa {}",
            incoming.len(),
            plan.new.len(),
            plan.unchanged,
            plan.removed.len()
        );
        if unknown_total > 0 {
            m.push_str(&format!(" (gồm {unknown_total} dòng lịch cũ chưa rõ nguồn được thay)"));
        }
        m
    } else {
        String::new()
    };
    Ok(SyncPreview {
        ok: true,
        message,
        committed: commit,
        kind: "banquet".to_string(),
        label: src.label.clone(),
        total_rows: incoming.len(),
        new_rows: plan.new.len(),
        unchanged_rows: plan.unchanged,
        new_items: plan
            .new
            .iter()
            .take(MAX_LIST)
            .map(|r| SyncLine { code: r.date.format("%d/%m/%Y").to_string(), text: short_text(r) })
            .collect(),
        not_in_sheet: plan
            .removed
            .iter()
            .take(MAX_LIST)
            .map(|r| format!("{} {}", r.date.format("%d/%m/%Y"), r.event_name))
            .collect(),
        not_in_sheet_total: plan.removed.len(),
        issues: if unknown_total > 0 {
            vec![crate::api::sheet_sync::IssueDto {
                line: 0,
                severity: "WARNING".into(),
                message: format!(
                    "Có {unknown_total} dòng lịch cũ chưa rõ thuộc nguồn nào (đồng bộ trước bản cập nhật, hoặc của nguồn đã xóa). \
                     Đồng bộ nguồn này sẽ thay chúng bằng dữ liệu của sheet này. Nếu còn nguồn Banquet khác, hãy đồng bộ cả nguồn đó."
                ),
                ..Default::default()
            }]
        } else {
            Vec::new()
        },
        ..Default::default()
    })
}

/// Hàm dùng cho server function: kiểm quyền ADMIN, tìm nguồn loại `banquet`, đọc sheet rồi chạy `run_rows`.
pub async fn run_for_source(source_id: String, commit: bool) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    use crate::api::sheet_sync::SyncPreview;
    use crate::server::sheet_sync::db::{fetch, SyncError};
    use crate::server::{db, sheet_sources};

    let Ok(me) = crate::api::auth::require_admin().await else {
        return Ok(SyncPreview::blocked("Chỉ quản trị viên được thực hiện thao tác này"));
    };
    let Ok(id) = sqlx::types::Uuid::parse_str(source_id.trim()) else {
        return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ"));
    };
    let pool = db::pool();
    let src = match sheet_sources::get(pool, id).await {
        Ok(Some(s)) => s,
        Ok(None) => return Ok(SyncPreview::blocked("Không tìm thấy nguồn")),
        Err(e) => return Err(internal(e)),
    };
    if src.kind != "banquet" {
        return Ok(SyncPreview::blocked("Nguồn này không phải lịch Banquet"));
    }
    if !src.is_active {
        return Ok(SyncPreview::blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ."));
    }
    let values = match fetch(&src).await {
        Ok(v) => v,
        Err(SyncError::Blocked(m)) => {
            crate::server::source_issues::record_unreadable(pool, &src, false, commit, &m).await;
            return Ok(SyncPreview::blocked(m));
        }
        Err(SyncError::Db(e)) => return Err(internal(e)),
        Err(SyncError::Busy) => return Ok(SyncPreview::blocked(SyncError::Busy.to_string())),
    };
    crate::server::source_issues::ensure_gid(pool, &src, false).await;
    let result = run_rows(pool, me.id, &src, values, commit).await;
    if commit {
        match &result {
            Ok(p) if p.ok => crate::server::sync_schedule::record(pool, id, true, &format!("{} mới, {} cập nhật, {} giữ nguyên, {} lỗi", p.new_rows, p.updated_rows, p.unchanged_rows, p.error_rows), false).await,
            Ok(p) => crate::server::sync_schedule::record(pool, id, false, &p.message, false).await,
            Err(SyncError::Blocked(m)) => crate::server::sync_schedule::record(pool, id, false, m, false).await,
            Err(SyncError::Db(_)) | Err(SyncError::Busy) => {}
        }
    }
    match result {
        Ok(p) => Ok(p),
        Err(SyncError::Blocked(m)) => Ok(SyncPreview::blocked(m)),
        Err(SyncError::Busy) => Ok(SyncPreview::blocked(SyncError::Busy.to_string())),
        Err(SyncError::Db(e)) => Err(internal(e)),
    }
}

/// Dựng lịch tuần từ bảng banquet_events (đã đồng bộ từ sheet).
pub async fn week_view_db(year: Option<i32>, week: Option<u32>) -> Result<WeekView, ServerFnError> {
    let today = today_vn();
    let (cy, cw) = iso(today);
    let (year, week) = match (year, week) {
        (Some(y), Some(w)) if (2000..=2100).contains(&y) => clamp_week(y, w),
        _ => (cy, cw),
    };
    let monday = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon)
        .ok_or_else(|| ServerFnError::new("Tuần không hợp lệ."))?;
    let sunday = monday + Duration::days(6);

    let days = (0..7)
        .map(|i| {
            let d = monday + Duration::days(i);
            DayCol {
                date: d.format("%Y-%m-%d").to_string(),
                label: LABELS[i as usize].to_string(),
                display: fmt(d),
            }
        })
        .collect();

    let pool = pool();
    let rows: Vec<(NaiveDate, String, i32, String, String, String)> = sqlx::query_as(
        "SELECT event_date, time_text, start_minutes, event_name, hall, guests \
         FROM banquet_events WHERE event_date BETWEEN $1 AND $2 \
         ORDER BY event_date, start_minutes, id",
    )
    .bind(monday)
    .bind(sunday)
    .fetch_all(&pool)
    .await
    .map_err(internal)?;

    let events = rows
        .into_iter()
        .enumerate()
        .map(|(idx, (date, time_text, mins, name, hall, guests))| {
            let slot = if mins < 14 * 60 + 30 { 11 } else { 18 };
            let location = if guests.is_empty() {
                hall
            } else {
                format!("{hall} · {guests} khách")
            };
            EventSummary {
                id: idx as i64,
                date: date.format("%Y-%m-%d").to_string(),
                slot,
                event_type: time_text,
                event_name: name,
                location,
            }
        })
        .collect();

    Ok(WeekView {
        year,
        week,
        today: today.format("%Y-%m-%d").to_string(),
        days,
        events,
        prev_week: iso(monday - Duration::days(7)),
        next_week: iso(monday + Duration::days(7)),
        prev_year: clamp_week(year - 1, week),
        next_year: clamp_week(year + 1, week),
    })
}

/// Số khách ở đầu chuỗi ("80", "1.200", "150 khách"); không đọc được thì 0.
pub fn parse_guests(s: &str) -> i64 {
    let run: String = s
        .trim()
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .filter(|c| c.is_ascii_digit())
        .collect();
    run.parse().unwrap_or(0)
}

/// Tiệc bắt đầu trước 14:30 là SÁNG, còn lại là CHIỀU (cùng quy tắc chia buổi của lịch tuần Banquet).
const MORNING_BEFORE_MINUTES: i32 = 14 * 60 + 30;

/// Gộp các tiệc (ngày, phút bắt đầu, sảnh, khách) của một tháng thành số liệu từng ngày. Hàm thuần, không đụng database.
pub fn aggregate_month(year: i32, month: u32, today: NaiveDate, rows: &[(NaiveDate, i32, String, String)]) -> Option<MonthView> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let next_first = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(year, month + 1, 1)? };
    let days_in_month = (next_first - first).num_days() as u32;
    let prev_first = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
    let mut days: Vec<MonthDay> = Vec::new();
    for day in 1..=days_in_month {
        let date = NaiveDate::from_ymd_opt(year, month, day)?;
        let of_day: Vec<&(NaiveDate, i32, String, String)> = rows.iter().filter(|r| r.0 == date).collect();
        if of_day.is_empty() {
            continue;
        }
        let mut halls: Vec<(String, i64)> = Vec::new();
        for r in &of_day {
            let hall = r.2.trim().to_uppercase();
            if hall.is_empty() {
                continue;
            }
            match halls.iter_mut().find(|h| h.0 == hall) {
                Some(h) => h.1 += 1,
                None => halls.push((hall, 1)),
            }
        }
        halls.sort_by(|a, b| b.1.cmp(&a.1)); // sắp ổn định: cùng số tiệc thì giữ thứ tự xuất hiện
        let morning = of_day.iter().filter(|r| r.1 < MORNING_BEFORE_MINUTES).count() as i64;
        days.push(MonthDay {
            day,
            events: of_day.len() as i64,
            guests: of_day.iter().map(|r| parse_guests(&r.3)).sum(),
            morning,
            afternoon: of_day.len() as i64 - morning,
            halls,
            iso_week: iso(date),
        });
    }
    Some(MonthView {
        year,
        month,
        today: today.format("%Y-%m-%d").to_string(),
        first_weekday: first.weekday().num_days_from_monday(),
        days_in_month,
        total_events: days.iter().map(|d| d.events).sum(),
        total_guests: days.iter().map(|d| d.guests).sum(),
        days,
        prev: prev_first,
        next: (next_first.year(), next_first.month()),
    })
}

/// Lịch tháng từ bảng banquet_events. Không truyền năm/tháng (hoặc ngoài khoảng cho phép) thì lấy tháng hiện tại (giờ Việt Nam).
pub async fn month_view(year: Option<i32>, month: Option<u32>) -> Result<MonthView, ServerFnError> {
    let today = today_vn();
    let (year, month) = match (year, month) {
        (Some(y), Some(m)) if (2000..=2100).contains(&y) && (1..=12).contains(&m) => (y, m),
        _ => (today.year(), today.month()),
    };
    let first = NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(|| ServerFnError::new("Tháng không hợp lệ."))?;
    let last = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) }
        .and_then(|d| d.pred_opt())
        .ok_or_else(|| ServerFnError::new("Tháng không hợp lệ."))?;
    let rows: Vec<(NaiveDate, i32, String, String)> = sqlx::query_as(
        "SELECT event_date, start_minutes, hall, guests FROM banquet_events \
         WHERE event_date BETWEEN $1 AND $2 ORDER BY event_date, start_minutes, id",
    )
    .bind(first)
    .bind(last)
    .fetch_all(&pool())
    .await
    .map_err(internal)?;
    aggregate_month(year, month, today, &rows).ok_or_else(|| ServerFnError::new("Tháng không hợp lệ."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn br(date: (i32, u32, u32), name: &str) -> BanquetRow {
        BanquetRow {
            date: NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap(),
            time_text: "11:00".into(),
            start_minutes: 660,
            event_name: name.into(),
            hall: String::new(),
            guests: String::new(),
        }
    }

    #[test]
    fn picks_columns_and_skips_blank_rows() {
        // Cột C=2 DATE, D=3 TIME, E=4 SỰ KIỆN, F=5 KHÁCH, G=6 SẢNH -> [DATE, TIME, SỰ KIỆN, SẢNH, KHÁCH]
        let raw = vec![cells(&["", "", "3/1/2026", "11:00", "Tiệc", "80", "Sảnh 1"]), cells(&["x", "y"])];
        let rows = pick_columns(raw);
        assert_eq!(rows, vec![cells(&["3/1/2026", "11:00", "Tiệc", "Sảnh 1", "80"])]);
    }

    #[test]
    fn parse_skips_header_and_reads_vietnamese_dates() {
        let rows = vec![
            cells(&["DATE", "TIME", "SỰ KIỆN", "SẢNH", "KHÁCH"]),
            cells(&["3/1/2026", "18:30 - 22:00", "Tiệc A", "Sảnh 1", "80"]),
        ];
        let parsed = parse_rows(&rows);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].date, NaiveDate::from_ymd_opt(2026, 1, 3).unwrap());
        assert_eq!(parsed[0].start_minutes, 18 * 60 + 30);
        assert_eq!(parsed[0].hall, "Sảnh 1");
    }

    #[test]
    fn guests_are_read_from_the_start_of_the_text() {
        assert_eq!(parse_guests("80"), 80);
        assert_eq!(parse_guests(" 1.200 khách"), 1200);
        assert_eq!(parse_guests("khoảng 150"), 150);
        assert_eq!(parse_guests(""), 0);
        assert_eq!(parse_guests("n/a"), 0);
    }

    #[test]
    fn month_view_counts_events_guests_slots_and_halls() {
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        let rows = vec![
            (d(12, 12), 11 * 60, "Nora".to_string(), "300".to_string()),
            (d(12, 12), 18 * 60, "Nora".to_string(), "250".to_string()),
            (d(12, 12), 18 * 60 + 30, "Felix".to_string(), "100".to_string()),
            (d(12, 20), 14 * 60 + 30, "Felix".to_string(), "".to_string()),
        ];
        let v = aggregate_month(2026, 12, d(12, 12), &rows).unwrap();
        assert_eq!((v.first_weekday, v.days_in_month), (1, 31)); // 01/12/2026 là Thứ 3
        assert_eq!((v.total_events, v.total_guests), (4, 650));
        assert_eq!(v.days.len(), 2);
        let a = &v.days[0];
        assert_eq!((a.day, a.events, a.guests, a.morning, a.afternoon), (12, 3, 650, 1, 2));
        assert_eq!(a.halls, vec![("NORA".to_string(), 2), ("FELIX".to_string(), 1)]);
        let b = &v.days[1];
        assert_eq!((b.events, b.guests, b.morning, b.afternoon), (1, 0, 0, 1)); // đúng 14:30 là CHIỀU
        assert_eq!((v.prev, v.next), ((2026, 11), (2027, 1)));
    }

    #[test]
    fn month_view_wraps_january_back_to_december() {
        let today = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
        let v = aggregate_month(2026, 1, today, &[]).unwrap();
        assert_eq!((v.prev, v.next), ((2025, 12), (2026, 2)));
        assert!(v.days.is_empty());
    }

    #[test]
    fn plan_counts_new_unchanged_removed() {
        let a = br((2026, 1, 3), "A");
        let b = br((2026, 1, 4), "B");
        let c = br((2026, 1, 5), "C");
        let p = plan(vec![a.clone(), b.clone()], &[a.clone(), c.clone()]);
        assert_eq!(p, BanquetPlan { new: vec![c], removed: vec![b], unchanged: 1 });
    }

    #[test]
    fn plan_treats_duplicates_as_separate_rows() {
        let a = br((2026, 1, 3), "A");
        let p = plan(vec![a.clone()], &[a.clone(), a.clone()]);
        assert_eq!((p.new.len(), p.unchanged, p.removed.len()), (1, 1, 0));
    }
}

/// Tiệc từ hôm nay đến hết `days` ngày (tối đa 14), gộp tuần hiện tại và tuần kế tiếp, sắp theo ngày rồi buổi.
pub async fn upcoming(days: i32) -> Result<Vec<EventSummary>, ServerFnError> {
    let days = i64::from(days.clamp(1, 14));
    let cur = week_view_db(None, None).await?;
    let next = week_view_db(Some(cur.next_week.0), Some(cur.next_week.1)).await?;
    let from = cur.today.clone();
    let to = NaiveDate::parse_from_str(&from, "%Y-%m-%d")
        .map(|d| (d + Duration::days(days)).format("%Y-%m-%d").to_string())
        .map_err(internal)?;
    let mut events: Vec<EventSummary> = cur
        .events
        .into_iter()
        .chain(next.events)
        .filter(|e| e.date >= from && e.date < to)
        .collect();
    events.sort_by(|a, b| a.date.cmp(&b.date).then(a.slot.cmp(&b.slot)).then(a.id.cmp(&b.id)));
    Ok(events)
}
