//! Lịch sử sửa chữa: gộp `repair_log_entries` (sheet + nhập tay) với phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị
//! (`facility_repairs.status = 'DONE' AND equipment_id IS NOT NULL`, quyết định B9). Chỉ đọc.

use chrono::NaiveDate;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::repair_history::{RepairFilter, RepairHistoryItem, RepairRows, ID_LOG};
use crate::server::history::period;
use crate::server::import::text::clean;

/// "After repair" text of a finished ticket. Same wording as `sua_chua::logic::result_label("DONE")`; that package is
/// closed and its `logic` module is private, so the text is copied (keep the two in step). The same text is written inside `ROWS_CTE` (checked by a test).
pub const MR_DONE_TEXT: &str = "Hoạt động bình thường";

/// Both sources as one row set. Loại/Nhóm come from the device table (empty when the code is not in the device list).
const ROWS_CTE: &str = "WITH rows AS ( \
    SELECT 'log:' || r.id::text AS id, r.recorded_on, r.started_on, r.completed_on, \
           COALESCE(r.equipment_code, '') AS code, \
           COALESCE(NULLIF(e.name, ''), r.title) AS name, \
           COALESCE(NULLIF(r.location, ''), e.location, '') AS location, \
           COALESCE(e.type_label, '') AS type_label, COALESCE(g.name, '') AS group_name, \
           r.status AS status, COALESCE(r.cause, '') AS cause, COALESCE(r.solution, '') AS solution, \
           COALESCE(r.status_after, '') AS status_after, COALESCE(r.entered_by, '') AS entered_by, \
           (e.id IS NOT NULL) AS known, ''::text AS ticket, r.created_at AS ts \
    FROM repair_log_entries r \
    LEFT JOIN equipment e ON e.deleted_at IS NULL AND upper(e.code) = upper(r.equipment_code) \
    LEFT JOIN equipment_groups g ON g.id = e.group_id \
    UNION ALL \
    SELECT 'mr:' || f.id::text, (f.reported_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, \
           (f.claimed_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, (f.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, \
           e.code, e.name, COALESCE(NULLIF(f.location_detail, ''), e.location, ''), \
           COALESCE(e.type_label, ''), COALESCE(g.name, ''), \
           f.description, ''::text, COALESCE(f.resolution, ''), 'Hoạt động bình thường'::text, \
           COALESCE(u.full_name, ''), (e.deleted_at IS NULL), COALESCE(f.code, ''), f.done_at \
    FROM facility_repairs f \
    JOIN equipment e ON e.id = f.equipment_id \
    LEFT JOIN equipment_groups g ON g.id = e.group_id \
    LEFT JOIN users u ON u.id = f.done_by \
    WHERE f.status = 'DONE' \
) ";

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

type Row = (
    String,
    NaiveDate,
    Option<NaiveDate>,
    Option<NaiveDate>,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    String,
);

pub async fn list(pool: &PgPool, year: i32, f: &RepairFilter) -> Result<RepairRows, sqlx::Error> {
    let page_size = f.page_size.clamp(10, 100);
    let Some((from, to)) = period(year, f.month) else {
        return Ok(RepairRows { items: vec![], total: 0, page: 1, page_size });
    };

    let fetch_rows = |page: i64| {
        let mut qb = with_rows();
        qb.push(
            "SELECT id, recorded_on, started_on, completed_on, code, name, location, type_label, group_name, status, cause, \
                    solution, status_after, entered_by, known, ticket FROM rows",
        );
        push_where(&mut qb, from, to, f);
        qb.push(" ORDER BY recorded_on DESC, ts DESC, id LIMIT ").push_bind(page_size);
        qb.push(" OFFSET ").push_bind((page - 1) * page_size);
        async move { qb.build_query_as::<Row>().fetch_all(pool).await }
    };
    let mut count_qb = with_rows();
    count_qb.push("SELECT count(*) FROM rows");
    push_where(&mut count_qb, from, to, f);
    let (total, mut rows) = tokio::try_join!(
        async { count_qb.build_query_scalar::<i64>().fetch_one(pool).await },
        fetch_rows(f.page.max(1)),
    )?;

    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);
    if page != f.page.max(1) {
        // The requested page is past the end (rare): fetch the real last page
        rows = fetch_rows(page).await?;
    }

    let items = rows
        .into_iter()
        .map(
            |(id, recorded, started, completed, code, name, location, type_label, group_name, status, cause, solution, status_after, entered_by, known, ticket)| {
                debug_assert!(id.starts_with(ID_LOG) || id.starts_with(crate::api::repair_history::ID_TICKET));
                RepairHistoryItem {
                    id,
                    recorded_on: dmy(Some(recorded)),
                    started_on: dmy(started),
                    completed_on: dmy(completed),
                    code,
                    name,
                    location,
                    type_label,
                    group_name,
                    status,
                    cause,
                    solution,
                    status_after,
                    entered_by,
                    known,
                    ticket,
                }
            },
        )
        .collect();
    Ok(RepairRows { items, total, page, page_size })
}

fn with_rows<'a>() -> QueryBuilder<'a, Postgres> {
    QueryBuilder::<Postgres>::new(ROWS_CTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn done_text_is_the_one_written_in_the_sql() {
        assert!(with_rows().sql().contains(&format!("'{MR_DONE_TEXT}'::text")));
    }

    #[test]
    fn dates_are_dd_mm_yyyy() {
        assert_eq!(dmy(NaiveDate::from_ymd_opt(2026, 3, 9)), "09/03/2026");
        assert_eq!(dmy(None), "");
    }
}
