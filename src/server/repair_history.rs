//! Lịch sử sửa chữa: gộp `repair_log_entries` (sheet + nhập tay) với phiếu MAINTENANCE REQUIRED đã Hoàn thành có gắn thiết bị
//! (`facility_repairs.status = 'DONE' AND equipment_id IS NOT NULL`, quyết định B9). Thêm tay / xóa dòng thêm tay
//! ("Thêm lần sửa chữa", 1b 2a 3a 4a): chỉ lưu trong app (`origin = 'manual'`), không ghi lên Google Sheet.

use chrono::NaiveDate;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::plan::HistoryFacets;
use crate::api::repair_history::{RepairDeviceChoice, RepairFilter, RepairHistoryItem, RepairRows, ID_LOG, ORIGIN_MANUAL};
use crate::server::databases::lookup::{self, PHIEU, SUA_CHUA};
use crate::server::databases::routing;
use crate::server::history::period;
use crate::server::import::text::{clean, clean_opt};
use crate::server::sheet_sync::parse::parse_date;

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
           (e.id IS NOT NULL) AS known, ''::text AS ticket, r.created_at AS ts, NULL::uuid AS done_by, \
           (r.origin = 'manual') AS manual \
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
           ''::text AS entered_by, (e.deleted_at IS NULL) AS known, COALESCE(f.code, '') AS ticket, f.done_at AS ts, f.done_by AS done_by, \
           false AS manual \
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
    manual: bool,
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
                deletable: r.manual,
            }
        })
        .collect();
    Ok(RepairRows { items, total, page, page_size, missing })
}

/// Giá trị còn có dữ liệu của ô Loại, Nhóm, Tháng trong năm đang xem (mỗi ô theo hai ô kia). Nhóm dữ liệu không trả lời
/// thì bỏ qua: bảng đã báo "Chưa tải được" (D3 a).
pub async fn facets(pool: &PgPool, year: i32, f: &RepairFilter) -> HistoryFacets {
    let Some((from, to)) = period(year, 0) else { return HistoryFacets::default() };
    let (log_pool, mr_pool) = (routing::pool_or(SUA_CHUA, pool), routing::pool_or(PHIEU, pool));
    let values = |pool: PgPool, sql: &'static str| async move {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT DISTINCT extract(month FROM recorded_on)::int, group_name, type_label FROM (");
        qb.push(sql).push(") v WHERE recorded_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
        timed(qb.build_query_as::<(i32, String, String)>().fetch_all(&pool)).await
    };
    let (logs, tickets) = tokio::join!(values(log_pool, LOG_ROWS), values(mr_pool, MR_ROWS));
    let mut rows = Vec::new();
    for res in [logs, tickets] {
        match res {
            Ok(r) => rows.extend(r),
            Err(e) => tracing::warn!("lịch sử sửa chữa: chưa lấy được giá trị ô lọc: {e}"),
        }
    }
    HistoryFacets::from_rows(&rows, f.month as u32, &clean(&f.group), &clean(&f.type_label))
}

/// Tên nhóm đang hiện (đã đổi tên ở mục D thì theo tên mới) cho dòng "Chưa tải được: …" (D3 a).
pub async fn group_names(main: &PgPool, codes: &[&str]) -> Vec<String> {
    if codes.is_empty() {
        return Vec::new();
    }
    let names = crate::server::databases::groups::names(main).await.unwrap_or_default();
    codes.iter().map(|c| crate::server::databases::groups::shown_name(c, &names)).collect()
}

// ---------------------------------------------------------------------------
// Thêm tay / xóa ("Thêm lần sửa chữa", 1b 2a 3a 4a)
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum RepairError {
    /// Lý do người dùng cần biết (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for RepairError {
    fn from(e: sqlx::Error) -> Self {
        RepairError::Db(e)
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, RepairError> {
    Err(RepairError::Invalid(message.into()))
}

/// Database của nhóm Lịch sử sửa chữa (chính hoặc phụ).
fn data(main: &PgPool) -> PgPool {
    routing::pool_or(SUA_CHUA, main)
}

/// Quyền ghi của nhóm (đang chuyển thì từ chối, chỉ xem).
fn writer(main: &PgPool) -> Result<routing::Writer, RepairError> {
    routing::writer_with(SUA_CHUA, main).map_err(RepairError::Invalid)
}

/// E2 (a): nhật ký thay đổi ở database chính, ghi ngay sau khi lưu.
async fn audit(main: &PgPool, actor: Uuid, entity: Uuid, action: &str, summary: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
         VALUES ($1, 'repair_log', $2, $3, $4)",
    )
    .bind(actor)
    .bind(entity)
    .bind(action)
    .bind(summary)
    .execute(main)
    .await?;
    Ok(())
}

/// 4a: thiết bị chọn được (ID, tên, vị trí) từ bản sao tra cứu ở database đang giữ nhóm (cùng nguồn với bước kiểm khi lưu).
pub async fn device_options(main: &PgPool) -> Result<Vec<RepairDeviceChoice>, sqlx::Error> {
    let rows: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT code, name, location FROM equipment_lookup WHERE deleted_at IS NULL ORDER BY code")
            .fetch_all(&data(main))
            .await?;
    Ok(rows.into_iter().map(|(code, name, location)| RepairDeviceChoice { code, name, location: location.unwrap_or_default() }).collect())
}

/// Ô của form "Sửa chữa thiết bị" (B8). Chuỗi rỗng = không có; ngày dạng dd/mm/yyyy hoặc yyyy-mm-dd.
pub struct NewRepair {
    pub code: String,
    pub recorded_on: String,
    pub status: String,
    pub cause: String,
    pub solution: String,
    pub status_after: String,
    pub started_on: String,
    pub completed_on: String,
}

fn limited(label: &str, value: &str, max: usize) -> Result<Option<String>, RepairError> {
    let v = clean(value);
    if v.chars().count() > max {
        return invalid(format!("{label} quá dài (tối đa {max} ký tự)."));
    }
    Ok(clean_opt(&v))
}

fn dmy1(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Ngày không bắt buộc: rỗng = None; có chữ mà không đọc được, hoặc sau hôm nay = lỗi.
fn optional_date(label: &str, value: &str, today: NaiveDate) -> Result<Option<NaiveDate>, RepairError> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    let Some(d) = parse_date(value) else {
        return invalid(format!("{label} không đọc được. Nhập dạng dd/mm/yyyy."));
    };
    if d > today {
        return invalid(format!("{label} ({}) không được sau hôm nay ({}).", dmy1(d), dmy1(today)));
    }
    Ok(Some(d))
}

/// Kiểm ngày của form (điểm tự chọn, theo cách Thêm lần bảo trì): Ngày ghi nhận bắt buộc, không sau hôm nay; Ngày bắt
/// đầu không trước Ngày ghi nhận; Ngày xong không trước Ngày bắt đầu (hoặc Ngày ghi nhận khi chưa có ngày bắt đầu).
pub fn check_dates(
    recorded_on: &str,
    started_on: &str,
    completed_on: &str,
    today: NaiveDate,
) -> Result<(NaiveDate, Option<NaiveDate>, Option<NaiveDate>), RepairError> {
    let Some(recorded) = parse_date(recorded_on) else {
        return invalid("Ngày ghi nhận không đọc được. Nhập dạng dd/mm/yyyy.");
    };
    if recorded > today {
        return invalid(format!("Ngày ghi nhận ({}) không được sau hôm nay ({}).", dmy1(recorded), dmy1(today)));
    }
    let started = optional_date("Ngày bắt đầu", started_on, today)?;
    let completed = optional_date("Ngày xong", completed_on, today)?;
    if let Some(s) = started {
        if s < recorded {
            return invalid(format!("Ngày bắt đầu ({}) không được trước Ngày ghi nhận ({}).", dmy1(s), dmy1(recorded)));
        }
    }
    if let Some(c) = completed {
        let (floor, label) = match started {
            Some(s) => (s, "Ngày bắt đầu"),
            None => (recorded, "Ngày ghi nhận"),
        };
        if c < floor {
            return invalid(format!("Ngày xong ({}) không được trước {label} ({}).", dmy1(c), dmy1(floor)));
        }
    }
    Ok((recorded, started, completed))
}

/// Thêm một lần sửa chữa (2a: chỉ trong app). `entered_by` = tên người đang đăng nhập (B8), do máy chủ điền.
pub async fn add_entry(main: &PgPool, actor: Uuid, entered_by: &str, e: NewRepair, today: NaiveDate) -> Result<String, RepairError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let code = clean(&e.code);
    if code.is_empty() {
        return invalid("Hãy chọn thiết bị (ID).");
    }
    let (recorded, started, completed) = check_dates(&e.recorded_on, &e.started_on, &e.completed_on, today)?;
    let Some(status) = limited("Tình trạng / mã lỗi", &e.status, 500)? else {
        return invalid("Hãy nhập Tình trạng / mã lỗi.");
    };
    let cause = limited("Nguyên nhân", &e.cause, 1000)?;
    let solution = limited("Phương án", &e.solution, 1000)?;
    let status_after = limited("Tình trạng sau sửa chữa", &e.status_after, 500)?;
    let entered_by = limited("Người nhập", entered_by, 100)?;

    let device: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT code, name, location FROM equipment_lookup WHERE deleted_at IS NULL AND upper(code) = upper($1)",
    )
    .bind(&code)
    .fetch_optional(pool)
    .await?;
    let Some((device_code, device_name, location)) = device else {
        return invalid(format!("Không tìm thấy thiết bị có ID \"{code}\" trong danh sách thiết bị."));
    };

    // Dấu vân tay riêng 'manual:<id>': đồng bộ Sheet (thêm / sửa theo dấu vân tay, không xóa) không bao giờ trùng.
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO repair_log_entries \
         (id, equipment_code, recorded_on, started_on, completed_on, title, location, status, cause, solution, \
          status_after, entered_by, fingerprint, origin, created_by) \
         SELECT g.id, $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'manual:' || g.id::text, 'manual', $12 \
         FROM (SELECT gen_random_uuid() AS id) g RETURNING id",
    )
    .bind(&device_code)
    .bind(recorded)
    .bind(started)
    .bind(completed)
    .bind(&device_name)
    .bind(location.filter(|l| !l.trim().is_empty()))
    .bind(&status)
    .bind(&cause)
    .bind(&solution)
    .bind(&status_after)
    .bind(&entered_by)
    .bind(actor)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let summary = format!("Thêm lịch sử sửa chữa {device_code} ({device_name}) ngày {}", dmy1(recorded));
    audit(main, actor, id, "CREATE", &summary).await?;
    Ok(format!("Đã thêm lần sửa chữa {device_code} ngày {}.", dmy1(recorded)))
}

/// Xóa một dòng thêm tay (3a). `id` là id của trang (`log:<uuid>`) hoặc uuid trần; phiếu (`mr:`) và dòng Sheet bị từ chối.
pub async fn delete_entry(main: &PgPool, actor: Uuid, id: &str) -> Result<String, RepairError> {
    let id = id.trim();
    if id.starts_with(crate::api::repair_history::ID_TICKET) {
        return invalid("Dòng từ phiếu MAINTENANCE REQUIRED không xóa ở đây.");
    }
    let Ok(uuid) = Uuid::parse_str(id.strip_prefix(ID_LOG).unwrap_or(id)) else {
        return invalid("Mã dòng không hợp lệ.");
    };
    let w = writer(main)?;
    let pool = &w.pool;
    let mut tx = pool.begin().await?;
    let row: Option<(Option<String>, NaiveDate, String)> =
        sqlx::query_as("SELECT equipment_code, recorded_on, origin FROM repair_log_entries WHERE id = $1 FOR UPDATE")
            .bind(uuid)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((code, date, origin)) = row else {
        return invalid("Không tìm thấy dòng này (có thể đã bị xóa).");
    };
    if origin != ORIGIN_MANUAL {
        return invalid("Dòng đồng bộ từ Google Sheet không xóa ở đây, vì lần đồng bộ sau sẽ thêm lại. Hãy sửa trong Google Sheet.");
    }
    sqlx::query("DELETE FROM repair_log_entries WHERE id = $1").bind(uuid).execute(&mut *tx).await?;
    tx.commit().await?;
    let code = code.unwrap_or_default();
    audit(main, actor, uuid, "DELETE", &format!("Xóa lịch sử sửa chữa {code} ngày {}", dmy1(date))).await?;
    Ok(format!("Đã xóa lần sửa chữa {code} ngày {}.", dmy1(date)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn done_text_is_the_one_written_in_the_sql() {
        assert!(MR_ROWS.contains(&format!("'{MR_DONE_TEXT}'::text")));
    }

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn msg(r: Result<(NaiveDate, Option<NaiveDate>, Option<NaiveDate>), RepairError>) -> String {
        match r {
            Err(RepairError::Invalid(m)) => m,
            other => panic!("phải báo lỗi: {other:?}"),
        }
    }

    #[test]
    fn date_checks() {
        let today = day("2026-12-21");
        assert_eq!(check_dates("2026-12-01", "", "", today).unwrap(), (day("2026-12-01"), None, None));
        assert_eq!(
            check_dates("01/12/2026", "02/12/2026", "05/12/2026", today).unwrap(),
            (day("2026-12-01"), Some(day("2026-12-02")), Some(day("2026-12-05")))
        );
        assert_eq!(msg(check_dates("", "", "", today)), "Ngày ghi nhận không đọc được. Nhập dạng dd/mm/yyyy.");
        assert_eq!(msg(check_dates("2026-12-22", "", "", today)), "Ngày ghi nhận (22/12/2026) không được sau hôm nay (21/12/2026).");
        assert_eq!(msg(check_dates("2026-12-05", "2026-12-04", "", today)), "Ngày bắt đầu (04/12/2026) không được trước Ngày ghi nhận (05/12/2026).");
        assert_eq!(msg(check_dates("2026-12-01", "2026-12-05", "2026-12-04", today)), "Ngày xong (04/12/2026) không được trước Ngày bắt đầu (05/12/2026).");
        assert_eq!(msg(check_dates("2026-12-05", "", "2026-12-04", today)), "Ngày xong (04/12/2026) không được trước Ngày ghi nhận (05/12/2026).");
        assert_eq!(msg(check_dates("2026-12-01", "abc", "", today)), "Ngày bắt đầu không đọc được. Nhập dạng dd/mm/yyyy.");
        assert_eq!(msg(check_dates("2026-12-01", "", "2026-12-30", today)), "Ngày xong (30/12/2026) không được sau hôm nay (21/12/2026).");
    }

    #[test]
    fn dates_are_dd_mm_yyyy() {
        assert_eq!(dmy(NaiveDate::from_ymd_opt(2026, 3, 9)), "09/03/2026");
        assert_eq!(dmy(None), "");
    }
}
