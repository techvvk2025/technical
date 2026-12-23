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
    /// Trưởng bộ phận của `department_id`
    pub is_head: bool,
    /// Thấy mọi phiếu: Admin và người thuộc bộ phận kỹ thuật (mọi vai trò)
    pub is_tech: bool,
    /// Nhận sửa, giao, duyệt kết quả: Admin và Người quản trị thuộc bộ phận kỹ thuật
    pub can_handle: bool,
    /// Người theo dõi thuộc bộ phận kỹ thuật không tạo yêu cầu sửa chữa
    pub can_report: bool,
    /// Admin, Người quản trị thuộc bộ phận kỹ thuật (chưa xét quyền Nhận sửa): kết quả có hiệu lực ngay, không cần duyệt
    pub tech_editor: bool,
    /// Các kết quả được ghi (quyền "Kết quả: …", `logic::OUTCOME_FEATURES`)
    pub outcomes: Vec<&'static str>,
    /// Quyền "Chi tiết yêu cầu sửa chữa"
    pub can_detail: bool,
}

/// Quyền của một người theo bộ phận kỹ thuật đang chọn ở Cài đặt ứng dụng › MAINTENANCE REQUIRED. Chưa chọn thì giữ cách
/// cũ (Người quản trị trở lên là kỹ thuật) để không khóa ai.
pub async fn load_actor(main: &PgPool, id: Uuid, full_name: &str, department_id: Option<Uuid>, is_admin: bool, can_edit: bool) -> Result<Actor, sqlx::Error> {
    let row: Option<(Option<Uuid>, bool)> =
        sqlx::query_as("SELECT s.technical_department_id, u.is_department_head FROM users u CROSS JOIN facility_repair_settings s WHERE u.id = $1 AND s.id").bind(id).fetch_optional(main).await?;
    let (tech, is_head) = row.unwrap_or((None, false));
    let in_tech = tech.is_some() && tech == department_id;
    let is_tech = is_admin || if tech.is_some() { in_tech } else { can_edit };
    Ok(Actor {
        id,
        full_name: full_name.to_string(),
        department_id,
        is_admin,
        is_head: is_head && department_id.is_some(),
        is_tech,
        can_handle: is_admin || (is_tech && can_edit),
        can_report: can_edit || !in_tech,
        tech_editor: is_admin || (is_tech && can_edit),
        outcomes: logic::OUTCOMES.iter().map(|o| o.0).collect(),
        can_detail: true,
    })
}

impl Actor {
    /// Bỏ những việc không có quyền trong Cài đặt ứng dụng. `keys` = các tính năng người này được dùng (Admin: tất cả).
    pub fn limit(mut self, keys: &[String]) -> Self {
        let has = |k: &str| keys.iter().any(|x| x == k);
        self.can_handle &= has("suachua.claim");
        self.can_detail &= has("suachua.detail");
        self.outcomes.retain(|o| logic::OUTCOME_FEATURES.iter().any(|(k, f)| k == o && has(f)));
        self
    }

    /// Ghi kết quả cho phiếu Đang theo dõi (E5): cần quyền "Kết quả: Đang theo dõi"; Người theo dõi chỉ phiếu mình giữ.
    fn can_monitor(&self, claimed_by: Option<Uuid>) -> bool {
        self.outcomes.contains(&"MONITORING") && (self.tech_editor || claimed_by == Some(self.id))
    }

    /// Được xem phiếu (cùng luật với `visibility`).
    fn sees(&self, reported_by: Option<Uuid>, claimed_by: Option<Uuid>, dept: Option<Uuid>) -> bool {
        self.is_tech || claimed_by == Some(self.id) || reported_by == Some(self.id) || (self.department_id.is_some() && dept == self.department_id)
    }

    /// Người ngoài kỹ thuật (không giữ phiếu): phiếu Đang theo dõi hiện là "Đang sửa", không lộ thời hạn và ghi chú theo dõi.
    fn masked(&self, claimed_by: Option<Uuid>) -> bool {
        !self.is_tech && claimed_by != Some(self.id)
    }

    /// Điều kiện SQL của tab Đang sửa và tab Đang chờ duyệt theo người xem (phiếu Đang theo dõi nằm ở tab nào).
    fn tab_sql(&self) -> (String, String) {
        if self.is_tech {
            return ("r.status = 'IN_PROGRESS'".into(), WAITING_SQL.into());
        }
        let as_repairing = format!("(r.status = 'MONITORING' AND r.claimed_by IS DISTINCT FROM '{}'::uuid)", self.id);
        (format!("(r.status = 'IN_PROGRESS' OR {as_repairing})"), format!("({WAITING_SQL} AND NOT {as_repairing})"))
    }

    fn heads(&self, dept: Option<Uuid>) -> bool {
        self.is_head && self.department_id.is_some() && dept == self.department_id
    }
}

pub fn parse_id(raw: &str) -> Result<Uuid, RepairError> {
    Uuid::parse_str(raw.trim()).or_else(|_| invalid("Mã không hợp lệ"))
}

const TZ: &str = "'Asia/Ho_Chi_Minh'";
const SHORT: &str = "'DD/MM HH24:MI'";
const FULL: &str = "'DD/MM/YYYY HH24:MI'";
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

/// Ghi chú dài nhất của một dòng thời gian (ràng buộc `facility_repair_events_note_check`).
const MAX_NOTE: usize = 2000;

pub async fn event(conn: &mut PgConnection, repair: Uuid, user: Uuid, kind: &str, note: Option<&str>) -> Result<(), sqlx::Error> {
    let note: Option<String> = note.map(|n| n.chars().take(MAX_NOTE).collect());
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
    claimed_by: Option<Uuid>,
    claimed_at: Option<String>,
    closed_at: Option<String>,
    age_hours: f64,
    photos: i64,
    reported_by: Option<Uuid>,
    done_by: Option<Uuid>,
    department_id: Option<Uuid>,
    assigned_by: Option<Uuid>,
    pending_result: Option<Value>,
    pending_by: Option<Uuid>,
    reason: Option<String>,
    confirm_note: Option<String>,
    eta: Option<String>,
    follow: Option<String>,
}

/// Dữ liệu đọc thêm cho một trang phiếu (một lần cho cả trang): tên người, vật tư, dòng thời gian mới nhất.
#[derive(Default)]
struct Extras {
    names: std::collections::HashMap<Uuid, String>,
    parts: Vec<(Uuid, String, i32)>,
    /// (phiếu, loại, người, ghi chú, giờ) của dòng thời gian mới nhất (không tính thêm ảnh, ghi chú)
    last: Vec<(Uuid, String, Option<Uuid>, Option<String>, String)>,
}

async fn extras(main: &PgPool, rows: &[ItemRow]) -> Result<Extras, sqlx::Error> {
    let pool = &data(main);
    // Phiếu có dòng phản hồi trên thẻ: đang xử lý, hoặc Cần bổ sung
    let ids: Vec<Uuid> = rows.iter().filter(|r| logic::is_active(&r.status) && (r.status != "OPEN" || r.confirm_status.as_deref() == Some("NEED_INFO"))).map(|r| r.id).collect();
    // Phần 2 (C6 a, B6 b): tên người đọc ở database chính
    let mut who: Vec<Uuid> = rows.iter().flat_map(|r| [r.claimed_by, r.assigned_by, r.pending_by]).flatten().collect();
    let last_sql = format!(
        "SELECT DISTINCT ON (repair_id) repair_id, kind, user_id, note, to_char(created_at AT TIME ZONE {TZ}, {SHORT}) \
         FROM facility_repair_events WHERE repair_id = ANY($1) AND kind NOT IN ('PHOTO', 'NOTE') ORDER BY repair_id, created_at DESC, id"
    );
    // Ba câu độc lập chạy cùng lúc: chỉ chờ một vòng đi-về tới database (L043)
    let (parts, last, mut names) = tokio::try_join!(
        async {
            if ids.is_empty() {
                return Ok(Vec::new());
            }
            sqlx::query_as("SELECT repair_id, name, quantity FROM facility_repair_parts WHERE repair_id = ANY($1) ORDER BY created_at, id").bind(&ids).fetch_all(pool).await
        },
        async {
            if ids.is_empty() {
                return Ok(Vec::new());
            }
            sqlx::query_as(&last_sql).bind(&ids).fetch_all(pool).await
        },
        lookup::user_names(main, &who),
    )?;
    let mut x = Extras { parts, last, ..Default::default() };
    // Người ở dòng thời gian thường chính là người nhận phiếu: chỉ hỏi thêm khi còn người chưa có tên
    let more: Vec<Uuid> = x.last.iter().filter_map(|l| l.2).filter(|id| !who.contains(id)).collect();
    if !more.is_empty() {
        names.extend(lookup::user_names(main, &more).await?);
        who.extend(more);
    }
    x.names = who.iter().filter_map(|id| lookup::user_label(&names, Some(*id)).map(|n| (*id, n))).collect();
    Ok(x)
}

fn parts_line(parts: &[String], eta: Option<&str>) -> Option<String> {
    let mut v = Vec::new();
    if !parts.is_empty() {
        v.push(format!("Cần: {}", parts.join("; ")));
    }
    if let Some(e) = eta.filter(|e| !e.is_empty()) {
        v.push(format!("Dự kiến có: {e}"));
    }
    (!v.is_empty()).then(|| v.join(" · "))
}

/// Bản kết quả đang chờ duyệt (lưu ở `pending_result`, đã kiểm lúc ghi).
fn pending_input(v: Option<&Value>) -> Option<ResultInput> {
    v.and_then(|v| serde_json::from_value(v.clone()).ok())
}

fn dmy(iso: &str) -> String {
    NaiveDate::parse_from_str(iso.trim(), "%Y-%m-%d").map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default()
}

/// Nội dung một kết quả thành chữ (dòng thời gian, dòng phản hồi khi chờ duyệt).
fn result_text(i: &ResultInput) -> String {
    let mut lines = vec![match i.reason.trim() {
        "" => logic::outcome_label(&i.outcome).to_string(),
        r => format!("{}: {r}", logic::outcome_label(&i.outcome)),
    }];
    if i.outcome == "WAITING_PARTS" {
        let parts: Vec<String> = i.parts.iter().map(|p| format!("{} × {}", p.name, p.quantity)).collect();
        lines.extend(parts_line(&parts, Some(&dmy(&i.eta))));
    }
    if i.outcome == "MONITORING" {
        lines.push(format!("Theo dõi đến {}", dmy(&i.follow_until)));
    }
    lines.join("\n")
}

impl ItemRow {
    /// Dòng phản hồi trên thẻ (bảng nút chính ở sua-chua.md mục 2).
    fn reply(&self, x: &Extras, pending: Option<&ResultInput>) -> Option<Reply> {
        let last = x.last.iter().find(|l| l.0 == self.id)?;
        let who = last.2.and_then(|u| x.names.get(&u).cloned()).unwrap_or_else(|| "Hệ thống".to_string());
        let at = &last.4;
        let tech = format!("Kỹ thuật · {who} · {at}");
        let reason = self.reason.as_deref().map(str::trim).filter(|r| !r.is_empty());
        let with_reason = |head: &str| match reason {
            Some(r) => format!("{head}\n{r}"),
            None => head.to_string(),
        };
        let (head, text) = match self.status.as_str() {
            "OPEN" => (tech, format!("Cần bổ sung: {}", self.confirm_note.as_deref().unwrap_or(""))),
            "WAITING_PARTS" => {
                let mut t = with_reason("Thiếu vật tư, đề nghị bổ sung vật tư. Sau khi bổ sung vật tư đầy đủ, bộ phận sẽ tiến hành sửa chữa.");
                let parts: Vec<String> = x.parts.iter().filter(|p| p.0 == self.id).map(|p| format!("{} × {}", p.1, p.2)).collect();
                if let Some(l) = parts_line(&parts, self.eta.as_deref()) {
                    t = format!("{t}\n{l}");
                }
                (tech, t)
            }
            "WAITING_VENDOR" => (tech, with_reason("Chờ nhà thầu phản hồi. Sau khi nhà thầu phản hồi, bộ phận sẽ tiến hành sửa chữa.")),
            "MONITORING" => {
                let until = format!("Theo dõi đến {}, hết hạn tự chuyển Hoàn thành.", self.follow.as_deref().unwrap_or(""));
                (tech, match reason { Some(r) => format!("{r}\n{until}"), None => until })
            }
            "PROPOSE_SCRAP" => (tech, with_reason("Hư hỏng, không sửa được, đề xuất hủy. Chờ Admin duyệt.")),
            "PENDING_APPROVAL" => (format!("{who} (người theo dõi) ghi kết quả · {at}"), result_text(pending?)),
            // Đang sửa: chỉ khi việc mới nhất là cập nhật từ vật tư, nhà thầu, lỗi mới hoặc kết quả bị trả lại
            "IN_PROGRESS" => {
                let label = match last.1.as_str() {
                    "PARTS_OK" | "VENDOR_OK" => "",
                    "REOPEN" => "Phát sinh lỗi mới: ",
                    "RETURN" => "Trả lại kết quả: ",
                    _ => return None,
                };
                (format!("{who} · {at}"), format!("{label}{}", last.3.as_deref().unwrap_or("")))
            }
            _ => return None,
        };
        Some(Reply { head, text })
    }

    /// `a` = người đang xem: tính các nút được bấm (nút chính trên thẻ phiếu).
    fn into_item(mut self, a: &Actor, x: &Extras) -> RepairItem {
        if self.status == "MONITORING" && a.masked(self.claimed_by) {
            self.status = "IN_PROGRESS".into();
        }
        let pending = pending_input(self.pending_result.as_ref())
            // "Đang theo dõi" chỉ kỹ thuật thấy, kể cả khi còn chờ duyệt
            .filter(|p| p.outcome != "MONITORING" || a.is_tech || self.claimed_by == Some(a.id));
        let reply = self.reply(x, pending.as_ref());
        let name = |id: Option<Uuid>| id.and_then(|u| x.names.get(&u).cloned());
        let allowed = logic::allowed(&Ctx {
            status: &self.status,
            confirm: self.confirm_status.as_deref(),
            is_reporter: self.reported_by == Some(a.id),
            is_claimer: self.claimed_by == Some(a.id),
            is_done_by: self.done_by == Some(a.id),
            is_admin: a.is_admin,
            is_head: a.heads(self.department_id),
            can_handle: a.can_handle,
            any_result: !a.outcomes.is_empty(),
            can_monitor: a.can_monitor(self.claimed_by),
        });
        RepairItem {
            can_detail: a.can_detail,
            pending: pending.map(|p| p.outcome),
            assigner: name(self.assigned_by),
            reply,
            claimer: name(self.claimed_by),
            allowed,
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
            claimed_at: self.claimed_at,
            closed_at: self.closed_at,
            photos: self.photos,
        }
    }
}

/// `fmt` = định dạng ngày giờ (`SHORT` trên thẻ phiếu, `FULL` có năm trong file xuất).
fn select_item(fmt: &str) -> String {
    format!(
        "SELECT r.id, r.code, r.target_name, e.code AS equipment_code, COALESCE(c.name, '') AS category, r.area, r.location_detail, \
                r.description, r.quantity, r.unit, r.priority, r.status, r.confirm_status, r.department_name, r.requester_name, \
                to_char(r.reported_at AT TIME ZONE {TZ}, {fmt}) AS reported_at, r.claimed_by, \
                to_char(r.claimed_at AT TIME ZONE {TZ}, {fmt}) AS claimed_at, to_char(r.done_at AT TIME ZONE {TZ}, {fmt}) AS closed_at, \
                (extract(epoch FROM (now() - r.reported_at)) / 3600.0)::float8 AS age_hours, \
                (SELECT count(*) FROM facility_repair_photos p WHERE p.repair_id = r.id) AS photos, r.reported_by, r.done_by, \
                r.department_id, r.assigned_by, r.pending_result, r.pending_by, r.reason, r.confirm_note, to_char(r.parts_eta, 'DD/MM/YYYY') AS eta, \
                to_char(r.follow_until, 'DD/MM/YYYY') AS follow \
         FROM facility_repairs r LEFT JOIN equipment_lookup e ON e.id = r.equipment_id LEFT JOIN repair_categories c ON c.id = r.category_id"
    )
}

/// Status groups shared by the list tabs, the tab counts and the home card: one place to change when the flow changes (154-156).
/// Tab "Đang chờ" = cách đếm "Đang chờ duyệt" (C4): Thiếu vật tư, Chờ nhà thầu, Đang theo dõi, Đề xuất hủy, Chờ duyệt.
const WAITING_SQL: &str = "r.status IN ('WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'PENDING_APPROVAL')";
/// Phiếu đang xử lý của một thiết bị (cùng danh sách với chỉ mục `facility_repairs_one_active_key`).
const ACTIVE_SQL: &str = "status IN ('OPEN', 'IN_PROGRESS', 'WAITING_PARTS', 'WAITING_VENDOR', 'PROPOSE_SCRAP', 'MONITORING', 'PENDING_APPROVAL')";
const CLOSED_SQL: &str = "r.status IN ('DONE', 'NOT_DONE', 'REJECTED', 'SCRAPPED')";

/// Admin và bộ phận kỹ thuật thấy mọi yêu cầu; người khác chỉ thấy yêu cầu do mình báo hoặc của bộ phận mình
/// (phiếu Đang theo dõi hiện là "Đang sửa", xem `Actor::masked`). Người đang giữ phiếu luôn thấy phiếu đó.
fn visibility(qb: &mut QueryBuilder<Postgres>, a: &Actor) {
    if !a.is_tech {
        qb.push(" AND (r.claimed_by = ").push_bind(a.id).push(" OR r.reported_by = ").push_bind(a.id).push(" OR r.department_id = ").push_bind(a.department_id).push(")");
    }
}

/// Kỳ lọc (tháng/quý + năm) của phiếu Đã đóng (tab khác luôn hiện mọi phiếu đang mở, người dùng chốt 22/12/2026): ngày đầu và ngày sau ngày cuối (giờ Việt Nam). `None` khi xem lịch sử một thiết bị.
fn period_bounds(f: &RepairFilter) -> Option<(NaiveDate, NaiveDate)> {
    let (first, last) = period_of(f)?.range();
    Some((first.to_naive()?, last.to_naive()?.succ_opt()?))
}

/// Kỳ đang lọc ("Tháng 12/2026", "Quý 4/2026"); thiếu / sai = kỳ hiện tại. `None` khi xem lịch sử một thiết bị.
pub fn period_of(f: &RepairFilter) -> Option<crate::components::ui::period::Period> {
    use crate::components::ui::day::Day;
    use crate::components::ui::period::{Ky, PeriodQuery, YEAR_MAX, YEAR_MIN};
    if Uuid::parse_str(f.equipment_id.trim()).is_ok() {
        return None;
    }
    let q = PeriodQuery { ky: f.ky.as_deref().and_then(Ky::parse), nam: f.nam.filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y)) };
    Some(q.resolve(Day::from(crate::server::auto_plan::today_vn())))
}

/// Lọc theo ngày báo sửa trong kỳ (so trên `reported_at` để dùng được chỉ mục).
fn period_where(qb: &mut QueryBuilder<Postgres>, bounds: Option<(NaiveDate, NaiveDate)>) {
    if let Some((from, to)) = bounds {
        qb.push(" AND r.reported_at >= (").push_bind(from).push(format!("::timestamp AT TIME ZONE {TZ}) AND r.reported_at < (")).push_bind(to).push(format!("::timestamp AT TIME ZONE {TZ})"));
    }
}

/// Điều kiện của danh sách: quyền xem, tab, kỳ (tab Đã đóng), hạng mục, thiết bị, ô tìm. Dùng chung cho trang và file xuất.
fn list_where(qb: &mut QueryBuilder<Postgres>, a: &Actor, f: &RepairFilter) {
    qb.push(" WHERE true");
    visibility(qb, a);
    let (in_progress_sql, waiting_sql) = a.tab_sql();
    match f.tab.as_str() {
        "ALL" => {}
        TAB_IN_PROGRESS => {
            qb.push(" AND ").push(&in_progress_sql);
        }
        TAB_WAITING => {
            qb.push(" AND ").push(&waiting_sql);
        }
        TAB_CLOSED => {
            qb.push(format!(" AND {CLOSED_SQL}"));
            period_where(qb, period_bounds(f));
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
}

/// Đọc các phiếu theo bộ lọc, đúng thứ tự của trang.
async fn read_items(main: &PgPool, a: &Actor, f: &RepairFilter, fmt: &str, limit: i64, offset: i64) -> Result<Vec<RepairItem>, sqlx::Error> {
    let mut qb = QueryBuilder::<Postgres>::new(select_item(fmt));
    list_where(&mut qb, a, f);
    if matches!(f.tab.as_str(), TAB_CLOSED | "ALL") {
        qb.push(" ORDER BY COALESCE(r.done_at, r.reported_at) DESC, r.id");
    } else {
        // Cấp thiết lên trước, rồi yêu cầu cũ nhất trước (không để yêu cầu chờ lâu bị bỏ quên)
        qb.push(" ORDER BY CASE r.priority WHEN 'URGENT' THEN 0 WHEN 'WEEKLY' THEN 1 ELSE 2 END, r.reported_at ASC, r.id");
    }
    qb.push(" LIMIT ").push_bind(limit).push(" OFFSET ").push_bind(offset);
    let rows: Vec<ItemRow> = qb.build_query_as().fetch_all(&data(main)).await?;
    let extra = extras(main, &rows).await?;
    Ok(rows.into_iter().map(|r| r.into_item(a, &extra)).collect())
}

/// Phiếu báo trong kỳ, mới nhất trước (Tổng quan › Mới báo): (tổng số, tối đa `limit` phiếu); ngày giờ có năm.
pub async fn reported_items(main: &PgPool, a: &Actor, f: &RepairFilter, limit: i64) -> Result<(i64, Vec<RepairItem>), sqlx::Error> {
    let pool = &data(main);
    let mut count = QueryBuilder::<Postgres>::new("SELECT count(*) FROM facility_repairs r WHERE true");
    visibility(&mut count, a);
    period_where(&mut count, period_bounds(f));
    let mut qb = QueryBuilder::<Postgres>::new(select_item(FULL));
    qb.push(" WHERE true");
    visibility(&mut qb, a);
    period_where(&mut qb, period_bounds(f));
    qb.push(" ORDER BY r.reported_at DESC, r.id LIMIT ").push_bind(limit);
    let (total, rows): (i64, Vec<ItemRow>) = tokio::try_join!(count.build_query_scalar().fetch_one(pool), qb.build_query_as().fetch_all(pool))?;
    let extra = extras(main, &rows).await?;
    Ok((total, rows.into_iter().map(|r| r.into_item(a, &extra)).collect()))
}

/// Số phiếu đóng trong kỳ (theo ngày đóng, như dòng "Đã đóng trong tháng" ở Trang chủ).
pub async fn closed_count(main: &PgPool, a: &Actor, f: &RepairFilter) -> Result<i64, sqlx::Error> {
    let mut qb = QueryBuilder::<Postgres>::new(format!("SELECT count(*) FROM facility_repairs r WHERE {CLOSED_SQL}"));
    visibility(&mut qb, a);
    if let Some((from, to)) = period_bounds(f) {
        qb.push(" AND r.done_at >= (").push_bind(from).push(format!("::timestamp AT TIME ZONE {TZ}) AND r.done_at < (")).push_bind(to).push(format!("::timestamp AT TIME ZONE {TZ})"));
    }
    qb.build_query_scalar().fetch_one(&data(main)).await
}

/// Phiếu cho file Excel / CSV: cùng quyền xem và bộ lọc với trang, ngày giờ có năm, tối đa `limit` phiếu.
pub async fn export_items(main: &PgPool, a: &Actor, f: &RepairFilter, limit: i64) -> Result<Vec<RepairItem>, sqlx::Error> {
    read_items(main, a, f, FULL, limit, 0).await
}

/// Tên hạng mục đang lọc (ghi vào nhật ký xuất file).
pub async fn category_name(main: &PgPool, id: &str) -> Result<Option<String>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id.trim()) else { return Ok(None) };
    sqlx::query_scalar("SELECT name FROM repair_categories WHERE id = $1").bind(id).fetch_optional(&data(main)).await
}

pub async fn list(main: &PgPool, a: &Actor, f: &RepairFilter) -> Result<RepairRows, sqlx::Error> {
    let pool = &data(main);
    let page_size = f.page_size.clamp(10, 100);
    let (in_progress_sql, waiting_sql) = a.tab_sql();

    let mut count_qb = QueryBuilder::<Postgres>::new(
        "SELECT count(*) FROM facility_repairs r LEFT JOIN equipment_lookup e ON e.id = r.equipment_id LEFT JOIN repair_categories c ON c.id = r.category_id",
    );
    list_where(&mut count_qb, a, f);
    let mut cq = QueryBuilder::<Postgres>::new(format!(
        "SELECT count(*) FILTER (WHERE r.status = 'OPEN'), count(*) FILTER (WHERE {in_progress_sql}), \
                count(*) FILTER (WHERE {waiting_sql}), count(*) FILTER (WHERE {CLOSED_SQL}"
    ));
    period_where(&mut cq, period_bounds(f));
    cq.push(") FROM facility_repairs r WHERE true");
    visibility(&mut cq, a);

    // Đếm và đọc trang đang xem cùng lúc; chỉ đọc lại khi trang xin vượt trang cuối (vừa lọc bớt dòng)
    let asked = f.page.max(1);
    let (total, c, mut items): (i64, (i64, i64, i64, i64), Vec<RepairItem>) = tokio::try_join!(
        count_qb.build_query_scalar().fetch_one(pool),
        cq.build_query_as().fetch_one(pool),
        read_items(main, a, f, SHORT, page_size, asked.saturating_sub(1).saturating_mul(page_size)),
    )?;
    let page = asked.min(((total + page_size - 1) / page_size).max(1));
    if page != asked {
        items = read_items(main, a, f, SHORT, page_size, (page - 1) * page_size).await?;
    }

    Ok(RepairRows {
        items,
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
    let (in_progress_sql, waiting_sql) = a.tab_sql();
    let mut qb = QueryBuilder::<Postgres>::new(format!(
        "SELECT count(*) FILTER (WHERE r.status = 'OPEN'), count(*) FILTER (WHERE {in_progress_sql}), \
                count(*) FILTER (WHERE {waiting_sql}), \
                count(*) FILTER (WHERE {CLOSED_SQL} AND r.done_at >= (date_trunc('month', now() AT TIME ZONE {TZ}) AT TIME ZONE {TZ})), \
                EXTRACT(MONTH FROM now() AT TIME ZONE {TZ})::int \
         FROM facility_repairs r WHERE true"
    ));
    visibility(&mut qb, a);
    let (waiting, in_progress, pending_approval, closed_this_month, month): (i64, i64, i64, i64, i32) =
        qb.build_query_as().fetch_one(pool).await?;
    Ok(RepairSummary { waiting, in_progress, pending_approval, closed_this_month, month: month as u32 })
}

/// Số phiếu có thay đổi sau `tu` do người khác làm: báo mới, đổi trạng thái (không đếm ảnh, ghi chú). Người ngoài kỹ thuật
/// không được báo khi phiếu chuyển sang Đang theo dõi (họ vẫn thấy "Đang sửa", xem `Actor::masked`).
pub async fn dem_moi(main: &PgPool, a: &Actor, tu: chrono::DateTime<chrono::Utc>) -> Result<i64, sqlx::Error> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT count(DISTINCT r.id) FROM facility_repair_events ev JOIN facility_repairs r ON r.id = ev.repair_id \
         WHERE ev.kind NOT IN ('PHOTO', 'NOTE') AND ev.created_at > ",
    );
    qb.push_bind(tu).push(" AND ev.user_id IS DISTINCT FROM ").push_bind(a.id);
    if !a.is_tech {
        qb.push(" AND (ev.kind <> 'MONITOR' OR r.claimed_by = ").push_bind(a.id).push(")");
    }
    visibility(&mut qb, a);
    qb.build_query_scalar().fetch_one(&data(main)).await
}

pub async fn detail(main: &PgPool, a: &Actor, id: &str) -> Result<Option<RepairDetail>, sqlx::Error> {
    let pool = &data(main);
    let Ok(rid) = Uuid::parse_str(id.trim()) else { return Ok(None) };
    let mut qb = QueryBuilder::<Postgres>::new(select_item(SHORT));
    qb.push(" WHERE r.id = ").push_bind(rid);
    visibility(&mut qb, a);
    let Some(row): Option<ItemRow> = qb.build_query_as().fetch_optional(pool).await? else { return Ok(None) };
    let one = [row];
    let extra = extras(main, &one).await?;
    let [row] = one;
    let masked = a.masked(row.claimed_by);
    let monitoring = row.status == "MONITORING";
    let item = row.into_item(a, &extra);

    type Extra = (Option<Uuid>, Option<String>, Option<String>, Option<String>, Option<String>, String, String, Option<Uuid>, Option<String>, Option<String>, Option<String>);
    let x: Extra = sqlx::query_as(
        "SELECT r.equipment_id, r.confirm_note, r.reason, to_char(r.parts_eta, 'DD/MM/YYYY'), r.legacy_links, r.area, r.location_detail, \
                r.category_id, CASE WHEN r.status = 'MONITORING' THEN to_char(r.follow_until, 'DD/MM/YYYY') END, \
                r.vendor_reply, to_char(r.vendor_date, 'DD/MM/YYYY') \
         FROM facility_repairs r WHERE r.id = $1",
    )
    .bind(rid)
    .fetch_one(pool)
    .await?;
    let (equipment_id, confirm_note, reason, parts_eta, legacy_links, area, location_detail, category_id, follow_until, vendor_reply, vendor_date) = x;

    let raw_events: Vec<(Uuid, String, Option<Uuid>, Option<String>, String)> = sqlx::query_as(&format!(
        "SELECT ev.id, ev.kind, ev.user_id, ev.note, to_char(ev.created_at AT TIME ZONE {TZ}, {LONG}) \
         FROM facility_repair_events ev WHERE ev.repair_id = $1 ORDER BY ev.created_at, ev.id"
    ))
    .bind(rid)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = raw_events.iter().filter_map(|e| e.2).collect();
    let names = lookup::user_names(main, &ids).await?;
    let parts: Vec<(String, String, i32, bool)> =
        sqlx::query_as("SELECT kind, name, quantity, have FROM facility_repair_parts WHERE repair_id = $1 ORDER BY created_at, id").bind(rid).fetch_all(pool).await?;
    let all_photos: Vec<(Uuid, String, String, bool, Option<Uuid>)> =
        sqlx::query_as("SELECT id, stage, file_name, drive_file_id IS NULL, event_id FROM facility_repair_photos WHERE repair_id = $1 ORDER BY created_at, id").bind(rid).fetch_all(pool).await?;
    let (mut photos, mut with_event) = (Vec::new(), Vec::new());
    for (id, stage, name, pending, event) in all_photos {
        let item = PhotoItem { id: id.to_string(), stage, name, pending };
        match event {
            Some(e) => with_event.push((e, item)),
            None => photos.push(item),
        }
    }
    // Người ngoài kỹ thuật không thấy ghi chú, thời hạn theo dõi
    let (reason, follow_until) = if masked && monitoring { (None, None) } else { (reason, follow_until) };
    let follow_label = logic::outcome_label("MONITORING");
    let events: Vec<EventItem> = raw_events
        .into_iter()
        .map(|(eid, kind, user, note, at)| {
            // Người ngoài kỹ thuật không thấy kết quả "Đang theo dõi" còn chờ duyệt
            let hidden = masked
                && (matches!(kind.as_str(), "MONITOR" | "AUTO_DONE") || (matches!(kind.as_str(), "PENDING" | "APPROVE") && user != Some(a.id) && note.as_deref().is_some_and(|n| n.starts_with(follow_label))));
            EventItem {
                kind: match kind.as_str() {
                    "MONITOR" if masked => "REPAIRING".into(),
                    "AUTO_DONE" if masked => "FINISHED".into(),
                    _ => kind,
                },
                user: lookup::user_label(&names, user).unwrap_or_else(|| "Hệ thống".to_string()),
                note: note.filter(|_| !hidden),
                at,
                photos: with_event.iter().filter(|(e, _)| *e == eid).map(|(_, p)| p.clone()).collect(),
            }
        })
        .collect();

    let device = match equipment_id {
        Some(eid) => device_info(main, eid).await?,
        None => None,
    };

    let allowed = item.allowed;

    Ok(Some(RepairDetail {
        item,
        category_id: category_id.map(|c| c.to_string()).unwrap_or_default(),
        area,
        location_detail,
        confirm_note,
        reason,
        parts_eta,
        vendor_reply,
        vendor_date,
        follow_until,
        today: crate::server::auto_plan::today_vn().format("%Y-%m-%d").to_string(),
        legacy_links,
        events,
        parts: parts.into_iter().map(|(kind, name, quantity, have)| PartItem { kind, name, quantity, have }).collect(),
        photos,
        device,
        allowed,
        // Chỉ gửi cho người ghi được kết quả: người ngoài kỹ thuật không được biết có "Đang theo dõi"
        outcomes: if allowed.result { a.outcomes.iter().map(|o| o.to_string()).collect() } else { Vec::new() },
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
    let my_department: String = match a.department_id {
        Some(d) => sqlx::query_scalar("SELECT name FROM departments WHERE id = $1").bind(d).fetch_optional(main).await?.unwrap_or_default(),
        None => String::new(),
    };
    Ok(Options {
        categories,
        units: ["cái", "chiếc", "bộ", "m", "m²", "cuộn", "lần"].iter().map(|s| s.to_string()).collect(),
        my_department,
        my_name: a.full_name.clone(),
        no_report: !a.can_report,
    })
}

pub async fn categories(main: &PgPool, include_inactive: bool) -> Result<Vec<Category>, sqlx::Error> {
    let pool = &data(main);
    let rows: Vec<(Uuid, String, bool, bool, String, bool)> = sqlx::query_as(&format!(
        "SELECT id, name, requires_location, is_active, source, exact_name FROM repair_categories {} ORDER BY sort_order, lower(name)",
        if include_inactive { "" } else { "WHERE is_active" }
    ))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id, name, requires_location, is_active, source, exact_name)| Category { id: id.to_string(), name, requires_location, is_active, source, exact_name }).collect())
}

pub async fn search_devices(main: &PgPool, a: &Actor, query: &str) -> Result<Vec<DeviceHit>, sqlx::Error> {
    // Phần 2 (B3 b): tìm thiết bị trong bản sao tra cứu ở database của Phiếu yêu cầu
    let pool = &data(main);
    let q = query.trim();
    // Mở từ danh sách thiết bị: truyền thẳng ID thiết bị
    if let Ok(id) = Uuid::parse_str(q) {
        return by_ids(pool, a, &[id]).await;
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
    attach_active(pool, a, rows).await
}

async fn by_ids(pool: &PgPool, a: &Actor, ids: &[Uuid]) -> Result<Vec<DeviceHit>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, COALESCE(e.group_name, ''), e.location, e.out_of_service_at IS NOT NULL FROM equipment_lookup e \
         WHERE e.deleted_at IS NULL AND e.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    attach_active(pool, a, rows).await
}

/// Yêu cầu đang xử lý của các thiết bị, kèm người xem có được xem yêu cầu đó không.
struct ActiveRepair {
    equipment_id: Uuid,
    id: Uuid,
    code: String,
    status: String,
    label: &'static str,
    visible: bool,
}

async fn active_repairs(pool: &PgPool, a: &Actor, ids: &[Uuid]) -> Result<Vec<ActiveRepair>, sqlx::Error> {
    type Row = (Uuid, Uuid, String, String, Option<String>, Option<Uuid>, Option<Uuid>, Option<Uuid>);
    let rows: Vec<Row> = sqlx::query_as(&format!(
        "SELECT equipment_id, id, code, status, confirm_status, reported_by, claimed_by, department_id FROM facility_repairs WHERE equipment_id = ANY($1) AND {ACTIVE_SQL}"
    ))
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(equipment_id, id, code, status, confirm, reported_by, claimed_by, dept)| ActiveRepair {
            equipment_id,
            id,
            code,
            // Người ngoài kỹ thuật thấy "Đang sửa" thay cho "Đang theo dõi" (người dùng chốt 22/12/2026)
            label: if a.is_tech { logic::status_label(&status, confirm.as_deref()) } else { logic::outsider_label(&status, confirm.as_deref()) },
            visible: a.sees(reported_by, claimed_by, dept),
            status,
        })
        .collect())
}

async fn attach_active(pool: &PgPool, a: &Actor, rows: Vec<(Uuid, String, String, String, Option<String>, bool)>) -> Result<Vec<DeviceHit>, sqlx::Error> {
    let ids: Vec<Uuid> = rows.iter().map(|r| r.0).collect();
    let active = active_repairs(pool, a, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|(id, code, name, group_name, location, out_of_service)| {
            let act = active.iter().find(|r| r.equipment_id == id);
            let active_code = act.filter(|r| r.visible).map(|r| r.code.clone());
            let blocked = if out_of_service {
                Some("Ngưng sử dụng".to_string())
            } else {
                // Đang theo dõi: vẫn báo được (lỗi mới, phiếu cũ quay về Đang sửa)
                act.filter(|r| r.status != "MONITORING").map(|_| match &active_code {
                    Some(c) => format!("Đang có yêu cầu {c}"),
                    None => "Đang có yêu cầu đang xử lý".to_string(),
                })
            };
            DeviceHit {
                id: id.to_string(),
                code,
                name,
                group_name,
                location,
                out_of_service,
                active_code,
                active_label: act.map(|r| r.label.to_string()),
                blocked,
            }
        })
        .collect())
}

pub async fn badges(main: &PgPool, a: &Actor, ids: &[String]) -> Result<Vec<Badge>, sqlx::Error> {
    let pool = &data(main);
    let ids: Vec<Uuid> = ids.iter().take(500).filter_map(|s| Uuid::parse_str(s.trim()).ok()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let active = active_repairs(pool, a, &ids).await?;
    let off: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM equipment_lookup WHERE id = ANY($1) AND out_of_service_at IS NOT NULL").bind(&ids).fetch_all(pool).await?;
    let mut out: Vec<Badge> = active
        .into_iter()
        .map(|r| Badge {
            equipment_id: r.equipment_id.to_string(),
            repair_id: if r.visible { r.id.to_string() } else { String::new() },
            label: r.label.to_string(),
            out_of_service: false,
        })
        .collect();
    for e in off {
        out.push(Badge { equipment_id: e.to_string(), repair_id: String::new(), label: "Ngưng sử dụng".to_string(), out_of_service: true });
    }
    Ok(out)
}

// ------------------------------------------------------------------ ghi

/// Nội dung form Báo sửa đã kiểm (dùng cho Báo sửa và Bổ sung thông tin).
struct Prepared {
    cat_id: Uuid,
    cat_name: String,
    equipment_id: Option<Uuid>,
    eq_code: Option<String>,
    target: String,
    detail: String,
    description: String,
    unit: String,
}

async fn prepare(pool: &PgPool, i: &ReportInput) -> Result<Prepared, RepairError> {
    let cat_id = parse_id(&i.category_id).or_else(|_| invalid("Chọn hạng mục sửa chữa."))?;
    let cat: Option<(String, bool, bool)> = sqlx::query_as("SELECT name, requires_location, exact_name FROM repair_categories WHERE id = $1 AND is_active").bind(cat_id).fetch_optional(pool).await?;
    let Some((cat_name, cat_requires, cat_exact)) = cat else { return invalid("Hạng mục không còn dùng. Chọn hạng mục khác.") };

    let equipment_id = if i.equipment_id.trim().is_empty() { None } else { Some(parse_id(&i.equipment_id)?) };
    let mut target = i.target.trim().to_string();
    let mut detail = i.detail.trim().to_string();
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
        // Thiết bị đã có vị trí trong danh sách thì dùng làm vị trí nếu người báo không nhập
        if detail.is_empty() && !cat_requires {
            detail = location.unwrap_or_default().trim().chars().take(200).collect();
        }
        eq_code = Some(code);
    }
    let unit = if i.unit.trim().is_empty() { "cái".to_string() } else { i.unit.trim().to_string() };
    if unit.chars().count() > 20 {
        return invalid("Đơn vị dài quá 20 ký tự.");
    }
    logic::validate_report(&logic::ReportInput {
        category_requires_location: cat_requires,
        category_exact_name: cat_exact,
        has_equipment: equipment_id.is_some(),
        target: &target,
        detail: &detail,
        description: &i.description,
        quantity: i.quantity,
        priority: &i.priority,
    })
    .map_err(RepairError::Invalid)?;
    Ok(Prepared { cat_id, cat_name, equipment_id, eq_code, target, detail, description: i.description.trim().to_string(), unit })
}

fn duplicate_active(eq_code: Option<String>) -> RepairError {
    RepairError::Invalid(format!("{} đã có yêu cầu sửa đang xử lý. Mở yêu cầu đó để ghi chú thêm.", eq_code.unwrap_or_else(|| "Thiết bị này".to_string())))
}

/// Lỗi mới trong lúc phiếu của thiết bị Đang theo dõi (người dùng chốt 22/12/2026, câu 7): phiếu cũ quay về Đang sửa, giữ
/// người nhận, xóa hạn theo dõi, nội dung lỗi mới vào dòng thời gian; không tạo phiếu thứ hai. `None` = thiết bị không có
/// phiếu đang theo dõi. Người báo không được xem phiếu cũ (bộ phận khác) thì lời nhắn không nêu mã phiếu và id trả về rỗng
/// (không mở, không gửi ảnh vào phiếu đó được).
async fn reopen_monitoring(main: &PgPool, w: &routing::Writer, a: &Actor, p: &Prepared, i: &ReportInput, dept_name: &str) -> Result<Option<(String, String)>, RepairError> {
    let Some(eid) = p.equipment_id else { return Ok(None) };
    let mut tx = w.pool.begin().await?;
    type Row = (Uuid, String, Option<Uuid>, Option<Uuid>, Option<Uuid>);
    let row: Option<Row> = sqlx::query_as("SELECT id, code, reported_by, claimed_by, department_id FROM facility_repairs WHERE equipment_id = $1 AND status = 'MONITORING' FOR UPDATE")
        .bind(eid)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((rid, code, reported_by, claimed_by, dept)) = row else { return Ok(None) };
    sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', follow_until = NULL, sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    let from = if dept_name.is_empty() { String::new() } else { format!("{dept_name} · ") };
    let note = format!("{}\n({from}{} · {})", p.description, logic::priority_label(&i.priority), p.detail);
    event(&mut tx, rid, a.id, "REOPEN", Some(note.trim())).await?;
    let mut audits = Vec::new();
    log(&mut audits, a.id, rid, "UPDATE", format!("Lỗi mới khi đang theo dõi {code}"), json!({ "status": "MONITORING" }), json!({ "status": "IN_PROGRESS" }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    let eq = p.eq_code.clone().unwrap_or_default();
    Ok(Some(if a.sees(reported_by, claimed_by, dept) {
        (format!("Đã ghi lỗi mới của {eq} vào {code}; yêu cầu quay về Đang sửa"), rid.to_string())
    } else {
        (format!("Đã ghi nhận lỗi mới của {eq}"), String::new())
    }))
}

/// Báo sửa. Trả về (thông báo, id yêu cầu). S3: form đã bỏ ô Khu vực, phiếu mới để trống cột KHU VỰC.
/// Thiết bị có phiếu Đang theo dõi: xem `reopen_monitoring`.
/// `true` ở vị trí thứ hai = lỗi mới ghi vào phiếu cũ, không tạo phiếu.
pub async fn report_or_reopen(main: &PgPool, a: &Actor, i: &ReportInput) -> Result<((String, String), bool), RepairError> {
    if !a.can_report {
        return invalid("Người theo dõi thuộc bộ phận kỹ thuật không tạo yêu cầu sửa chữa.");
    }
    if !i.equipment_id.trim().is_empty() {
        // Phiếu theo dõi đã qua hạn mà việc nền chưa kịp chạy: hoàn thành trước, lỗi này là yêu cầu mới
        expire_monitoring(main).await?;
    }
    let w = writer(main)?;
    let pool = &w.pool;
    let mut audits = Vec::new();
    let p = prepare(pool, i).await?;

    let dept_name: String = match a.department_id {
        Some(d) => sqlx::query_scalar("SELECT name FROM departments WHERE id = $1").bind(d).fetch_optional(main).await?.unwrap_or_default(),
        None => String::new(),
    };

    if let Some(done) = reopen_monitoring(main, &w, a, &p, i, &dept_name).await? {
        return Ok((done, true));
    }

    let mut tx = pool.begin().await?;
    let inserted: Result<(Uuid, String), sqlx::Error> = sqlx::query_as(
        "INSERT INTO facility_repairs (equipment_id, description, severity, reported_by, category_id, department_id, department_name, requester_name, \
                                       target_name, area, location_detail, quantity, unit, priority) \
         VALUES ($1, $2, 'USABLE', $3, $4, $5, $6, $7, $8, '', $9, $10, $11, $12) RETURNING id, code",
    )
    .bind(p.equipment_id)
    .bind(&p.description)
    .bind(a.id)
    .bind(p.cat_id)
    .bind(a.department_id)
    .bind(&dept_name)
    .bind(&a.full_name)
    .bind(&p.target)
    .bind(&p.detail)
    .bind(i.quantity as i32)
    .bind(&p.unit)
    .bind(&i.priority)
    .fetch_one(&mut *tx)
    .await;
    let (rid, code) = match inserted {
        Ok(v) => v,
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("facility_repairs_one_active_key") => return Err(duplicate_active(p.eq_code)),
        Err(e) => return Err(e.into()),
    };
    event(&mut tx, rid, a.id, "REPORT", Some(&p.description)).await?;
    log(&mut audits, a.id, rid, "CREATE", format!("Báo sửa {code} ({}): {}", p.cat_name, p.target), json!({}), json!({ "code": code, "priority": i.priority, "category": p.cat_name }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok(((format!("Đã gửi yêu cầu {code}"), rid.to_string()), false))
}

#[cfg(test)]
pub async fn report(main: &PgPool, a: &Actor, i: &ReportInput) -> Result<(String, String), RepairError> {
    report_or_reopen(main, a, i).await.map(|(o, _)| o)
}

/// Người báo gửi "Bổ sung thông tin" sau khi kỹ thuật ghi "Cần bổ sung thông tin": sửa nội dung phiếu (cùng quy tắc Báo
/// sửa), phiếu thành Mới ở Chờ xử lý. Cột KHU VỰC của phiếu cũ giữ nguyên.
pub async fn supplement(main: &PgPool, a: &Actor, id: &str, i: &ReportInput) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let w = writer(main)?;
    let p = prepare(&w.pool, i).await?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).supplement {
        return invalid(if l.reported_by == Some(a.id) { "Yêu cầu này không còn chờ bổ sung thông tin." } else { "Chỉ người báo mới bổ sung thông tin được." });
    }
    let updated = sqlx::query(
        "UPDATE facility_repairs SET category_id = $2, equipment_id = $3, target_name = $4, location_detail = $5, description = $6, quantity = $7, \
                unit = $8, priority = $9, confirm_status = NULL, sheet_dirty = true WHERE id = $1",
    )
    .bind(rid)
    .bind(p.cat_id)
    .bind(p.equipment_id)
    .bind(&p.target)
    .bind(&p.detail)
    .bind(&p.description)
    .bind(i.quantity as i32)
    .bind(&p.unit)
    .bind(&i.priority)
    .execute(&mut *tx)
    .await;
    match updated {
        Ok(_) => {}
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("facility_repairs_one_active_key") => return Err(duplicate_active(p.eq_code)),
        Err(e) => return Err(e.into()),
    }
    event(&mut tx, rid, a.id, "SUPPLEMENT", Some(&p.description)).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("Bổ sung thông tin {}", l.code), json!({ "confirm": "NEED_INFO" }), json!({ "confirm": null }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok((format!("Đã gửi bổ sung cho {}", l.code), rid.to_string()))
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
    department_id: Option<Uuid>,
    assigned_by: Option<Uuid>,
    pending_result: Option<Value>,
    pending_by: Option<Uuid>,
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
            is_head: a.heads(self.department_id),
            can_handle: a.can_handle,
            any_result: !a.outcomes.is_empty(),
            can_monitor: a.can_monitor(self.claimed_by),
        })
    }
}

async fn lock(main: &PgPool, conn: &mut PgConnection, a: &Actor, rid: Uuid) -> Result<Locked, RepairError> {
    #[derive(FromRow)]
    struct Row {
        status: String,
        confirm_status: Option<String>,
        reported_by: Option<Uuid>,
        claimed_by: Option<Uuid>,
        done_by: Option<Uuid>,
        code: String,
        equipment_id: Option<Uuid>,
        department_id: Option<Uuid>,
        assigned_by: Option<Uuid>,
        pending_result: Option<Value>,
        pending_by: Option<Uuid>,
    }
    let row: Option<Row> = sqlx::query_as(
        "SELECT status, confirm_status, reported_by, claimed_by, done_by, code, equipment_id, department_id, assigned_by, pending_result, pending_by \
         FROM facility_repairs WHERE id = $1 FOR UPDATE",
    )
    .bind(rid)
    .fetch_optional(conn)
    .await?;
    // Không được xem thì trả lời như không có phiếu
    let Some(r) = row.filter(|r| a.sees(r.reported_by, r.claimed_by, r.department_id)) else { return invalid("Không tìm thấy yêu cầu sửa.") };
    // Phần 2 (C6 a): tên người nhận đọc ở database chính
    let names = lookup::user_names(main, &r.claimed_by.into_iter().collect::<Vec<_>>()).await?;
    Ok(Locked {
        claimer_name: lookup::user_label(&names, r.claimed_by),
        status: r.status,
        confirm: r.confirm_status,
        reported_by: r.reported_by,
        claimed_by: r.claimed_by,
        done_by: r.done_by,
        code: r.code,
        equipment_id: r.equipment_id,
        department_id: r.department_id,
        assigned_by: r.assigned_by,
        pending_result: r.pending_result,
        pending_by: r.pending_by,
    })
}

/// Người theo dõi thuộc bộ phận kỹ thuật (giao phiếu được). Chưa chọn bộ phận kỹ thuật thì không có ai.
pub async fn assignees(main: &PgPool, a: &Actor) -> Result<Assignees, RepairError> {
    if !a.can_handle {
        return invalid("Bạn không có quyền giao phiếu.");
    }
    let Some(dept) = super::store::tech_department(main).await? else { return Ok(Assignees::default()) };
    let rows: Vec<(Uuid, String)> =
        sqlx::query_as("SELECT id, full_name FROM users WHERE department_id = $1 AND role = 'VIEWER' AND is_active AND deleted_at IS NULL ORDER BY full_name, id").bind(dept).fetch_all(main).await?;
    Ok(Assignees { configured: true, people: rows.into_iter().map(|(id, name)| Assignee { id: id.to_string(), name }).collect() })
}

/// Nhận sửa rồi giao cho một Người theo dõi thuộc bộ phận kỹ thuật: người đó là người nhận, kết quả phải được duyệt.
pub async fn assign(main: &PgPool, a: &Actor, id: &str, user_id: &str) -> Result<(String, String), RepairError> {
    let list = assignees(main, a).await?;
    if !list.configured {
        return invalid("Chưa chọn bộ phận kỹ thuật ở Cài đặt ứng dụng.");
    }
    let Some(who) = list.people.into_iter().find(|p| p.id == user_id.trim()) else { return invalid("Chọn người theo dõi thuộc bộ phận kỹ thuật.") };
    take(main, a, id, Some((parse_id(&who.id)?, who.name))).await
}

/// Nhận sửa: lưu người nhận và giờ nhận. Đã có người nhận thì báo rõ ai nhận.
pub async fn claim(main: &PgPool, a: &Actor, id: &str) -> Result<(String, String), RepairError> {
    take(main, a, id, None).await
}

async fn take(main: &PgPool, a: &Actor, id: &str, to: Option<(Uuid, String)>) -> Result<(String, String), RepairError> {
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
        "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP" | "MONITORING" | "PENDING_APPROVAL" => {
            let who = l.claimer_name.clone().unwrap_or_else(|| "người khác".to_string());
            return invalid(if l.claimed_by == Some(a.id) { format!("Bạn đã nhận sửa {} rồi.", l.code) } else { format!("{who} đã nhận sửa {} trước bạn.", l.code) });
        }
        _ => return invalid(format!("Yêu cầu {} đã đóng.", l.code)),
    }
    if l.confirm.as_deref() == Some("NEED_INFO") {
        return invalid(format!("{} đang chờ người báo bổ sung thông tin.", l.code));
    }
    sqlx::query(
        "UPDATE facility_repairs SET status = 'IN_PROGRESS', claimed_by = $2, claimed_at = now(), assigned_by = $3, sheet_dirty = true WHERE id = $1 AND status = 'OPEN'",
    )
    .bind(rid)
    .bind(to.as_ref().map_or(a.id, |t| t.0))
    .bind(to.as_ref().map(|_| a.id))
    .execute(&mut *tx)
    .await?;
    let (what, done) = match &to {
        None => (format!("Nhận sửa {}", l.code), format!("Đã nhận sửa {}", l.code)),
        Some((_, name)) => (format!("Giao {} cho {name}", l.code), format!("Đã giao {} cho {name}", l.code)),
    };
    match &to {
        None => event(&mut tx, rid, a.id, "CLAIM", None).await?,
        Some((_, name)) => event(&mut tx, rid, a.id, "ASSIGN", Some(&format!("Giao cho {name}"))).await?,
    }
    let owner = to.as_ref().map_or(a.id, |t| t.0);
    log(&mut audits, a.id, rid, "UPDATE", what, json!({ "status": "OPEN" }), json!({ "status": "IN_PROGRESS", "claimed_by": owner.to_string() }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok((done, rid.to_string()))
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
    sqlx::query("UPDATE facility_repairs SET status = 'OPEN', claimed_by = NULL, claimed_at = NULL, assigned_by = NULL, sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    event(&mut tx, rid, a.id, "RELEASE", note.as_deref()).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("Trả lại hàng đợi {}", l.code), json!({ "status": l.status }), json!({ "status": "OPEN" }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok((format!("Đã trả {} về hàng đợi", l.code), rid.to_string()))
}

fn parse_date(raw: &str, what: &str) -> Result<Option<NaiveDate>, RepairError> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(t, "%Y-%m-%d").map(Some).or_else(|_| invalid(format!("{what} không đúng.")))
}

/// Bỏ dòng trống, kiểm tên và số lượng của danh sách vật tư.
fn clean_parts(raw: &[PartInput]) -> Result<Vec<PartInput>, RepairError> {
    let mut parts: Vec<PartInput> = Vec::new();
    for p in raw {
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
        parts.push(PartInput { kind: if p.kind == "THIET_BI" { "THIET_BI".into() } else { "VAT_TU".into() }, name: name.to_string(), quantity: p.quantity, have: p.have });
    }
    if parts.len() > 30 {
        return invalid("Tối đa 30 dòng vật tư.");
    }
    Ok(parts)
}

async fn save_parts(conn: &mut PgConnection, rid: Uuid, parts: &[PartInput]) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM facility_repair_parts WHERE repair_id = $1").bind(rid).execute(&mut *conn).await?;
    if parts.is_empty() {
        return Ok(());
    }
    let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO facility_repair_parts (repair_id, kind, name, quantity, have, created_at) ");
    // Giữ thứ tự dòng: danh sách đọc theo created_at
    qb.push_values(parts.iter().enumerate(), |mut b, (n, p)| {
        b.push_bind(rid).push_bind(&p.kind).push_bind(&p.name).push_bind(p.quantity as i32).push_bind(p.have).push(format!("now() + interval '{n} microseconds'"));
    });
    qb.build().execute(&mut *conn).await?;
    Ok(())
}

/// Áp một kết quả đã kiểm vào phiếu (ghi thẳng, hoặc khi kết quả của người được giao được duyệt). `by` = người ghi kết quả.
/// "Không nhận phiếu này" và "Cần bổ sung thông tin" đưa phiếu về Chờ xử lý (bỏ người nhận). Trả về trạng thái mới.
async fn apply_result(conn: &mut PgConnection, rid: Uuid, i: &ResultInput, by: Uuid) -> Result<&'static str, RepairError> {
    let reason = Some(i.reason.trim()).filter(|r| !r.is_empty());
    let new_status = match i.outcome.as_str() {
        "DONE" => "DONE",
        "MONITORING" => "MONITORING",
        "WAITING_PARTS" => "WAITING_PARTS",
        "WAITING_VENDOR" => "WAITING_VENDOR",
        "NOT_DONE" | "NEED_INFO" => "OPEN",
        _ => "PROPOSE_SCRAP",
    };
    if i.outcome == "NEED_INFO" {
        // Cần bổ sung thông tin: phiếu về Chờ xử lý (nhãn "Cần bổ sung", chưa nhận được), chờ người báo bổ sung
        sqlx::query(
            "UPDATE facility_repairs SET status = 'OPEN', claimed_by = NULL, claimed_at = NULL, assigned_by = NULL, confirm_status = 'NEED_INFO', confirm_note = $2, \
                    confirmed_by = $3, confirmed_at = now(), follow_until = NULL, pending_result = NULL, pending_by = NULL, sheet_dirty = true WHERE id = $1",
        )
        .bind(rid)
        .bind(reason)
        .bind(by)
        .execute(&mut *conn)
        .await?;
    } else if new_status == "OPEN" {
        // Không nhận phiếu này: như Trả lại hàng đợi, kèm lý do
        sqlx::query(
            "UPDATE facility_repairs SET status = 'OPEN', claimed_by = NULL, claimed_at = NULL, assigned_by = NULL, follow_until = NULL, \
                    pending_result = NULL, pending_by = NULL, sheet_dirty = true WHERE id = $1",
        )
        .bind(rid)
        .execute(&mut *conn)
        .await?;
    } else {
        sqlx::query(
            "UPDATE facility_repairs SET status = $2, reason = $3, resolution = CASE WHEN $2 = 'DONE' THEN $3 ELSE resolution END, \
                    parts_eta = CASE WHEN $2 = 'WAITING_PARTS' THEN $4 ELSE parts_eta END, \
                    vendor_reply = CASE WHEN $2 = 'WAITING_VENDOR' THEN NULL ELSE vendor_reply END, vendor_date = CASE WHEN $2 = 'WAITING_VENDOR' THEN NULL ELSE vendor_date END, \
                    done_by = CASE WHEN $5 THEN $6 ELSE NULL END, done_at = CASE WHEN $5 THEN now() ELSE NULL END, follow_until = $7, \
                    pending_result = NULL, pending_by = NULL, sheet_dirty = true \
             WHERE id = $1",
        )
        .bind(rid)
        .bind(new_status)
        .bind(reason)
        .bind(parse_date(&i.eta, "Ngày dự kiến có vật tư")?)
        .bind(logic::is_closed(new_status))
        .bind(by)
        .bind(if new_status == "MONITORING" { parse_date(&i.follow_until, "Thời hạn theo dõi")? } else { None })
        .execute(&mut *conn)
        .await?;
    }
    if new_status == "WAITING_PARTS" {
        save_parts(conn, rid, &i.parts).await?;
    }
    Ok(new_status)
}

/// Ghi kết quả (các lựa chọn ở `logic::OUTCOMES`). Người được giao (Người theo dõi) ghi thì phiếu thành "Chờ duyệt · <kết
/// quả>", chỉ có hiệu lực khi được duyệt (`decide_result`); người tự nhận sửa và Admin ghi thì có hiệu lực ngay.
pub async fn record_result(main: &PgPool, a: &Actor, id: &str, i: &ResultInput) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let reason = clean_text(&i.reason, logic::MAX_TEXT, "Ghi chú", false)?;
    let parts = clean_parts(&i.parts)?;
    logic::validate_result(&i.outcome, reason.as_deref().unwrap_or(""), parts.len()).map_err(RepairError::Invalid)?;
    parse_date(&i.eta, "Ngày dự kiến có vật tư")?;
    if i.outcome == "MONITORING" {
        let today = crate::components::ui::day::Day::from(crate::server::auto_plan::today_vn());
        logic::validate_follow(&i.follow_until, today).map_err(RepairError::Invalid)?;
    }
    let input = ResultInput {
        outcome: i.outcome.clone(),
        reason: reason.clone().unwrap_or_default(),
        parts: if i.outcome == "WAITING_PARTS" { parts } else { Vec::new() },
        eta: if i.outcome == "WAITING_PARTS" { i.eta.trim().to_string() } else { String::new() },
        follow_until: if i.outcome == "MONITORING" { i.follow_until.trim().to_string() } else { String::new() },
    };

    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).result {
        return invalid(match &l.claimer_name {
            _ if a.outcomes.is_empty() || (l.status == "MONITORING" && !a.outcomes.contains(&"MONITORING")) => "Bạn không được dùng tính năng này.".to_string(),
            Some(who) if logic::is_working(&l.status) => format!("Chỉ {who} hoặc Admin mới ghi kết quả được."),
            _ => "Chỉ ghi kết quả được cho yêu cầu đang sửa hoặc đang chờ.".to_string(),
        });
    }
    let label = logic::outcome_label(&input.outcome);
    if !a.outcomes.contains(&input.outcome.as_str()) {
        return invalid(format!("Bạn không được ghi kết quả \"{label}\"."));
    }
    if l.assigned_by.is_some() && !a.tech_editor {
        sqlx::query("UPDATE facility_repairs SET status = 'PENDING_APPROVAL', pending_result = $2, pending_by = $3, follow_until = NULL, sheet_dirty = true WHERE id = $1")
            .bind(rid)
            .bind(serde_json::to_value(&input).map_err(|e| sqlx::Error::Encode(e.into()))?)
            .bind(a.id)
            .execute(&mut *tx)
            .await?;
        event(&mut tx, rid, a.id, "PENDING", Some(&result_text(&input))).await?;
        log(&mut audits, a.id, rid, "UPDATE", format!("{label} {} (chờ duyệt)", l.code), json!({ "status": l.status }), json!({ "status": "PENDING_APPROVAL", "outcome": input.outcome }));
        tx.commit().await?;
        flush(main, audits).await?;
        crate::server::sync_schedule::wake();
        return Ok((format!("Đã gửi kết quả {}, chờ duyệt", l.code), rid.to_string()));
    }
    let new_status = apply_result(&mut tx, rid, &input, a.id).await?;
    let (kind, note_text) = match input.outcome.as_str() {
        "DONE" => ("DONE", reason.clone()),
        "MONITORING" => {
            let until = format!("Theo dõi đến {}", dmy(&input.follow_until));
            ("MONITOR", Some(reason.as_ref().map_or(until.clone(), |r| format!("{until}. {r}"))))
        }
        "WAITING_PARTS" => {
            let list = input.parts.iter().map(|p| format!("{} x{}", p.name, p.quantity)).collect::<Vec<_>>().join("; ");
            ("PARTS", Some(reason.as_ref().map_or(list.clone(), |r| format!("{list}. {r}"))))
        }
        "WAITING_VENDOR" => ("VENDOR", reason.clone()),
        "NOT_DONE" => ("NOT_DONE", reason.clone()),
        "NEED_INFO" => ("NEED_INFO", reason.clone()),
        _ => ("SCRAP_PROPOSE", reason.clone()),
    };
    event(&mut tx, rid, a.id, kind, note_text.as_deref()).await?;
    log(&mut audits, a.id, rid, "UPDATE", format!("{label} {}", l.code), json!({ "status": l.status }), json!({ "status": new_status, "reason": reason }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    let msg = match input.outcome.as_str() {
        "DONE" => format!("Đã ghi {} hoạt động bình thường", l.code),
        "MONITORING" => format!("Đã ghi {} đang theo dõi đến {}", l.code, dmy(&input.follow_until)),
        "WAITING_PARTS" => format!("Đã ghi {} đang thiếu vật tư", l.code),
        "WAITING_VENDOR" => format!("Đã ghi {} đang chờ nhà thầu phản hồi", l.code),
        "NOT_DONE" => format!("Đã trả {} về Chờ xử lý (không nhận phiếu này)", l.code),
        "NEED_INFO" => format!("Đã yêu cầu người báo bổ sung thông tin cho {}", l.code),
        _ => format!("Đã đề xuất hủy {}; chờ Admin duyệt", l.code),
    };
    Ok((msg, rid.to_string()))
}

/// Duyệt kết quả của người được giao (kết quả có hiệu lực, người hoàn thành = người ghi) hoặc trả lại (bắt buộc lý do;
/// phiếu về Đang sửa cho người đó).
pub async fn decide_result(main: &PgPool, a: &Actor, id: &str, approve: bool, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, logic::MAX_TEXT, "lý do trả lại", !approve)?;
    let w = writer(main)?;
    let mut audits = Vec::new();
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).approve {
        return invalid(if l.status == "PENDING_APPROVAL" { "Chỉ Admin hoặc Người quản trị thuộc bộ phận kỹ thuật duyệt được." } else { "Yêu cầu này không chờ duyệt kết quả." });
    }
    let (Some(input), Some(by)) = (pending_input(l.pending_result.as_ref()), l.pending_by) else { return invalid("Không đọc được kết quả chờ duyệt.") };
    let label = logic::outcome_label(&input.outcome);
    let (msg, summary, status) = if approve {
        let status = apply_result(&mut tx, rid, &input, by).await?;
        event(&mut tx, rid, a.id, "APPROVE", Some(&result_text(&input))).await?;
        (format!("Đã duyệt {}: {label}", l.code), format!("Duyệt kết quả {}: {label}", l.code), status)
    } else {
        sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', pending_result = NULL, pending_by = NULL, sheet_dirty = true WHERE id = $1").bind(rid).execute(&mut *tx).await?;
        event(&mut tx, rid, a.id, "RETURN", note.as_deref()).await?;
        (format!("Đã trả lại {}", l.code), format!("Trả lại kết quả {}", l.code), "IN_PROGRESS")
    };
    log(&mut audits, a.id, rid, "UPDATE", summary, json!({ "status": l.status, "outcome": input.outcome }), json!({ "status": status, "reason": note }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok((msg, rid.to_string()))
}

const UPDATER_ONLY: &str = "Chỉ người tạo yêu cầu, trưởng bộ phận đó, người nhận sửa hoặc Admin cập nhật được.";

/// Cửa sổ Thêm vật tư: lưu danh sách (ô "Đã có" từng dòng), ngày dự kiến, ghi chú rồi chuyển phiếu về Đang sửa cho người
/// nhận sửa. Không bắt tick hết "Đã có" (người dùng chốt 22/12/2026, câu 3).
pub async fn parts_ready(main: &PgPool, a: &Actor, id: &str, i: &PartsInput) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(&i.note, logic::MAX_TEXT, "Ghi chú", false)?;
    let parts = clean_parts(&i.parts)?;
    let eta = parse_date(&i.eta, "Ngày dự kiến có vật tư")?;
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).parts {
        return invalid(if l.status == "WAITING_PARTS" { UPDATER_ONLY } else { "Yêu cầu này không còn thiếu vật tư." });
    }
    save_parts(&mut tx, rid, &parts).await?;
    sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', parts_eta = $2, sheet_dirty = true WHERE id = $1").bind(rid).bind(eta).execute(&mut *tx).await?;
    let list = |have: bool| parts.iter().filter(|p| p.have == have).map(|p| format!("{} × {}", p.name, p.quantity)).collect::<Vec<_>>().join("; ");
    let (ready, missing) = (list(true), list(false));
    let mut text = "Đã đủ vật tư, chuyển kỹ thuật sửa.".to_string();
    if !ready.is_empty() {
        text += &format!("\nĐã có: {ready}");
    }
    if !missing.is_empty() {
        text += &format!("\nChưa đánh dấu “Đã có”: {missing}");
    }
    if let Some(n) = &note {
        text += &format!("\n{n}");
    }
    finish_update(main, tx, a, rid, &l, "PARTS_OK", &text).await
}

/// Cửa sổ Cập nhật nhà thầu: phản hồi (bắt buộc), ngày hẹn; phiếu về Đang sửa cho người nhận sửa.
pub async fn vendor_ready(main: &PgPool, a: &Actor, id: &str, reply: &str, date: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let reply = clean_text(reply, logic::MAX_TEXT, "phản hồi của nhà thầu", true)?.unwrap_or_default();
    let date = parse_date(date, "Ngày nhà thầu hẹn")?;
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;
    let l = lock(main, &mut tx, a, rid).await?;
    if !l.allowed(a).vendor {
        return invalid(if l.status == "WAITING_VENDOR" { UPDATER_ONLY } else { "Yêu cầu này không còn chờ nhà thầu." });
    }
    sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', vendor_reply = $2, vendor_date = $3, sheet_dirty = true WHERE id = $1").bind(rid).bind(&reply).bind(date).execute(&mut *tx).await?;
    let mut text = format!("Nhà thầu: {reply}");
    if let Some(d) = date {
        text += &format!("\nNgày nhà thầu hẹn: {}", d.format("%d/%m/%Y"));
    }
    finish_update(main, tx, a, rid, &l, "VENDOR_OK", &text).await
}

/// Phần chung của hai cửa sổ trên: dòng thời gian, nhật ký, lưu.
async fn finish_update(main: &PgPool, mut tx: sqlx::Transaction<'_, Postgres>, a: &Actor, rid: Uuid, l: &Locked, kind: &str, text: &str) -> Result<(String, String), RepairError> {
    event(&mut tx, rid, a.id, kind, Some(text)).await?;
    let mut audits = Vec::new();
    log(&mut audits, a.id, rid, "UPDATE", format!("{} {}", event_label(kind), l.code), json!({ "status": l.status }), json!({ "status": "IN_PROGRESS" }));
    tx.commit().await?;
    flush(main, audits).await?;
    crate::server::sync_schedule::wake();
    Ok((format!("{}: đã chuyển sang Đang sửa", l.code), rid.to_string()))
}

/// Ô "Bộ phận kỹ thuật" ở Cài đặt ứng dụng › MAINTENANCE REQUIRED.
pub async fn tech_department_view(main: &PgPool) -> Result<TechDepartment, sqlx::Error> {
    let current = super::store::tech_department(main).await?;
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM departments WHERE is_active OR id = $1 ORDER BY lower(name)").bind(current).fetch_all(main).await?;
    Ok(TechDepartment { id: current.map(|c| c.to_string()).unwrap_or_default(), departments: rows.into_iter().map(|(id, name)| (id.to_string(), name)).collect(), default_name: String::new() })
}

pub async fn save_tech_department(main: &PgPool, a: &Actor, id: &str) -> Result<String, RepairError> {
    if !a.is_admin {
        return invalid("Chỉ Admin chọn được bộ phận kỹ thuật.");
    }
    let (dept, message) = if id.trim().is_empty() {
        (None, "Đã bỏ chọn bộ phận kỹ thuật".to_string())
    } else {
        let did = parse_id(id)?;
        let name: Option<String> = sqlx::query_scalar("SELECT name FROM departments WHERE id = $1 AND is_active").bind(did).fetch_optional(main).await?;
        let Some(name) = name else { return invalid("Bộ phận không còn dùng. Chọn bộ phận khác.") };
        (Some(did), format!("Bộ phận kỹ thuật: {name}"))
    };
    super::store::save_tech_department(main, a.id, dept).await?;
    audit(main, a.id, format!("Cài đặt MAINTENANCE REQUIRED. {message}")).await?;
    Ok(message)
}

/// Ô "Bộ phận người hỗ trợ" ở Cài đặt ứng dụng › Bảo trì (`id` rỗng = theo Bộ phận kỹ thuật).
pub async fn support_department_view(main: &PgPool) -> Result<TechDepartment, sqlx::Error> {
    let current = super::store::support_department(main).await?;
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM departments WHERE is_active OR id = $1 ORDER BY lower(name)").bind(current).fetch_all(main).await?;
    Ok(TechDepartment {
        id: current.map(|c| c.to_string()).unwrap_or_default(),
        departments: rows.into_iter().map(|(id, name)| (id.to_string(), name)).collect(),
        default_name: super::store::default_support_department(main).await?.map(|(_, n)| n).unwrap_or_default(),
    })
}

pub async fn save_support_department(main: &PgPool, a: &Actor, id: &str) -> Result<String, RepairError> {
    if !a.is_admin {
        return invalid("Chỉ Admin chọn được bộ phận người hỗ trợ.");
    }
    let (dept, message) = if id.trim().is_empty() {
        (None, "Người hỗ trợ: theo bộ phận kỹ thuật".to_string())
    } else {
        let did = parse_id(id)?;
        let name: Option<String> = sqlx::query_scalar("SELECT name FROM departments WHERE id = $1 AND is_active").bind(did).fetch_optional(main).await?;
        let Some(name) = name else { return invalid("Bộ phận không còn dùng. Chọn bộ phận khác.") };
        (Some(did), format!("Người hỗ trợ: bộ phận {name}"))
    };
    super::store::save_support_department(main, a.id, dept).await?;
    audit(main, a.id, format!("Cài đặt Bảo trì. {message}")).await?;
    Ok(message)
}

/// Phiếu Đang theo dõi đã qua hết ngày hạn (giờ Việt Nam) tự chuyển Hoàn thành, không báo lại. Người hoàn thành = người
/// theo dõi; ghi chú lúc đặt theo dõi giữ làm cách xử lý; dòng thời gian ghi AUTO_DONE (không có người làm). Trả về số phiếu đã chuyển.
/// Gọi từ việc nền (`sync::tick`).
pub async fn expire_monitoring(main: &PgPool) -> Result<u64, RepairError> {
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;
    let done: Vec<(Uuid, String)> = sqlx::query_as(
        "UPDATE facility_repairs SET status = 'DONE', done_by = claimed_by, done_at = now(), sheet_dirty = true \
         WHERE status = 'MONITORING' AND follow_until < (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date \
         RETURNING id, to_char(follow_until, 'DD/MM/YYYY')",
    )
    .fetch_all(&mut *tx)
    .await?;
    for (rid, until) in &done {
        sqlx::query("INSERT INTO facility_repair_events (repair_id, user_id, kind, note) VALUES ($1, NULL, 'AUTO_DONE', $2)")
            .bind(rid)
            .bind(format!("Hết thời hạn theo dõi ({until})"))
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(done.len() as u64)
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
    crate::server::sync_schedule::wake();
    Ok((if approve { format!("Đã duyệt hủy: {} chuyển sang Ngưng sử dụng", l.code) } else { format!("Đã từ chối hủy; {} quay lại đang sửa", l.code) }, rid.to_string()))
}

// ------------------------------------------------------------------ danh mục (Admin)

pub async fn save_category(main: &PgPool, a: &Actor, c: &Category) -> Result<String, RepairError> {
    let name = clean_text(&c.name, 60, "Tên hạng mục", true)?.unwrap_or_default();
    if !matches!(c.source.as_str(), "" | SOURCE_EQUIPMENT) {
        return invalid("Nguồn dữ liệu của hạng mục không đúng.");
    }
    // "Đúng tên" chỉ có nghĩa khi có nguồn
    let exact_name = c.exact_name && !c.source.is_empty();
    let w = writer(main)?;
    let pool = &w.pool;
    let res = if c.id.trim().is_empty() {
        sqlx::query(
            "INSERT INTO repair_categories (name, requires_location, is_active, source, exact_name, sort_order) \
             VALUES ($1, $2, $3, $4, $5, COALESCE((SELECT max(sort_order) + 10 FROM repair_categories), 10))",
        )
        .bind(&name)
        .bind(c.requires_location)
        .bind(c.is_active)
        .bind(&c.source)
        .bind(exact_name)
        .execute(pool)
        .await
    } else {
        sqlx::query("UPDATE repair_categories SET name = $2, requires_location = $3, is_active = $4, source = $5, exact_name = $6 WHERE id = $1")
            .bind(parse_id(&c.id)?)
            .bind(&name)
            .bind(c.requires_location)
            .bind(c.is_active)
            .bind(&c.source)
            .bind(exact_name)
            .execute(pool)
            .await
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
    /// Ảnh kèm lần cập nhật (`stage` = UPDATE): dòng thời gian chứa ảnh
    pub event_id: Option<Uuid>,
}

/// Kiểm quyền thêm ảnh và số ảnh tối đa; trả về thông tin để đặt tên/thư mục.
pub async fn photo_target(main: &PgPool, a: &Actor, repair_id: &str, stage: &str) -> Result<PhotoTarget, RepairError> {
    let rid = parse_id(repair_id)?;
    let mut conn = data(main).acquire().await?;
    let l = {
        // Không cần khóa ghi: chỉ đọc để kiểm quyền
        type Row = (String, Option<Uuid>, Option<Uuid>, Option<Uuid>, String, Option<Uuid>);
        let row: Option<Row> = sqlx::query_as(
            "SELECT r.status, r.reported_by, r.claimed_by, r.done_by, r.code, r.department_id FROM facility_repairs r WHERE r.id = $1",
        )
        .bind(rid)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((status, reported_by, claimed_by, done_by, code, dept)) = row else { return invalid("Không tìm thấy yêu cầu sửa.") };
        if !a.sees(reported_by, claimed_by, dept) {
            return invalid("Không tìm thấy yêu cầu sửa.");
        }
        (status, reported_by, claimed_by, done_by, code)
    };
    let (status, reported_by, claimed_by, done_by, code) = l;
    if stage == "UPDATE" {
        // Ảnh kèm cập nhật vật tư / nhà thầu / lỗi mới: chỉ người vừa ghi lần cập nhật đó, trong 30 phút, tối đa 4 ảnh mỗi lần
        let ev: Option<(Uuid, i64)> = sqlx::query_as(
            "SELECT ev.id, (SELECT count(*) FROM facility_repair_photos p WHERE p.event_id = ev.id) FROM facility_repair_events ev \
             WHERE ev.repair_id = $1 AND ev.user_id = $2 AND ev.kind IN ('PARTS_OK', 'VENDOR_OK', 'REOPEN') AND ev.created_at > now() - interval '30 minutes' \
             ORDER BY ev.created_at DESC LIMIT 1",
        )
        .bind(rid)
        .bind(a.id)
        .fetch_optional(&mut *conn)
        .await?;
        return match ev {
            None => invalid("Bạn không thêm được ảnh cho yêu cầu này ở bước này."),
            Some((_, n)) if n as usize >= logic::MAX_PHOTOS_PER_STAGE => invalid(format!("Mỗi bước tối đa {} ảnh.", logic::MAX_PHOTOS_PER_STAGE)),
            Some((event_id, _)) => Ok(PhotoTarget { repair_id: rid, code, event_id: Some(event_id) }),
        };
    }
    // Người vừa ghi kết quả còn gửi được ảnh kết quả trong 30 phút: form đóng ngay khi lưu, ảnh gửi sau, lúc đó phiếu có thể
    // đã rời tay người này (trả về Chờ xử lý, hoàn thành, chờ duyệt).
    let vua_ghi: bool = stage == "RESULT"
        && sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM facility_repair_events WHERE repair_id = $1 AND user_id = $2 AND created_at > now() - interval '30 minutes' \
             AND kind IN ('PENDING', 'DONE', 'MONITOR', 'PARTS', 'VENDOR', 'NOT_DONE', 'NEED_INFO', 'SCRAP_PROPOSE'))",
        )
        .bind(rid)
        .bind(a.id)
        .fetch_one(&mut *conn)
        .await?;
    let la_chu = claimed_by == Some(a.id) || done_by == Some(a.id) || vua_ghi || (status == "MONITORING" && a.can_monitor(claimed_by));
    if !logic::can_attach(stage, &status, reported_by == Some(a.id), la_chu, a.is_admin) {
        return invalid("Bạn không thêm được ảnh cho yêu cầu này ở bước này.");
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repair_photos WHERE repair_id = $1 AND stage = $2").bind(rid).bind(stage).fetch_one(&mut *conn).await?;
    if n as usize >= logic::MAX_PHOTOS_PER_STAGE {
        return invalid(format!("Mỗi bước tối đa {} ảnh.", logic::MAX_PHOTOS_PER_STAGE));
    }
    Ok(PhotoTarget { repair_id: rid, code, event_id: None })
}

/// Lưu ảnh vào database trước (đảm bảo không mất khi Google trục trặc); trả về id ảnh.
pub async fn photo_insert(main: &PgPool, a: &Actor, t: &PhotoTarget, stage: &str, file_name: &str, mime: &str, data: &[u8]) -> Result<Uuid, RepairError> {
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO facility_repair_photos (repair_id, stage, file_name, mime, size_bytes, pending_data, uploaded_by, event_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(t.repair_id)
    .bind(stage)
    .bind(file_name)
    .bind(mime)
    .bind(data.len() as i32)
    .bind(data)
    .bind(a.id)
    .bind(t.event_id)
    .fetch_one(&mut *tx)
    .await?;
    if t.event_id.is_none() {
        sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id = $1").bind(t.repair_id).execute(&mut *tx).await?;
        event(&mut tx, t.repair_id, a.id, "PHOTO", Some(if stage == "REQUEST" { "Ảnh lúc báo" } else { "Ảnh kết quả" })).await?;
    }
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
