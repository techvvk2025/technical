//! Lịch sử sửa chữa: gộp `repair_log_entries` (sheet + nhập tay) với phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị
//! (`facility_repairs.status = 'DONE' AND equipment_id IS NOT NULL`, quyết định B9). Chỉ đọc.

use chrono::NaiveDate;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::repair_history::{RepairFilter, RepairHistoryItem, RepairRows, ID_LOG};
use crate::server::databases::lookup::{self, PHIEU, SUA_CHUA};
use crate::server::databases::routing;
use crate::server::history::period;
use crate::server::import::text::clean;

/// "After repair" text of a finished ticket. Same wording as `sua_chua::logic::result_label("DONE")`; that package is
/// closed and its `logic` module is private, so the text is copied (keep the two in step). The same text is written inside `MR_ROWS` (checked by a test).
pub const MR_DONE_TEXT: &str = "Hoạt động bình thường";

/// Lịch sử sửa chữa (nhóm `lich_su_sua_chua`): dòng sheet + nhập tay. Loại/Nhóm lấy từ bản sao tra cứu thiết bị ở cùng
/// database (Phần 2, D2 a; rỗng khi mã không có trong Danh sách thiết bị).
const LOG_ROWS: &str = "SELECT * FROM ( \
    SELECT 'log:' || r.id::text AS id, r.recorded_on, r.started_on, r.completed_on, \
           COALESCE(r.equipment_code, '') AS code, \
           COALESCE(NULLIF(e.name, ''), r.title) AS name, \
           COALESCE(NULLIF(r.location, ''), e.location, '') AS location, \
           COALESCE(e.type_label, '') AS type_label, COALESCE(e.group_name, '') AS group_name, \
           r.status AS status, COALESCE(r.cause, '') AS cause, COALESCE(r.solution, '') AS solution, \
           COALESCE(r.status_after, '') AS status_after, COALESCE(r.entered_by, '') AS entered_by, \
           (e.id IS NOT NULL) AS known, ''::text AS ticket, r.created_at AS ts, NULL::uuid AS done_by \
    FROM repair_log_entries r \
    LEFT JOIN equipment_lookup e ON e.deleted_at IS NULL AND upper(e.code) = upper(r.equipment_code) \
) rows ";

/// Phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị (nhóm `phieu_yeu_cau`, quyết định B9). Người làm (`done_by`)
/// đọc tên ở database chính (C6 a).
const MR_ROWS: &str = "SELECT * FROM ( \
    SELECT 'mr:' || f.id::text AS id, (f.reported_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS recorded_on, \
           (f.claimed_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS started_on, (f.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS completed_on, \
           e.code AS code, e.name AS name, COALESCE(NULLIF(f.location_detail, ''), e.location, '') AS location, \
           COALESCE(e.type_label, '') AS type_label, COALESCE(e.group_name, '') AS group_name, \
           f.description AS status, ''::text AS cause, COALESCE(f.resolution, '') AS solution, 'Hoạt động bình thường'::text AS status_after, \
           ''::text AS entered_by, (e.deleted_at IS NULL) AS known, COALESCE(f.code, '') AS ticket, f.done_at AS ts, f.done_by AS done_by \
    FROM facility_repairs f \
    JOIN equipment_lookup e ON e.id = f.equipment_id \
    WHERE f.status = 'DONE' \
) rows ";

fn dmy(d: Option<NaiveDate>) -> String {
    d.map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default()
}

fn push_where(qb: &mut QueryBuilder<'_, Postgres>, from: NaiveDate, to: NaiveDate, f: &RepairFilter) {
    qb.push(" WHERE recorded_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let group = clean(&f.group);
    if !group.is_empty() {
        qb.push(" AND group_name = ").push_bind(group);
    }
    let type_label = clean(&f.type_label);
    if !type_label.is_empty() {
        qb.push(" AND type_label = ").push_bind(type_label);
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    id: String,
    recorded_on: NaiveDate,
    started_on: Option<NaiveDate>,
    completed_on: Option<NaiveDate>,
    code: String,
    name: String,
    location: String,
    type_label: String,
    group_name: String,
    status: String,
    cause: String,
    solution: String,
    status_after: String,
    entered_by: String,
    known: bool,
    ticket: String,
    ts: Option<chrono::DateTime<chrono::Utc>>,
    done_by: Option<Uuid>,
}

/// Dòng của một nhóm theo bộ lọc (cả kỳ, chưa chia trang): hai nhóm có thể ở hai database, ghép trong app (D1 a).
async fn part(pool: &PgPool, sql: &'static str, from: NaiveDate, to: NaiveDate, f: &RepairFilter) -> Result<Vec<Row>, sqlx::Error> {
    let mut qb = QueryBuilder::<Postgres>::new(sql);
    push_where(&mut qb, from, to, f);
    qb.build_query_as::<Row>().fetch_all(pool).await
}

/// D4 (a): chờ một database tối đa 20 giây.
pub const WAIT: std::time::Duration = std::time::Duration::from_secs(20);

pub async fn timed<T>(fut: impl std::future::Future<Output = Result<T, sqlx::Error>>) -> Result<T, sqlx::Error> {
    tokio::time::timeout(WAIT, fut).await.unwrap_or(Err(sqlx::Error::PoolTimedOut))
}

pub async fn list(pool: &PgPool, year: i32, f: &RepairFilter) -> Result<RepairRows, sqlx::Error> {
    let page_size = f.page_size.clamp(10, 100);
    let Some((from, to)) = period(year, f.month) else {
        return Ok(RepairRows { items: vec![], total: 0, page: 1, page_size, missing: vec![] });
    };
    let log_pool = routing::pool_or(SUA_CHUA, pool);
    let mr_pool = routing::pool_or(PHIEU, pool);
    let (logs, tickets) = tokio::join!(timed(part(&log_pool, LOG_ROWS, from, to, f)), timed(part(&mr_pool, MR_ROWS, from, to, f)));
    // D3 (a): một nhóm không trả lời thì hiện phần có được, kèm tên nhóm chưa tải được; cả hai lỗi thì báo lỗi
    let mut missing = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    let mut last_err = None;
    for (code, res) in [(SUA_CHUA, logs), (PHIEU, tickets)] {
        match res {
            Ok(r) => rows.extend(r),
            Err(e) => {
                tracing::warn!("lịch sử sửa chữa: nhóm {code} chưa tải được: {e}");
                missing.push(code);
                last_err = Some(e);
            }
        }
    }
    if missing.len() == 2 {
        return Err(last_err.expect("có lỗi"));
    }
    let missing = group_names(pool, &missing).await;
    // ORDER BY recorded_on DESC, ts DESC, id (như câu lệnh gộp trước đây)
    rows.sort_by(|a, b| b.recorded_on.cmp(&a.recorded_on).then((b.ts.is_none(), b.ts).cmp(&(a.ts.is_none(), a.ts))).then(a.id.cmp(&b.id)));
    let total = rows.len() as i64;
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);
    let ids: Vec<Uuid> = rows.iter().filter_map(|r| r.done_by).collect();
    let names = lookup::user_names(pool, &ids).await?;

    let items = rows
        .into_iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(|r| {
            debug_assert!(r.id.starts_with(ID_LOG) || r.id.starts_with(crate::api::repair_history::ID_TICKET));
            let entered_by = if r.id.starts_with(ID_LOG) { r.entered_by } else { lookup::user_label(&names, r.done_by).unwrap_or_default() };
            RepairHistoryItem {
                id: r.id,
                recorded_on: dmy(Some(r.recorded_on)),
                started_on: dmy(r.started_on),
                completed_on: dmy(r.completed_on),
                code: r.code,
                name: r.name,
                location: r.location,
                type_label: r.type_label,
                group_name: r.group_name,
                status: r.status,
                cause: r.cause,
                solution: r.solution,
                status_after: r.status_after,
                entered_by,
                known: r.known,
                ticket: r.ticket,
            }
        })
        .collect();
    Ok(RepairRows { items, total, page, page_size, missing })
}

/// Tên nhóm đang hiện (đã đổi tên ở mục D thì theo tên mới) cho dòng "Chưa tải được: …" (D3 a).
pub async fn group_names(main: &PgPool, codes: &[&str]) -> Vec<String> {
    if codes.is_empty() {
        return Vec::new();
    }
    let names = crate::server::databases::groups::names(main).await.unwrap_or_default();
    codes.iter().map(|c| crate::server::databases::groups::shown_name(c, &names)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn done_text_is_the_one_written_in_the_sql() {
        assert!(MR_ROWS.contains(&format!("'{MR_DONE_TEXT}'::text")));
    }

    #[test]
    fn dates_are_dd_mm_yyyy() {
        assert_eq!(dmy(NaiveDate::from_ymd_opt(2026, 3, 9)), "09/03/2026");
        assert_eq!(dmy(None), "");
    }
}
