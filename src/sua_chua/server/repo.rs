//! Xử lý yêu cầu sửa chữa trên database. Mọi thay đổi chạy trong một giao dịch, ghi dòng thời gian của yêu cầu
//! (`facility_repair_events`) và nhật ký thay đổi chung (`maintenance_history`), và đánh dấu yêu cầu cần ghi lại lên Google Sheet.
//! "Nhận sửa" khóa dòng (`FOR UPDATE`) nên hai người bấm cùng lúc chỉ một người nhận được.

use std::fmt;

use chrono::NaiveDate;
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{FromRow, PgConnection, PgPool, Postgres, QueryBuilder};

use crate::server::databases::lookup::{self, BAO_TRI, PHIEU, SUA_CHUA, THIET_BI};
use crate::server::databases::routing;
use crate::sua_chua::api::*;
use crate::sua_chua::logic::{self, Ctx};

/// Phần 2: bảng của Phiếu yêu cầu nằm ở database của nhóm `phieu_yeu_cau` (chính hoặc phụ). Đọc: pool này.
pub fn data(main: &PgPool) -> PgPool {
    routing::pool_or(PHIEU, main)
}

/// Ghi: giữ quyền ghi của nhóm (đang chuyển dữ liệu thì từ chối ngay, chỉ xem).
pub fn writer(main: &PgPool) -> Result<routing::Writer, RepairError> {
    routing::writer_with(PHIEU, main).map_err(RepairError::Invalid)
}

#[derive(Debug)]
pub enum RepairError {
    Invalid(String),
    Db(sqlx::Error),
}

impl fmt::Display for RepairError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepairError::Invalid(m) => write!(f, "{m}"),
            RepairError::Db(e) => write!(f, "Lỗi database: {e}"),
        }
    }
}

impl From<sqlx::Error> for RepairError {
    fn from(e: sqlx::Error) -> Self {
        RepairError::Db(e)
    }
}

pub fn invalid<T>(m: impl Into<String>) -> Result<T, RepairError> {
    Err(RepairError::Invalid(m.into()))
}

/// Người thực hiện (lấy từ phiên đăng nhập).
#[derive(Debug, Clone)]
pub struct Actor {
    pub id: Uuid,
    pub full_name: String,
    pub department_id: Option<Uuid>,
    pub is_admin: bool,
    /// EDITOR trở lên (bộ phận kỹ thuật)
    pub can_handle: bool,
}

pub fn parse_id(raw: &str) -> Result<Uuid, RepairError> {
    Uuid::parse_str(raw.trim()).or_else(|_| invalid("Mã không hợp lệ"))
}

const TZ: &str = "'Asia/Ho_Chi_Minh'";
const SHORT: &str = "'DD/MM HH24:MI'";
const LONG: &str = "'DD/MM/YYYY HH24:MI'";

fn clean_text(raw: &str, max: usize, what: &str, required: bool) -> Result<Option<String>, RepairError> {
    let t = raw.trim();
    if t.is_empty() {
        return if required { invalid(format!("Nhập {what}.")) } else { Ok(None) };
    }
    if t.chars().count() > max {
        return invalid(format!("{what} dài quá {max} ký tự."));
    }
    Ok(Some(t.to_string()))
}

/// Một dòng nhật ký thay đổi chờ ghi vào database chính.
pub struct Audit {
    actor: Uuid,
    repair: Uuid,
    action: &'static str,
    summary: String,
    before: Value,
    after: Value,
}

fn log(buf: &mut Vec<Audit>, actor: Uuid, repair: Uuid, action: &'static str, summary: String, before: Value, after: Value) {
    buf.push(Audit { actor, repair, action, summary, before, after });
}

/// Phần 2 (E2 a): nhật ký thay đổi (database chính) ghi ngay sau khi lưu ở database của nhóm.
async fn flush(main: &PgPool, buf: Vec<Audit>) -> Result<(), sqlx::Error> {
    for a in buf {
        sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
             VALUES ($1, 'facility_repair', $2, $3, $4, $5, $6)",
        )
        .bind(a.actor)
        .bind(a.repair)
        .bind(a.action)
        .bind(a.summary)
        .bind(Some(a.before))
        .bind(Some(a.after))
        .execute(main)
        .await?;
    }
    Ok(())
}

pub async fn event(conn: &mut PgConnection, repair: Uuid, user: Uuid, kind: &str, note: Option<&str>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO facility_repair_events (repair_id, user_id, kind, note) VALUES ($1, $2, $3, $4)")
        .bind(repair)
        .bind(user)
        .bind(kind)
        .bind(note)
        .execute(conn)
        .await?;
    Ok(())
}

pub fn like_pattern(raw: &str) -> String {
    let escaped: String = raw.trim().chars().flat_map(|c| if matches!(c, '%' | '_' | '\\') { vec!['\\', c] } else { vec![c] }).collect();
    format!("%{escaped}%")
}

// ------------------------------------------------------------------ đọc

#[derive(FromRow)]
struct ItemRow {
    id: Uuid,
    code: String,
    target_name: String,
    equipment_code: Option<String>,
    category: String,
    area: String,
    location_detail: String,
    description: String,
    quantity: i32,
    unit: String,
    priority: String,
    status: String,
    confirm_status: Option<String>,
    department_name: String,
    requester_name: String,
    reported_at: String,
    claimer: Option<String>,
    claimed_by: Option<Uuid>,
    claimed_at: Option<String>,
    closed_at: Option<String>,
    age_hours: f64,
    photos: i64,
}

impl ItemRow {
    fn into_item(self) -> RepairItem {
        RepairItem {
            age_level: logic::age_level(&self.priority, &self.status, self.age_hours),
            id: self.id.to_string(),
            code: self.code,
            target: self.target_name,
            equipment_code: self.equipment_code,
            category: self.category,
            location: logic::location_text(&self.area, &self.location_detail),
            description: self.description,
            quantity: self.quantity,
            unit: self.unit,
            priority: self.priority,
            status: self.status,
            confirm_status: self.confirm_status,
            department: self.department_name,
            requester: self.requester_name,
            reported_at: self.reported_at,
            claimer: self.claimer,
            claimed_at: self.claimed_at,
            closed_at: self.closed_at,
            photos: self.photos,
        }
    }
}

fn select_item() -> String {
    format!(
        "SELECT r.id, r.code, r.target_name, e.code AS equipment_code, COALESCE(c.name, '') AS category, r.area, r.location_detail, \
                r.description, r.quantity, r.unit, r.priority, r.status, r.confirm_status, r.department_name, r.requester_name, \
                to_char(r.reported_at AT TIME ZONE {TZ}, {SHORT}) AS reported_at, NULL::text AS claimer, r.claimed_by, \
                to_char(r.claimed_at AT TIME ZONE {TZ}, {SHORT}) AS claimed_at, to_char(r.done_at AT TIME ZONE {TZ}, {SHORT}) AS closed_at, \
                (extract(epoch FROM (now() - r.reported_at)) / 3600.0)::float8 AS age_hours, \
                (SELECT count(*) FROM facility_repair_photos p WHERE p.repair_id = r.id) AS photos \
         FROM facility_repairs r LEFT JOIN equipment_lookup e ON e.id = r.equipment_id LEFT JOIN repair_categories c ON c.id = r.category_id"
    )
}

/// Phần 2 (C6 a, B6 b): tên người nhận đọc ở database chính.
async fn fill_claimers(main: &PgPool, rows: &mut [ItemRow]) -> Result<(), sqlx::Error> {
    let ids: Vec<Uuid> = rows.iter().filter_map(|r| r.claimed_by).collect();
    let names = lookup::user_names(main, &ids).await?;
    for r in rows.iter_mut() {
        r.claimer = lookup::user_label(&names, r.claimed_by);
    }
    Ok(())
}

/// Status groups shared by the list tabs, the tab counts and the home card: one place to change when the flow changes (154-156).
const WAITING_SQL: &str = "r.status IN ('WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP')";
const CLOSED_SQL: &str = "r.status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED')";

/// Người thuộc kỹ thuật thấy mọi yêu cầu; người khác chỉ thấy yêu cầu do mình báo hoặc của bộ phận mình.
fn visibility(qb: &mut QueryBuilder<Postgres>, a: &Actor) {
    if !a.can_handle {
        qb.push(" AND (r.reported_by = ").push_bind(a.id).push(" OR r.department_id = ").push_bind(a.department_id).push(")");
    }
}

/// Kỳ lọc (tháng/quý + năm) của danh sách: ngày đầu và ngày sau ngày cuối (giờ Việt Nam). `None` khi xem lịch sử một thiết bị.
fn period_bounds(f: &RepairFilter) -> Option<(NaiveDate, NaiveDate)> {
    use crate::components::ui::day::Day;
    use crate::components::ui::period::{Ky, PeriodQuery, YEAR_MAX, YEAR_MIN};
    if Uuid::parse_str(f.equipment_id.trim()).is_ok() {
        return None;
    }
    let q = PeriodQuery { ky: f.ky.as_deref().and_then(Ky::parse), nam: f.nam.filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y)) };
    let (first, last) = q.resolve(Day::from(crate::server::auto_plan::today_vn())).range();
    Some((first.to_naive()?, last.to_naive()?.succ_opt()?))
}

/// Lọc theo ngày báo sửa trong kỳ (so trên `reported_at` để dùng được chỉ mục).
fn period_where(qb: &mut QueryBuilder<Postgres>, bounds: Option<(NaiveDate, NaiveDate)>) {
    if let Some((from, to)) = bounds {
        qb.push(" AND r.reported_at >= (").push_bind(from).push(format!("::timestamp AT TIME ZONE {TZ}) AND r.reported_at < (")).push_bind(to).push(format!("::timestamp AT TIME ZONE {TZ})"));
    }
}

pub async fn list(main: &PgPool, a: &Actor, f: &RepairFilter) -> Result<RepairRows, sqlx::Error> {
    let pool = &data(main);
    let page_size = f.page_size.clamp(10, 100);
    let tab = f.tab.as_str();
    let bounds = period_bounds(f);
    let where_sql = |qb: &mut QueryBuilder<Postgres>| {
        qb.push(" WHERE true");
        visibility(qb, a);
        period_where(qb, bounds);
        match tab {
            "ALL" => {}
            TAB_IN_PROGRESS => {
                qb.push(" AND r.status = 'IN_PROGRESS'");
            }
            TAB_WAITING => {
                qb.push(format!(" AND {WAITING_SQL}"));
            }
            TAB_CLOSED => {
                qb.push(format!(" AND {CLOSED_SQL}"));
            }
            _ => {
                qb.push(" AND r.status = 'OPEN'");
            }
        }
        if let Ok(id) = Uuid::parse_str(f.category_id.trim()) {
            qb.push(" AND r.category_id = ").push_bind(id);
        }
        if let Ok(id) = Uuid::parse_str(f.equipment_id.trim()) {
            qb.push(" AND r.equipment_id = ").push_bind(id);
        }
        let s = f.search.trim();
        if !s.is_empty() {
            let p = like_pattern(s);
            qb.push(" AND (");
            for (i, col) in ["r.code", "r.target_name", "r.area", "r.location_detail", "r.description", "r.requester_name", "r.department_name", "e.code", "c.name"].iter().enumerate() {
                if i > 0 {
                    qb.push(" OR ");
                }
                qb.push(*col).push(" ILIKE ").push_bind(p.clone()).push(" ESCAPE '\\'");
            }
            qb.push(")");
        }
    };
    const FROM: &str = " FROM facility_repairs r LEFT JOIN equipment_lookup e ON e.id = r.equipment_id LEFT JOIN repair_categories c ON c.id = r.category_id";

    let mut count_qb = QueryBuilder::<Postgres>::new(format!("SELECT count(*){FROM}"));
    where_sql(&mut count_qb);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);

    let mut qb = QueryBuilder::<Postgres>::new(select_item());
    where_sql(&mut qb);
    if matches!(tab, TAB_CLOSED | "ALL") {
        qb.push(" ORDER BY COALESCE(r.done_at, r.reported_at) DESC, r.id");
    } else {
        // Cấp thiết lên trước, rồi yêu cầu cũ nhất trước (không để yêu cầu chờ lâu bị bỏ quên)
        qb.push(" ORDER BY CASE r.priority WHEN 'URGENT' THEN 0 WHEN 'WEEKLY' THEN 1 ELSE 2 END, r.reported_at ASC, r.id");
    }
    qb.push(" LIMIT ").push_bind(page_size).push(" OFFSET ").push_bind((page - 1) * page_size);
    let mut rows: Vec<ItemRow> = qb.build_query_as().fetch_all(pool).await?;
    fill_claimers(main, &mut rows).await?;

    let mut cq = QueryBuilder::<Postgres>::new(format!(
        "SELECT count(*) FILTER (WHERE r.status = 'OPEN'), count(*) FILTER (WHERE r.status = 'IN_PROGRESS'), \
                count(*) FILTER (WHERE {WAITING_SQL}), count(*) FILTER (WHERE {CLOSED_SQL}) \
         FROM facility_repairs r WHERE true"
    ));
    visibility(&mut cq, a);
    period_where(&mut cq, bounds);
    let c: (i64, i64, i64, i64) = cq.build_query_as().fetch_one(pool).await?;

    Ok(RepairRows {
        items: rows.into_iter().map(ItemRow::into_item).collect(),
        total,
        page,
        page_size,
        counts: RepairCounts { open: c.0, in_progress: c.1, waiting: c.2, closed: c.3 },
        me: Me { id: a.id.to_string(), is_admin: a.is_admin, can_handle: a.can_handle },
    })
}

/// Home card numbers: the same visibility and status groups as the list tabs, plus tickets closed this month (Vietnam time).
pub async fn summary(main: &PgPool, a: &Actor) -> Result<RepairSummary, sqlx::Error> {
    let pool = &data(main);
    let mut qb = QueryBuilder::<Postgres>::new(format!(
        "SELECT count(*) FILTER (WHERE r.status = 'OPEN'), count(*) FILTER (WHERE r.status = 'IN_PROGRESS'), \
                count(*) FILTER (WHERE {WAITING_SQL}), \
                count(*) FILTER (WHERE {CLOSED_SQL} AND r.done_at >= (date_trunc('month', now() AT TIME ZONE {TZ}) AT TIME ZONE {TZ})), \
                EXTRACT(MONTH FROM now() AT TIME ZONE {TZ})::int \
         FROM facility_repairs r WHERE true"
    ));
    visibility(&mut qb, a);
    let (waiting, in_progress, pending_approval, closed_this_month, month): (i64, i64, i64, i64, i32) =
        qb.build_query_as().fetch_one(pool).await?;
    Ok(RepairSummary { waiting, in_progress, pending_approval, closed_this_month, month: month as u32 })
}

pub async fn detail(main: &PgPool, a: &Actor, id: &str) -> Result<Option<RepairDetail>, sqlx::Error> {
    let pool = &data(main);
    let Ok(rid) = Uuid::parse_str(id.trim()) else { return Ok(None) };
    let mut qb = QueryBuilder::<Postgres>::new(select_item());
    qb.push(" WHERE r.id = ").push_bind(rid);
    visibility(&mut qb, a);
    let Some(row): Option<ItemRow> = qb.build_query_as().fetch_optional(pool).await? else { return Ok(None) };
    let mut one = [row];
    fill_claimers(main, &mut one).await?;
    let [row] = one;
    let item = row.into_item();

    type Extra = (Option<Uuid>, Option<String>, Option<String>, Option<String>, Option<String>, String, String, Option<Uuid>, Option<Uuid>, Option<Uuid>);
    let x: Extra = sqlx::query_as(
        "SELECT r.equipment_id, r.confirm_note, r.reason, to_char(r.parts_eta, 'DD/MM/YYYY'), r.legacy_links, r.area, r.location_detail, \
                r.reported_by, r.claimed_by, r.done_by FROM facility_repairs r WHERE r.id = $1",
    )
    .bind(rid)
    .fetch_one(pool)
    .await?;
    let (equipment_id, confirm_note, reason, parts_eta, legacy_links, area, location_detail, reported_by, claimed_by, done_by) = x;

    let raw_events: Vec<(String, Option<Uuid>, Option<String>, String)> = sqlx::query_as(&format!(
        "SELECT ev.kind, ev.user_id, ev.note, to_char(ev.created_at AT TIME ZONE {TZ}, {LONG}) \
         FROM facility_repair_events ev WHERE ev.repair_id = $1 ORDER BY ev.created_at, ev.id"
    ))
    .bind(rid)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = raw_events.iter().filter_map(|e| e.1).collect();
    let names = lookup::user_names(main, &ids).await?;
    let events: Vec<(String, String, Option<String>, String)> = raw_events
        .into_iter()
        .map(|(kind, user, note, at)| (kind, lookup::user_label(&names, user).unwrap_or_else(|| "Hệ thống".to_string()), note, at))
        .collect();
    let parts: Vec<(String, String, i32)> = sqlx::query_as("SELECT kind, name, quantity FROM facility_repair_parts WHERE repair_id = $1 ORDER BY created_at, id").bind(rid).fetch_all(pool).await?;
    let photos: Vec<(Uuid, String, String, bool)> =
        sqlx::query_as("SELECT id, stage, file_name, drive_file_id IS NULL FROM facility_repair_photos WHERE repair_id = $1 ORDER BY created_at, id").bind(rid).fetch_all(pool).await?;

    let device = match equipment_id {
        Some(eid) => device_info(main, eid).await?,
        None => None,
    };

    let allowed = logic::allowed(&Ctx {
        status: &item.status,
        confirm: item.confirm_status.as_deref(),
        is_reporter: reported_by == Some(a.id),
        is_claimer: claimed_by == Some(a.id),
        is_done_by: done_by == Some(a.id),
        is_admin: a.is_admin,
        can_handle: a.can_handle,
    });

    Ok(Some(RepairDetail {
        item,
        area,
        location_detail,
        confirm_note,
        reason,
        parts_eta,
        legacy_links,
        events: events.into_iter().map(|(kind, user, note, at)| EventItem { kind, user, note, at }).collect(),
        parts: parts.into_iter().map(|(kind, name, quantity)| PartItem { kind, name, quantity }).collect(),
        photos: photos.into_iter().map(|(id, stage, name, pending)| PhotoItem { id: id.to_string(), stage, name, pending }).collect(),
        device,
        allowed,
    }))
}

async fn device_info(main: &PgPool, eid: Uuid) -> Result<Option<DeviceInfo>, sqlx::Error> {
    // Phần 2: thiết bị qua bản sao (database của Phiếu); lần bảo trì, sửa chữa gần nhất ở database của nhóm đó
    let row: Option<(String, String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT e.code, e.name, COALESCE(e.group_name, ''), e.location, e.out_of_service_at IS NOT NULL FROM equipment_lookup e WHERE e.id = $1",
    )
    .bind(eid)
    .fetch_optional(&data(main))
    .await?;
    let Some((code, name, group_name, location, out_of_service)) = row else { return Ok(None) };
    let last_maintenance: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT to_char(performed_on, 'DD/MM/YYYY'), form FROM maintenance_log_entries WHERE upper(equipment_code) = upper($1) ORDER BY performed_on DESC, created_at DESC LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(&routing::pool_or(BAO_TRI, main))
    .await?;
    let last_repair: Option<(String, String)> = sqlx::query_as(
        "SELECT to_char(recorded_on, 'DD/MM/YYYY'), title FROM repair_log_entries WHERE upper(equipment_code) = upper($1) ORDER BY recorded_on DESC, created_at DESC LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(&routing::pool_or(SUA_CHUA, main))
    .await?;
    let join = |date: String, text: Option<String>| match text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
        Some(t) => format!("{date} · {t}"),
        None => date,
    };
    Ok(Some(DeviceInfo {
        id: eid.to_string(),
        code,
        name,
        group_name,
        location,
        out_of_service,
        last_maintenance: last_maintenance.map(|(d, f)| join(d, f)),
        last_repair: last_repair.map(|(d, t)| join(d, Some(t))),
    }))
}

pub async fn options(main: &PgPool, a: &Actor) -> Result<Options, sqlx::Error> {
    let categories = categories(main, false).await?;
    let areas: Vec<String> = sqlx::query_scalar("SELECT name FROM repair_areas WHERE is_active ORDER BY sort_order, lower(name)").fetch_all(&data(main)).await?;
    let my_department: String = match a.department_id {
        Some(d) => sqlx::query_scalar("SELECT name FROM departments WHERE id = $1").bind(d).fetch_optional(main).await?.unwrap_or_default(),
        None => String::new(),
    };
    Ok(Options {
        categories,
        areas,
        units: ["cái", "chiếc", "bộ", "m", "m²", "cuộn", "lần"].iter().map(|s| s.to_string()).collect(),
        my_department,
        my_name: a.full_name.clone(),
    })
}

pub async fn categories(main: &PgPool, include_inactive: bool) -> Result<Vec<Category>, sqlx::Error> {
    let pool = &data(main);
    let rows: Vec<(Uuid, String, bool, bool)> = sqlx::query_as(&format!(
        "SELECT id, name, requires_location, is_active FROM repair_categories {} ORDER BY sort_order, lower(name)",
        if include_inactive { "" } else { "WHERE is_active" }
    ))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id, name, requires_location, is_active)| Category { id: id.to_string(), name, requires_location, is_active }).collect())
}

pub async fn areas(main: &PgPool) -> Result<Vec<AreaItem>, sqlx::Error> {
    let pool = &data(main);
    let rows: Vec<(Uuid, String, bool)> = sqlx::query_as("SELECT id, name, is_active FROM repair_areas ORDER BY sort_order, lower(name)").fetch_all(pool).await?;
    Ok(rows.into_iter().map(|(id, name, is_active)| AreaItem { id: id.to_string(), name, is_active }).collect())
}

pub async fn search_devices(main: &PgPool, query: &str) -> Result<Vec<DeviceHit>, sqlx::Error> {
    // Phần 2 (B3 b): tìm thiết bị trong bản sao tra cứu ở database của Phiếu yêu cầu
    let pool = &data(main);
    let q = query.trim();
    // Mở từ danh sách thiết bị: truyền thẳng ID thiết bị
    if let Ok(id) = Uuid::parse_str(q) {
        return by_ids(pool, &[id]).await;
    }
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let pattern = like_pattern(q);
    // Biểu thức ở WHERE trùng với chỉ mục trigram (migration 0022) nên tìm nhanh cả khi nhiều thiết bị.
    // `e.code || ''` ở ORDER BY để bộ lập kế hoạch không duyệt theo chỉ mục mã (rất chậm khi không có kết quả).
    let rows: Vec<(Uuid, String, String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, COALESCE(e.group_name, ''), e.location, e.out_of_service_at IS NOT NULL \
         FROM equipment_lookup e \
         WHERE e.deleted_at IS NULL AND (coalesce(e.code, '') || ' ' || coalesce(e.name, '') || ' ' || coalesce(e.device_code, '')) ILIKE $1 ESCAPE '\\' \
         ORDER BY (upper(e.code) = upper($2)) DESC, e.code || '' LIMIT 15",
    )
    .bind(&pattern)
    .bind(q)
    .fetch_all(pool)
    .await?;
    attach_active(pool, rows).await
}

async fn by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<DeviceHit>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, COALESCE(e.group_name, ''), e.location, e.out_of_service_at IS NOT NULL FROM equipment_lookup e \
         WHERE e.deleted_at IS NULL AND e.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    attach_active(pool, rows).await
}

async fn attach_active(pool: &PgPool, rows: Vec<(Uuid, String, String, String, Option<String>, bool)>) -> Result<Vec<DeviceHit>, sqlx::Error> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.0).collect();
    let active: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT equipment_id, code, status FROM facility_repairs WHERE equipment_id = ANY($1) AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP')")
            .bind(&ids)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(id, code, name, group_name, location, out_of_service)| {
            let act = active.iter().find(|(e, _, _)| *e == id);
            DeviceHit {
                id: id.to_string(),
                code,
                name,
                group_name,
                location,
                out_of_service,
                active_code: act.map(|(_, c, _)| c.clone()),
                active_label: act.map(|(_, _, s)| logic::status_label(s, None).to_string()),
            }
        })
        .collect())
}

pub async fn badges(main: &PgPool, ids: &[String]) -> Result<Vec<Badge>, sqlx::Error> {
    let pool = &data(main);
    let ids: Vec<Uuid> = ids.iter().take(500).filter_map(|s| Uuid::parse_str(s.trim()).ok()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let active: Vec<(Uuid, Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT equipment_id, id, status, confirm_status FROM facility_repairs \
         WHERE equipment_id = ANY($1) AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP')",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let off: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM equipment_lookup WHERE id = ANY($1) AND out_of_service_at IS NOT NULL").bind(&ids).fetch_all(pool).await?;
    let mut out: Vec<Badge> = active
        .into_iter()
        .map(|(e, r, s, c)| Badge { equipment_id: e.to_string(), repair_id: r.to_string(), label: logic::status_label(&s, c.as_deref()).to_string(), out_of_service: false })
        .collect();
    for e in off {
        out.push(Badge { equipment_id: e.to_string(), repair_id: String::new(), label: "Ngưng sử dụng".to_string(), out_of_service: true });
    }
    Ok(out)
}

// ------------------------------------------------------------------ ghi

/// Báo sửa. Trả về (thông báo, id yêu cầu).
pub async fn report(main: &PgPool, a: &Actor, i: &ReportInput) -> Result<(String, String), RepairError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let mut audits = Vec::new();
    let cat_id = parse_id(&i.category_id).or_else(|_| invalid("Chọn hạng mục sửa chữa."))?;
    let cat: Option<(String, bool)> = sqlx::query_as("SELECT name, requires_location FROM repair_categories WHERE id = $1 AND is_active").bind(cat_id).fetch_optional(pool).await?;
    let Some((cat_name, cat_requires)) = cat else { return invalid("Hạng mục không còn dùng. Chọn hạng mục khác.") };

    let equipment_id = if i.equipment_id.trim().is_empty() { None } else { Some(parse_id(&i.equipment_id)?) };
    let mut target = i.target.trim().to_string();
    let mut area = i.area.trim().to_string();
    let detail = i.detail.trim().to_string();
    let mut eq_code: Option<String> = None;
    if let Some(eid) = equipment_id {
        let dev: Option<(String, String, Option<String>, bool)> =
            sqlx::query_as("SELECT code, name, location, out_of_service_at IS NOT NULL FROM equipment_lookup WHERE id = $1 AND deleted_at IS NULL").bind(eid).fetch_optional(pool).await?;
        let Some((code, name, location, off)) = dev else { return invalid("Không tìm thấy thiết bị (có thể đã bị ẩn).") };
        if off {
            return invalid(format!("{code} đã ngưng sử dụng (đã duyệt hủy), không báo sửa được."));
        }
        if target.is_empty() {
            target = name;
        }
        // Thiết bị đã có vị trí trong danh sách thì dùng làm khu vực nếu người báo không nhập
        if area.is_empty() && detail.is_empty() && !cat_requires {
            area = location.unwrap_or_default().trim().chars().take(80).collect();
        }
        eq_code = Some(code);
    }
    let unit = if i.unit.trim().is_empty() { "cái".to_string() } else { i.unit.trim().to_string() };
    if unit.chars().count() > 20 {
        return invalid("Đơn vị dài quá 20 ký tự.");
    }
    logic::validate_report(&logic::ReportInput {
        category_requires_location: cat_requires,
        has_equipment: equipment_id.is_some(),
        target: &target,
        area: &area,
        detail: &detail,
        description: &i.description,
        quantity: i.quantity,
        priority: &i.priority,
    })
    .map_err(RepairError::Invalid)?;
    let description = i.description.trim().to_string();

    let dept_name: String = match a.department_id {
        Some(d) => sqlx::query_scalar("SELECT name FROM departments WHERE id = $1").bind(d).fetch_optional(main).await?.unwrap_or_default(),
        None => String::new(),
    };

    let mut tx = pool.begin().await?;
    let inserted: Result<(Uuid, String), sqlx::Error> = sqlx::query_as(
        "INSERT INTO facility_repairs (equipment_id, description, severity, reported_by, category_id, department_id, department_name, requester_name, \
                                       target_name, area, location_detail, quantity, unit, priority) \
         VALUES ($1, $2, 'USABLE', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) RETURNING id, code",
    )
    .bind(equipment_id)
    .bind(&description)
    .bind(a.id)
    .bind(cat_id)
    .bind(a.department_id)
    .bind(&dept_name)
    .bind(&a.full_name)
    .bind(&target)
    .bind(&area)
    .bind(&detail)
    .bind(i.quantity as i32)
    .bind(&unit)
    .bind(&i.priority)
    .fetch_one(&mut *tx)
    .await;
    let (rid, code) = match inserted {
        Ok(v) => v,
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("facility_repairs_one_active_key") => {
            return invalid(format!("{} đã có yêu cầu sửa đang xử lý. Mở yêu cầu đó để ghi chú thêm.", eq_code.unwrap_or_else(|| "Thiết bị này".to_string())));
        }
        Err(e) => return Err(e.into()),
    };
    event(&mut tx, rid, a.id, "REPORT", Some(&description)).await?;
    log(&mut audits, a.id, rid, "CREATE", format!("Báo sửa {code} ({cat_name}): {target}"), json!({}), json!({ "code": code, "priority": i.priority, "category": cat_name }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    Ok((format!("Đã gửi yêu cầu {code}"), rid.to_string()))
}

struct Locked {
    status: String,
    confirm: Option<String>,
    reported_by: Option<Uuid>,
    claimed_by: Option<Uuid>,
    done_by: Option<Uuid>,
    code: String,
    claimer_name: Option<String>,
    equipment_id: Option<Uuid>,
}

impl Locked {
    fn allowed(&self, a: &Actor) -> logic::Allowed {
        logic::allowed(&Ctx {
            status: &self.status,
            confirm: self.confirm.as_deref(),
            is_reporter: self.reported_by == Some(a.id),
            is_claimer: self.claimed_by == Some(a.id),
            is_done_by: self.done_by == Some(a.id),
            is_admin: a.is_admin,
            can_handle: a.can_handle,
        })
    }
}

async fn lock(main: &PgPool, conn: &mut PgConnection, a: &Actor, rid: Uuid) -> Result<Locked, RepairError> {
    type Row = (String, Option<String>, Option<Uuid>, Option<Uuid>, Option<Uuid>, String, Option<String>, Option<Uuid>, Option<Uuid>);
    let row: Option<Row> = sqlx::query_as(
        "SELECT r.status, r.confirm_status, r.reported_by, r.claimed_by, r.done_by, r.code, NULL::text, r.equipment_id, r.department_id \
         FROM facility_repairs r WHERE r.id = $1 FOR UPDATE OF r",
    )
    .bind(rid)
    .fetch_optional(conn)
    .await?;
    match row {
        // Người xem thường chỉ biết tới yêu cầu của mình/bộ phận mình
        Some((_, _, reported_by, _, _, _, _, _, dept)) if !a.can_handle && reported_by != Some(a.id) && (a.department_id.is_none() || dept != a.department_id) => invalid("Không tìm thấy yêu cầu sửa."),
        Some((status, confirm, reported_by, claimed_by, done_by, code, _, equipment_id, _)) => {
            // Phần 2 (C6 a): tên người nhận đọc ở database chính
            let names = lookup::user_names(main, &claimed_by.into_iter().collect::<Vec<_>>()).await?;
            let claimer_name = lookup::user_label(&names, claimed_by);
            Ok(Locked { status, confirm, reported_by, claimed_by, done_by, code, claimer_name, equipment_id })
        }
        None => invalid("Không tìm thấy yêu cầu sửa."),
    }
}

/// Kỹ thuật xác nhận thông tin: "ACCEPTED" | "NEED_INFO" | "REJECTED".
pub async fn confirm(main: &PgPool, a: &Actor, id: &str, decision: &str, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, logic::MAX_TEXT, "Ghi chú", decision != "ACCEPTED")?;
    if !matches!(decision, "ACCEPTED" | "NEED_INFO" | "REJECTED") {
        return invalid("Chọn cách xác nhận.");
    }
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).confirm {
        return invalid(if l.status == "OPEN" { "Bạn không có quyền xác nhận yêu cầu này." } else { "Yêu cầu này đã được xử lý, không xác nhận lại được." });
    }
    match decision {
        "ACCEPTED" | "NEED_INFO" => {
            sqlx::query("UPDATE facility_repairs SET confirm_status = $2, confirmed_by = $3, confirmed_at = now(), confirm_note = $4, sheet_dirty = true WHERE id = $1")
                .bind(rid)
                .bind(decision)
                .bind(a.id)
                .bind(&note)
                .execute(&mut *tx)
                .await?;
        }
        _ => {
            sqlx::query(
                "UPDATE facility_repairs SET status = 'REJECTED', confirm_status = NULL, confirmed_by = $2, confirmed_at = now(), confirm_note = $3, reason = $3, \
                        done_by = $2, done_at = now(), sheet_dirty = true WHERE id = $1",
            )
            .bind(rid)
            .bind(a.id)
            .bind(&note)
            .execute(&mut *tx)
            .await?;
        }
    }
    let kind = match decision {
        "ACCEPTED" => "CONFIRM",
        "NEED_INFO" => "NEED_INFO",
        _ => "REJECT",
    };
    event(&mut tx, rid, a.id, kind, note.as_deref()).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("{} {}", logic::status_label("OPEN", Some(decision)), l.code), json!({ "status": l.status }), json!({ "decision": decision }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    let msg = match decision {
        "ACCEPTED" => format!("Đã xác nhận {}", l.code),
        "NEED_INFO" => format!("Đã yêu cầu người báo bổ sung thông tin cho {}", l.code),
        _ => format!("Đã từ chối {}", l.code),
    };
    Ok((msg, rid.to_string()))
}

/// Nhận sửa: lưu người nhận và giờ nhận (kèm xác nhận ngầm nếu chưa xác nhận). Đã có người nhận thì báo rõ ai nhận.
pub async fn claim(main: &PgPool, a: &Actor, id: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !a.can_handle {
        return invalid("Bạn không có quyền nhận sửa.");
    }
    match l.status.as_str() {
        "OPEN" => {}
        "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP" => {
            let who = l.claimer_name.clone().unwrap_or_else(|| "người khác".to_string());
            return invalid(if l.claimed_by == Some(a.id) { format!("Bạn đã nhận sửa {} rồi.", l.code) } else { format!("{who} đã nhận sửa {} trước bạn.", l.code) });
        }
        _ => return invalid(format!("Yêu cầu {} đã đóng.", l.code)),
    }
    if l.confirm.as_deref() == Some("NEED_INFO") {
        return invalid(format!("{} đang chờ người báo bổ sung thông tin. Xác nhận lại sau khi họ trả lời.", l.code));
    }
    sqlx::query(
        "UPDATE facility_repairs SET status = 'IN_PROGRESS', claimed_by = $2, claimed_at = now(), sheet_dirty = true, \
                confirm_status = COALESCE(confirm_status, 'ACCEPTED'), confirmed_by = COALESCE(confirmed_by, $2), confirmed_at = COALESCE(confirmed_at, now()) \
         WHERE id = $1 AND status = 'OPEN'",
    )
    .bind(rid)
    .bind(a.id)
    .execute(&mut *tx)
    .await?;
    event(&mut tx, rid, a.id, "CLAIM", None).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("Nhận sửa {}", l.code), json!({ "status": "OPEN" }), json!({ "status": "IN_PROGRESS", "claimed_by": a.id.to_string() }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    Ok((format!("Đã nhận sửa {}", l.code), rid.to_string()))
}

/// Trả lại hàng đợi: chỉ người đã nhận hoặc Admin.
pub async fn release(main: &PgPool, a: &Actor, id: &str, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, logic::MAX_TEXT, "Ghi chú", false)?;
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).release {
        return invalid(match (&l.claimer_name, l.status.as_str()) {
            (Some(who), "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR") => format!("Chỉ {who} hoặc Admin mới trả lại hàng đợi được."),
            _ => "Chỉ trả lại được yêu cầu đang sửa hoặc đang chờ.".to_string(),
        });
    }
    sqlx::query("UPDATE facility_repairs SET status = 'OPEN', claimed_by = NULL, claimed_at = NULL, sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    event(&mut tx, rid, a.id, "RELEASE", note.as_deref()).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("Trả lại hàng đợi {}", l.code), json!({ "status": l.status }), json!({ "status": "OPEN" }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    Ok((format!("Đã trả {} về hàng đợi", l.code), rid.to_string()))
}

fn parse_eta(raw: &str) -> Result<Option<NaiveDate>, RepairError> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(t, "%Y-%m-%d").map(Some).or_else(|_| invalid("Ngày dự kiến có vật tư không đúng."))
}

/// Ghi kết quả: hoạt động bình thường, thiếu vật tư, chờ nhà thầu, không thực hiện, đề xuất hủy, hoặc tiếp tục sửa.
pub async fn record_result(main: &PgPool, a: &Actor, id: &str, i: &ResultInput) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let reason = clean_text(&i.reason, logic::MAX_TEXT, "Ghi chú", false)?;
    let mut parts: Vec<PartInput> = Vec::new();
    for p in &i.parts {
        let name = p.name.trim();
        if name.is_empty() {
            continue;
        }
        if name.chars().count() > 120 {
            return invalid("Tên vật tư dài quá 120 ký tự.");
        }
        if !(1..=100_000).contains(&p.quantity) {
            return invalid("Số lượng vật tư phải từ 1 đến 100000.");
        }
        parts.push(PartInput { kind: if p.kind == "THIET_BI" { "THIET_BI".into() } else { "VAT_TU".into() }, name: name.to_string(), quantity: p.quantity });
    }
    if parts.len() > 30 {
        return invalid("Tối đa 30 dòng vật tư.");
    }
    logic::validate_result(&i.outcome, reason.as_deref().unwrap_or(""), parts.len()).map_err(RepairError::Invalid)?;
    let eta = parse_eta(&i.eta)?;

    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).result {
        return invalid(match &l.claimer_name {
            Some(who) if matches!(l.status.as_str(), "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR") => format!("Chỉ {who} hoặc Admin mới ghi kết quả được."),
            _ => "Chỉ ghi kết quả được cho yêu cầu đang sửa hoặc đang chờ.".to_string(),
        });
    }
    let (new_status, kind) = match i.outcome.as_str() {
        "DONE" => ("DONE", "DONE"),
        "WAITING_PARTS" => ("WAITING_PARTS", "PARTS"),
        "WAITING_VENDOR" => ("WAITING_VENDOR", "VENDOR"),
        "NOT_DONE" => ("NOT_DONE", "NOT_DONE"),
        "PROPOSE_SCRAP" => ("PROPOSE_SCRAP", "SCRAP_PROPOSE"),
        _ => ("IN_PROGRESS", "NOTE"),
    };
    let closes = logic::is_closed(new_status);
    sqlx::query(
        "UPDATE facility_repairs SET status = $2, reason = $3, resolution = CASE WHEN $2 = 'DONE' THEN $3 ELSE resolution END, \
                parts_eta = CASE WHEN $2 = 'WAITING_PARTS' THEN $4 ELSE parts_eta END, \
                done_by = CASE WHEN $5 THEN $6 ELSE NULL END, done_at = CASE WHEN $5 THEN now() ELSE NULL END, sheet_dirty = true \
         WHERE id = $1",
    )
    .bind(rid)
    .bind(new_status)
    .bind(&reason)
    .bind(eta)
    .bind(closes)
    .bind(a.id)
    .execute(&mut *tx)
    .await?;
    if new_status == "WAITING_PARTS" {
        sqlx::query("DELETE FROM facility_repair_parts WHERE repair_id = $1").bind(rid).execute(&mut *tx).await?;
        for p in &parts {
            sqlx::query("INSERT INTO facility_repair_parts (repair_id, kind, name, quantity) VALUES ($1, $2, $3, $4)").bind(rid).bind(&p.kind).bind(&p.name).bind(p.quantity as i32).execute(&mut *tx).await?;
        }
    }
    let note_text = match (new_status, &reason) {
        ("WAITING_PARTS", r) => {
            let list = parts.iter().map(|p| format!("{} x{}", p.name, p.quantity)).collect::<Vec<_>>().join("; ");
            Some(match r {
                Some(r) => format!("{list}. {r}"),
                None => list,
            })
        }
        (_, r) => r.clone(),
    };
    event(&mut tx, rid, a.id, kind, note_text.as_deref().or(if kind == "NOTE" { Some("Tiếp tục sửa") } else { None })).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("{} {}", logic::result_label(new_status).to_string() + if new_status == "IN_PROGRESS" { "Tiếp tục sửa" } else { "" }, l.code), json!({ "status": l.status }), json!({ "status": new_status, "reason": reason }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    let msg = match new_status {
        "DONE" => format!("Đã ghi {} hoạt động bình thường", l.code),
        "WAITING_PARTS" => format!("Đã ghi {} đang thiếu vật tư", l.code),
        "WAITING_VENDOR" => format!("Đã ghi {} đang chờ nhà thầu ngoài", l.code),
        "NOT_DONE" => format!("Đã ghi {} không thực hiện", l.code),
        "PROPOSE_SCRAP" => format!("Đã đề xuất hủy {}; chờ Admin duyệt", l.code),
        _ => format!("{} tiếp tục sửa", l.code),
    };
    Ok((msg, rid.to_string()))
}

/// Ghi chú: yêu cầu còn mới thì người báo hoặc kỹ thuật ghi được; đang xử lý thì chỉ người nhận hoặc Admin.
pub async fn add_note(main: &PgPool, a: &Actor, id: &str, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, logic::MAX_TEXT, "Ghi chú", true)?.unwrap_or_default();
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).note {
        return invalid(if logic::is_closed(&l.status) { "Yêu cầu đã đóng, không ghi chú thêm được.".to_string() } else { "Bạn không có quyền ghi chú cho yêu cầu này.".to_string() });
    }
    // Người báo trả lời yêu cầu bổ sung thông tin: đưa về chờ kỹ thuật xác nhận lại
    if l.status == "OPEN" && l.confirm.as_deref() == Some("NEED_INFO") && l.reported_by == Some(a.id) {
        sqlx::query("UPDATE facility_repairs SET confirm_status = NULL, sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    } else {
        sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    }
    event(&mut tx, rid, a.id, "NOTE", Some(&note)).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("Ghi chú {}: {note}", l.code), json!({}), json!({ "note": note }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    Ok(("Đã lưu ghi chú".to_string(), rid.to_string()))
}

/// Admin duyệt hoặc từ chối đề xuất hủy. Duyệt: thiết bị (nếu có) chuyển "Ngưng sử dụng", KHÔNG xóa khỏi danh sách.
pub async fn decide_scrap(main: &PgPool, a: &Actor, id: &str, approve: bool, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let mut scrapped: Option<(Uuid, bool, routing::Writer)> = None;
    let note = clean_text(note, logic::MAX_TEXT, "Lý do", !approve)?;
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).scrap_decide {
        return invalid(if l.status == "PROPOSE_SCRAP" { "Chỉ Admin mới duyệt hủy được." } else { "Yêu cầu này không ở trạng thái chờ duyệt hủy." });
    }
    if approve {
        sqlx::query(
            "UPDATE facility_repairs SET status = 'SCRAPPED', done_by = $2, done_at = now(), scrap_decided_by = $2, scrap_decided_at = now(), \
                    reason = COALESCE($3, reason), sheet_dirty = true WHERE id = $1",
        )
        .bind(rid)
        .bind(a.id)
        .bind(&note)
        .execute(&mut *tx)
        .await?;
        if let Some(eid) = l.equipment_id {
            let why: Option<String> = sqlx::query_scalar("SELECT reason FROM facility_repairs WHERE id = $1").bind(rid).fetch_one(&mut *tx).await?;
            // Phần 2 (E1 a): thiết bị thuộc nhóm Danh sách thiết bị (có thể ở database khác). Ghi lần lượt: thiết bị
            // trước khi lưu phiếu; lỗi thì phiếu không lưu (transaction bỏ đi), báo lỗi. Lưu phiếu lỗi thì trả thiết bị lại.
            let ew = routing::writer_with(THIET_BI, main).map_err(RepairError::Invalid)?;
            let changed = sqlx::query("UPDATE equipment SET out_of_service_at = now(), out_of_service_reason = $2 WHERE id = $1 AND out_of_service_at IS NULL")
                .bind(eid)
                .bind(why)
                .execute(&ew.pool)
                .await?
                .rows_affected();
            scrapped = Some((eid, changed > 0, ew));
        }
        event(&mut tx, rid, a.id, "SCRAP_APPROVE", note.as_deref()).await?;
    } else {
        sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', scrap_decided_by = $2, scrap_decided_at = now(), sheet_dirty = true WHERE id = $1")
            .bind(rid)
            .bind(a.id)
            .execute(&mut *tx)
            .await?;
        event(&mut tx, rid, a.id, "SCRAP_DENY", note.as_deref()).await?;
    }
    log(&mut audits, a.id, rid, "UPDATE", format!("{} đề xuất hủy {}", if approve { "Duyệt" } else { "Từ chối" }, l.code), json!({ "status": l.status }), json!({ "approve": approve }));
    if let Err(e) = tx.commit().await {
        // E1 (a): lưu phiếu lỗi thì trả thiết bị về như trước (chỉ khi lần này đã đổi)
        if let Some((eid, true, ew)) = &scrapped {
            let _ = sqlx::query("UPDATE equipment SET out_of_service_at = NULL, out_of_service_reason = NULL WHERE id = $1").bind(eid).execute(&ew.pool).await;
        }
        return Err(e.into());
    }
    if let Some((_, changed, ew)) = scrapped {
        drop(ew);
        if changed {
            lookup::after_equipment_write(main).await;
        }
    }
    flush(main, audits).await?;
    crate::server::scheduler::wake();
    Ok((if approve { format!("Đã duyệt hủy: {} chuyển sang Ngưng sử dụng", l.code) } else { format!("Đã từ chối hủy; {} quay lại đang sửa", l.code) }, rid.to_string()))
}

// ------------------------------------------------------------------ danh mục (Admin)

pub async fn save_category(main: &PgPool, a: &Actor, id: &str, name: &str, requires_location: bool, is_active: bool) -> Result<String, RepairError> {
    let name = clean_text(name, 60, "Tên hạng mục", true)?.unwrap_or_default();
    let w = writer(main)?;
    let pool = &w.pool;
    let res = if id.trim().is_empty() {
        sqlx::query("INSERT INTO repair_categories (name, requires_location, is_active, sort_order) VALUES ($1, $2, $3, COALESCE((SELECT max(sort_order) + 10 FROM repair_categories), 10))")
            .bind(&name)
            .bind(requires_location)
            .bind(is_active)
            .execute(pool)
            .await
    } else {
        let cid = parse_id(id)?;
        sqlx::query("UPDATE repair_categories SET name = $2, requires_location = $3, is_active = $4 WHERE id = $1").bind(cid).bind(&name).bind(requires_location).bind(is_active).execute(pool).await
    };
    match res {
        Ok(r) if r.rows_affected() == 0 => invalid("Không tìm thấy hạng mục."),
        Ok(_) => {
            audit(main, a.id, format!("Hạng mục sửa chữa: {name}")).await?;
            Ok(format!("Đã lưu hạng mục “{name}”"))
        }
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("repair_categories_name_uq") => invalid(format!("Đã có hạng mục tên “{name}”.")),
        Err(e) => Err(e.into()),
    }
}

pub async fn save_area(main: &PgPool, a: &Actor, id: &str, name: &str, is_active: bool) -> Result<String, RepairError> {
    let name = clean_text(name, 80, "Tên khu vực", true)?.unwrap_or_default();
    let w = writer(main)?;
    let pool = &w.pool;
    let res = if id.trim().is_empty() {
        sqlx::query("INSERT INTO repair_areas (name, is_active, sort_order) VALUES ($1, $2, COALESCE((SELECT max(sort_order) + 10 FROM repair_areas), 10))").bind(&name).bind(is_active).execute(pool).await
    } else {
        let aid = parse_id(id)?;
        sqlx::query("UPDATE repair_areas SET name = $2, is_active = $3 WHERE id = $1").bind(aid).bind(&name).bind(is_active).execute(pool).await
    };
    match res {
        Ok(r) if r.rows_affected() == 0 => invalid("Không tìm thấy khu vực."),
        Ok(_) => {
            audit(main, a.id, format!("Khu vực sửa chữa: {name}")).await?;
            Ok(format!("Đã lưu khu vực “{name}”"))
        }
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("repair_areas_name_uq") => invalid(format!("Đã có khu vực tên “{name}”.")),
        Err(e) => Err(e.into()),
    }
}

pub async fn audit(pool: &PgPool, user: Uuid, summary: String) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) VALUES ($1, 'facility_repair_settings', NULL, 'UPDATE', $2, NULL, NULL)")
        .bind(user)
        .bind(summary)
        .execute(pool)
        .await?;
    Ok(())
}

// ------------------------------------------------------------------ ảnh

#[derive(Debug)]
pub struct PhotoTarget {
    pub repair_id: Uuid,
    pub code: String,
    pub folder_label: String,
    /// "yyyy-mm" của ngày báo (giờ Việt Nam)
    pub month: String,
}

/// Kiểm quyền thêm ảnh và số ảnh tối đa; trả về thông tin để đặt tên/thư mục.
pub async fn photo_target(main: &PgPool, a: &Actor, repair_id: &str, stage: &str) -> Result<PhotoTarget, RepairError> {
    let rid = parse_id(repair_id)?;
    let mut conn = data(main).acquire().await?;
    let l = {
        // Không cần khóa ghi: chỉ đọc để kiểm quyền
        type Row = (String, Option<Uuid>, Option<Uuid>, Option<Uuid>, String, Option<String>, String, Option<Uuid>);
        let row: Option<Row> = sqlx::query_as(
            "SELECT r.status, r.reported_by, r.claimed_by, r.done_by, r.code, e.code, to_char(r.reported_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM'), r.department_id \
             FROM facility_repairs r LEFT JOIN equipment_lookup e ON e.id = r.equipment_id WHERE r.id = $1",
        )
        .bind(rid)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((status, reported_by, claimed_by, done_by, code, eq_code, month, dept)) = row else { return invalid("Không tìm thấy yêu cầu sửa.") };
        if !a.can_handle && reported_by != Some(a.id) && (a.department_id.is_none() || dept != a.department_id) {
            return invalid("Không tìm thấy yêu cầu sửa.");
        }
        (status, reported_by, claimed_by, done_by, code, eq_code, month)
    };
    let (status, reported_by, claimed_by, done_by, code, eq_code, month) = l;
    if !logic::can_attach(stage, &status, reported_by == Some(a.id), claimed_by == Some(a.id) || done_by == Some(a.id), a.is_admin) {
        return invalid("Bạn không thêm được ảnh cho yêu cầu này ở bước này.");
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repair_photos WHERE repair_id = $1 AND stage = $2").bind(rid).bind(stage).fetch_one(&mut *conn).await?;
    if n as usize >= logic::MAX_PHOTOS_PER_STAGE {
        return invalid(format!("Mỗi bước tối đa {} ảnh.", logic::MAX_PHOTOS_PER_STAGE));
    }
    Ok(PhotoTarget { repair_id: rid, folder_label: eq_code.unwrap_or_else(|| code.clone()), code, month })
}

/// Lưu ảnh vào database trước (đảm bảo không mất khi Google trục trặc); trả về id ảnh.
pub async fn photo_insert(main: &PgPool, a: &Actor, t: &PhotoTarget, stage: &str, file_name: &str, mime: &str, data: &[u8]) -> Result<Uuid, RepairError> {
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO facility_repair_photos (repair_id, stage, file_name, mime, size_bytes, pending_data, uploaded_by) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(t.repair_id)
    .bind(stage)
    .bind(file_name)
    .bind(mime)
    .bind(data.len() as i32)
    .bind(data)
    .bind(a.id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id = $1").bind(t.repair_id).execute(&mut *tx).await?;
    event(&mut tx, t.repair_id, a.id, "PHOTO", Some(if stage == "REQUEST" { "Ảnh lúc báo" } else { "Ảnh kết quả" })).await?;
    tx.commit().await?;
    Ok(id)
}

/// Ảnh đã lên Drive: ghi ID file và xóa bản tạm; yêu cầu cần ghi lại lên Sheet (để có đường dẫn ảnh).
pub async fn photo_uploaded(main: &PgPool, photo_id: Uuid, drive_file_id: &str) -> Result<(), sqlx::Error> {
    let pool = &data(main);
    sqlx::query("UPDATE facility_repair_photos SET drive_file_id = $2, pending_data = NULL WHERE id = $1").bind(photo_id).bind(drive_file_id).execute(pool).await?;
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id = (SELECT repair_id FROM facility_repair_photos WHERE id = $1)").bind(photo_id).execute(pool).await?;
    Ok(())
}

pub struct PhotoFile {
    pub name: String,
    pub mime: String,
    pub drive_file_id: Option<String>,
    pub data: Option<Vec<u8>>,
}

/// Ảnh để xem (đã kiểm quyền xem yêu cầu chứa nó).
pub async fn photo_get(main: &PgPool, a: &Actor, photo_id: &str) -> Result<Option<PhotoFile>, sqlx::Error> {
    let pool = &data(main);
    let Ok(pid) = Uuid::parse_str(photo_id.trim()) else { return Ok(None) };
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT p.file_name, p.mime, p.drive_file_id, p.pending_data FROM facility_repair_photos p JOIN facility_repairs r ON r.id = p.repair_id WHERE p.id = ",
    );
    qb.push_bind(pid);
    visibility(&mut qb, a);
    let row: Option<(String, String, Option<String>, Option<Vec<u8>>)> = qb.build_query_as().fetch_optional(pool).await?;
    Ok(row.map(|(name, mime, drive_file_id, data)| PhotoFile { name, mime, drive_file_id, data }))
}
