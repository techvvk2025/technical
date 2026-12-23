use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Một tài khoản để chọn (ví dụ lọc nhật ký theo người thực hiện).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssigneeOption {
    pub id: String,
    pub label: String,
}

use crate::api::equipment::MutationResult;

pub const ROLES: [&str; 3] = ["ADMIN", "EDITOR", "VIEWER"];
/// Entity filter keys (E3): (filter key, label). One key may cover several `entity_type` values, see `audit_entity_types`.
pub const AUDIT_ENTITY_FILTERS: [(&str, &str); 12] = [
    ("equipment", "Thiết bị"),
    ("account", "Tài khoản"),
    ("department", "Bộ phận"),
    ("app", "Ứng dụng"),
    ("sheet_source", "Nguồn Google Sheet"),
    ("common_data", "Dữ liệu chung"),
    ("maintenance_log", "Lịch sử bảo trì"),
    ("repair", "Sửa chữa"),
    ("event", "Lịch tiệc"),
    ("hoso", "Hồ sơ"),
    ("energy", "Năng Lượng"),
    ("settings", "Cài đặt"),
];

/// `maintenance_history.entity_type` values behind a filter key (empty = unknown key).
pub fn audit_entity_types(key: &str) -> &'static [&'static str] {
    match key {
        "equipment" => &["equipment"],
        "account" => &["user"],
        "department" => &["department"],
        "app" => &["app"],
        "sheet_source" => &["sheet_source"],
        "common_data" => &["common_data"],
        "maintenance_log" => &["maintenance_log"],
        "repair" => &["facility_repair", "facility_repair_settings", "repair_log"],
        "event" => &["event"],
        "hoso" => &["hoso"],
        "energy" => &["energy"],
        "settings" => &["google_key", "app_google_key", "database", "data_group", "mail_server"],
        _ => &[],
    }
}
pub const AUDIT_ACTIONS: [&str; 4] = ["CREATE", "UPDATE", "DELETE", "IMPORT"];
pub const DEFAULT_AUDIT_PAGE_SIZE: i64 = 20;

pub fn role_label(role: &str) -> &'static str {
    match role {
        "ADMIN" => "Admin",
        "EDITOR" => "Người quản trị",
        "VIEWER" => "Người theo dõi",
        _ => "Không rõ",
    }
}

/// Viết trọn chuỗi class để Tailwind nhận ra.
pub fn role_badge_class(role: &str) -> &'static str {
    match role {
        "ADMIN" => "inline-flex items-center whitespace-nowrap rounded-full bg-cyan-400/15 px-2.5 py-1 text-xs font-medium text-cyan-300",
        "EDITOR" => "inline-flex items-center whitespace-nowrap rounded-full bg-violet-400/15 px-2.5 py-1 text-xs font-medium text-violet-300",
        _ => "inline-flex items-center whitespace-nowrap rounded-full bg-slate-400/15 px-2.5 py-1 text-xs font-medium text-slate-300",
    }
}

pub fn entity_label(entity: &str) -> &'static str {
    match entity {
        "equipment" => "Thiết bị",
        "user" => "Tài khoản",
        "import_log" => "Nhập dữ liệu",
        "annual_plan" => "Kế hoạch năm",
        "sheet_source" => "Nguồn Google Sheet",
        "app" => "Ứng dụng",
        "maintenance_log" => "Lịch sử bảo trì",
        "department" => "Bộ phận",
        "facility_repair" | "facility_repair_settings" | "repair_log" => "Sửa chữa",
        "common_data" => "Dữ liệu chung",
        "event" => "Lịch tiệc",
        "hoso" => "Hồ sơ",
        "energy" => "Năng Lượng",
        "google_key" | "app_google_key" | "database" | "data_group" | "mail_server" => "Cài đặt",
        _ => "Khác",
    }
}

pub fn action_label(action: &str) -> &'static str {
    match action {
        "CREATE" => "Thêm",
        "UPDATE" => "Sửa",
        "DELETE" => "Ẩn / xóa",
        "IMPORT" => "Nhập",
        _ => "Khác",
    }
}

pub fn action_badge_class(action: &str) -> &'static str {
    match action {
        "CREATE" => "inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#e5f2ea] px-2 text-xs font-semibold text-[#1d5e37]",
        "UPDATE" => "inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#fff1d6] px-2 text-xs font-semibold text-[#8a4b00]",
        "DELETE" => "inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#fde2da] px-2 text-xs font-semibold text-[#9a3412]",
        _ => "inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#e6eef7] px-2 text-xs font-semibold text-[#1e4f86]",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccountItem {
    pub id: String,
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub must_change_password: bool,
    pub is_active: bool,
    /// Chưa đặt mật khẩu (Admin vừa tạo hoặc vừa đặt lại): người dùng tự đặt ở lần đăng nhập tới.
    #[serde(default)]
    pub password_unset: bool,
    /// Chuỗi rỗng = chưa từng đăng nhập.
    pub last_login: String,
    pub created: String,
    /// Tài khoản này chính là người đang xem.
    pub is_me: bool,
        /// Số phút còn bị khóa đăng nhập do nhập sai nhiều lần; 0 = không bị khóa.
    pub lock_minutes: i64,
    /// Bộ phận (rỗng = chưa phân), màu bộ phận và cờ trưởng bộ phận.
    pub department_id: String,
    pub department_name: String,
    pub department_color: String,
    pub is_head: bool,
    /// Số yêu cầu sửa chữa người này đang nhận mà chưa xong.
    pub open_repairs: i64,
}

/// Kết quả tạo tài khoản hoặc đặt lại mật khẩu. Không có mật khẩu: người dùng tự đặt ở lần đăng nhập đầu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccountResult {
    pub ok: bool,
    pub message: String,
    /// Id of the account just created (empty on failure and on password reset).
    pub user_id: String,
}

impl AccountResult {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), user_id: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuditFilter {
    pub search: String,
    /// Mã người thực hiện; rỗng = tất cả; "SYSTEM" = hệ thống hoặc dòng lệnh
    pub user_id: String,
    pub entity: String,
    pub action: String,
    /// Ngày dạng YYYY-MM-DD (giờ Việt Nam); rỗng = không giới hạn
    pub from: String,
    pub to: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for AuditFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            user_id: String::new(),
            entity: String::new(),
            action: String::new(),
            from: String::new(),
            to: String::new(),
            page: 1,
            page_size: DEFAULT_AUDIT_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuditItem {
    pub time: String,
    pub who: String,
    pub entity: String,
    pub action: String,
    pub summary: String,
    /// Nội dung trước và sau (JSON dạng chữ, đã cắt ngắn); rỗng nếu không có.
    pub before: String,
    pub after: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuditPage {
    pub items: Vec<AuditItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Values still available in each filter box under the other filters (conditional filters).
    pub facets: AuditFacets,
}

/// Values of the three select boxes of the audit log that still have rows under the other filters.
/// A value that is currently chosen is always included (so the box never loses its own selection).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AuditFacets {
    /// Actors with rows ("Hệ thống" is separate: `has_system`).
    pub users: Vec<AssigneeOption>,
    pub has_system: bool,
    /// Keys of `AUDIT_ENTITY_FILTERS`, in that order.
    pub entities: Vec<String>,
    /// Values of `AUDIT_ACTIONS`, in that order.
    pub actions: Vec<String>,
}

impl AuditPage {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExportLogItem {
    pub time: String,
    pub who: String,
    pub dataset: String,
    pub format: String,
    pub rows: i32,
    pub detail: String,
}

// ---------------------------------------------------------------------------
// Chỉ chạy phía server
// ---------------------------------------------------------------------------

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này, hoặc phiên đăng nhập đã hết hạn.";

#[cfg(feature = "ssr")]
const SYSTEM_NAME: &str = "Hệ thống / dòng lệnh";

#[cfg(feature = "ssr")]
fn clip(text: String) -> String {
    const MAX: usize = 1500;
    if text.chars().count() > MAX {
        let mut cut: String = text.chars().take(MAX).collect();
        cut.push('…');
        cut
    } else {
        text
    }
}

#[cfg(feature = "ssr")]
fn parse_user_id(text: &str) -> Result<sqlx::types::Uuid, String> {
    text.trim()
        .parse::<sqlx::types::Uuid>()
        .map_err(|_| "Mã tài khoản không hợp lệ.".to_string())
}

#[cfg(feature = "ssr")]
enum AuditUser {
    Any,
    System,
    Id(sqlx::types::Uuid),
}

#[cfg(feature = "ssr")]
struct ParsedAudit {
    search: String,
    user: AuditUser,
    entity: Option<Vec<String>>,
    action: Option<String>,
    from: Option<chrono::NaiveDate>,
    to: Option<chrono::NaiveDate>,
}

#[cfg(feature = "ssr")]
fn parse_date(text: &str) -> Result<Option<chrono::NaiveDate>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| "Ngày không hợp lệ.".to_string())
}

#[cfg(feature = "ssr")]
fn parse_audit_filter(f: &AuditFilter) -> Result<ParsedAudit, String> {
    let user = match f.user_id.trim() {
        "" => AuditUser::Any,
        "SYSTEM" => AuditUser::System,
        other => AuditUser::Id(parse_user_id(other)?),
    };
    let entity = match f.entity.trim() {
        "" => None,
        e if !audit_entity_types(e).is_empty() => {
            Some(audit_entity_types(e).iter().map(|t| t.to_string()).collect())
        }
        _ => return Err("Loại đối tượng không hợp lệ.".to_string()),
    };
    let action = match f.action.trim() {
        "" => None,
        a if AUDIT_ACTIONS.contains(&a) => Some(a.to_string()),
        _ => return Err("Hành động không hợp lệ.".to_string()),
    };
    let from = parse_date(&f.from)?;
    let to = parse_date(&f.to)?;
    if let (Some(a), Some(b)) = (from, to) {
        if a > b {
            return Err("Ngày bắt đầu phải trước hoặc bằng ngày kết thúc.".to_string());
        }
    }
    Ok(ParsedAudit {
        search: crate::components::ui::text_fold::fold(&crate::server::import::text::clean(&f.search)),
        user,
        entity,
        action,
        from,
        to,
    })
}

#[cfg(feature = "ssr")]
fn fold_pairs() -> &'static (String, String) {
    static PAIRS: std::sync::LazyLock<(String, String)> =
        std::sync::LazyLock::new(crate::components::ui::text_fold::sql_translate_pairs);
    &PAIRS
}

/// Flatten a JSON snapshot into `key: value` lines (non-objects keep their JSON text).
#[cfg(feature = "ssr")]
fn flat_lines(v: &serde_json::Value, only: Option<&[String]>) -> String {
    use serde_json::Value;
    match v {
        Value::Object(map) => map
            .iter()
            .filter(|(k, _)| only.map_or(true, |keys| keys.contains(k)))
            .map(|(k, val)| {
                let text = match val {
                    Value::String(t) => t.clone(),
                    Value::Null => "—".to_string(),
                    other => other.to_string(),
                };
                format!("{k}: {text}")
            })
            .collect::<Vec<_>>()
            .join("\n"),
        other => other.to_string(),
    }
}

/// Before/after text for the detail box. UPDATE rows list only the keys whose value changed
/// (plus the anchor keys `code` and `username`); other rows list everything.
#[cfg(feature = "ssr")]
fn detail_lines(
    before: Option<&serde_json::Value>,
    after: Option<&serde_json::Value>,
    action: &str,
) -> (String, String) {
    use serde_json::Value;
    if action == "UPDATE" {
        if let (Some(Value::Object(b)), Some(Value::Object(a))) = (before, after) {
            let mut keys: Vec<String> = Vec::new();
            for k in b.keys().chain(a.keys()) {
                let changed = b.get(k) != a.get(k);
                let anchor = k == "code" || k == "username";
                if (changed || anchor) && !keys.contains(k) {
                    keys.push(k.clone());
                }
            }
            return (
                flat_lines(before.unwrap(), Some(&keys)),
                flat_lines(after.unwrap(), Some(&keys)),
            );
        }
    }
    (
        before.map(|v| flat_lines(v, None)).unwrap_or_default(),
        after.map(|v| flat_lines(v, None)).unwrap_or_default(),
    )
}

/// Which select box to leave out when building the conditions of that box's own list of values.
#[cfg(feature = "ssr")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum AuditFacet {
    User,
    Entity,
    Action,
}

#[cfg(feature = "ssr")]
fn push_audit_filters(qb: &mut sqlx::QueryBuilder<'_, sqlx::Postgres>, p: &ParsedAudit, skip: Option<AuditFacet>) {
    qb.push(" WHERE true");
    if skip != Some(AuditFacet::User) {
        match &p.user {
            AuditUser::Any => {}
            AuditUser::System => {
                qb.push(" AND h.user_id IS NULL");
            }
            AuditUser::Id(id) => {
                qb.push(" AND h.user_id = ").push_bind(*id);
            }
        }
    }
    if skip != Some(AuditFacet::Entity) {
        if let Some(entity) = &p.entity {
            qb.push(" AND h.entity_type = ANY(").push_bind(entity.clone()).push(")");
        }
    }
    if skip != Some(AuditFacet::Action) {
        if let Some(action) = &p.action {
            qb.push(" AND h.action = ").push_bind(action.clone());
        }
    }
    if let Some(from) = p.from {
        qb.push(" AND (h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date >= ").push_bind(from);
    }
    if let Some(to) = p.to {
        qb.push(" AND (h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date <= ").push_bind(to);
    }
    if !p.search.is_empty() {
        let pattern = format!("%{}%", crate::api::equipment::escape_like(&p.search));
        let (from_chars, to_chars) = fold_pairs();
        qb.push(" AND translate(lower(coalesce(h.summary, '')), ")
            .push_bind(from_chars.clone())
            .push(", ")
            .push_bind(to_chars.clone())
            .push(") LIKE ")
            .push_bind(pattern)
            .push(" ESCAPE '\\'");
    }
}

/// Cảnh báo "database mới hơn bản app đang chạy". Chỉ Admin thấy; người khác (hoặc không có cảnh báo) nhận `None`.
#[server]
pub async fn db_schema_warning() -> Result<Option<String>, ServerFnError> {
    use crate::api::auth::require_admin;

    if require_admin().await.is_err() {
        return Ok(None);
    }
    let versions = crate::server::db::unknown_migrations();
    if versions.is_empty() {
        return Ok(None);
    }
    let list = versions.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ");
    Ok(Some(format!(
        "Database mới hơn bản app đang chạy (migration {list}). Cần deploy bản code mới nhất; một số chức năng mới có thể chưa dùng được."
    )))
}

/// Danh sách mọi tài khoản. Chỉ Admin.
#[server]
pub async fn list_accounts() -> Result<Vec<AccountItem>, ServerFnError> {
    use sqlx::types::Uuid;

    use crate::api::auth::require_admin;
    use crate::server::auth::throttle;
    use crate::server::db;

    let me = require_admin().await?;
    let pool = db::pool();
    type Row = (Uuid, String, String, String, bool, bool, bool, Option<String>, String, Option<Uuid>, Option<String>, Option<String>, bool, i64);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT u.id, u.username, u.full_name, u.role, u.must_change_password, u.is_active, \
                (u.password_hash = '!unset'), \
                to_char(last_login_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                to_char(u.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY'), \
                u.department_id, d.name, d.color, u.is_department_head, 0::bigint \
         FROM users u LEFT JOIN departments d ON d.id = u.department_id WHERE u.deleted_at IS NULL ORDER BY u.is_active DESC, u.username",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;
    let locked = throttle::locked_usernames(pool).await.map_err(db_error)?;
    // Phần 2: phiếu đang nhận ở database của nhóm Phiếu yêu cầu (có thể là database phụ): đếm riêng, ghép theo mã người
    let claimed: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT claimed_by, count(*) FROM facility_repairs \
         WHERE claimed_by IS NOT NULL AND status IN ('IN_PROGRESS','WAITING_PARTS','WAITING_VENDOR','PROPOSE_SCRAP','MONITORING','PENDING_APPROVAL') GROUP BY claimed_by",
    )
    .fetch_all(&crate::server::databases::routing::pool_or("phieu_yeu_cau", pool))
    .await
    .map_err(db_error)?;
    let claimed: std::collections::HashMap<Uuid, i64> = claimed.into_iter().collect();

    Ok(rows
        .into_iter()
        .map(
            |(id, username, full_name, role, must_change_password, is_active, password_unset, last_login, created, dept_id, dept_name, dept_color, is_head, open_repairs)| {
                let lock_minutes = locked
                    .get(&username)
                    .map(|secs| throttle::minutes_left(*secs))
                    .unwrap_or(0);
                let open_repairs = open_repairs + claimed.get(&id).copied().unwrap_or(0);
                AccountItem {
                    is_me: id == me.id,
                    id: id.to_string(),
                    username,
                    full_name,
                    role,
                    must_change_password,
                    is_active,
                    password_unset,
                    last_login: last_login.unwrap_or_default(),
                    created,
                    lock_minutes,
                    department_id: dept_id.map(|d| d.to_string()).unwrap_or_default(),
                    department_name: dept_name.unwrap_or_default(),
                    department_color: dept_color.unwrap_or_default(),
                    is_head,
                    open_repairs,
                }
            },
        )
        .collect())
}

/// Tạo tài khoản mới (không mật khẩu). Chỉ Admin.
#[server]
pub async fn create_account(
    username: String,
    full_name: String,
    role: String,
) -> Result<AccountResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::api::validate::{check_full_name, check_username};
    use crate::server::auth::users::{create_user, Role, UserError};
    use crate::server::db;

    let Ok(admin) = require_admin().await else {
        return Ok(AccountResult::failure(DENIED));
    };
    let Some(role) = Role::parse(&role) else {
        return Ok(AccountResult::failure("Vai trò không hợp lệ."));
    };
    let username = username.trim().to_lowercase();
    if let Err(m) = check_username(&username) {
        return Ok(AccountResult::failure(m));
    }
    if let Err(m) = check_full_name(&full_name) {
        return Ok(AccountResult::failure(m));
    }
    match create_user(db::pool(), Some(admin.id), &username, &full_name, role).await {
        Ok(user_id) => Ok(AccountResult {
            ok: true,
            message: format!("Đã tạo tài khoản {username}. Người dùng tự đặt mật khẩu ở lần đăng nhập đầu."),
            user_id: user_id.to_string(),
        }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(AccountResult::failure(e.to_string())),
    }
}

/// Sửa họ tên và vai trò. Chỉ Admin. Đổi vai trò thì người đó bị đăng xuất khỏi mọi thiết bị.
#[server]
pub async fn update_account(
    user_id: String,
    full_name: String,
    role: String,
) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::admin;
    use crate::server::auth::users::UserError;
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_user_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match admin::update(db::pool(), me.id, id, &full_name, &role).await {
        Ok(username) => Ok(MutationResult {
            ok: true,
            message: format!("Đã cập nhật tài khoản {username}"),
            code: String::new(),
        }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Khóa hoặc mở khóa tài khoản. Chỉ Admin. Khóa thì người đó bị đăng xuất khỏi mọi thiết bị.
#[server]
pub async fn set_account_active(user_id: String, active: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::admin;
    use crate::server::auth::users::UserError;
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_user_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match admin::set_active(db::pool(), me.id, id, active).await {
        Ok(username) => Ok(MutationResult {
            ok: true,
            message: if active {
                format!("Đã mở khóa tài khoản {username}")
            } else {
                format!("Đã khóa tài khoản {username}")
            },
            code: String::new(),
        }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Đặt lại mật khẩu của người khác = đưa về chưa đặt (người dùng tự đặt lại). Chỉ Admin.
#[server]
pub async fn reset_account_password(user_id: String) -> Result<AccountResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::admin;
    use crate::server::auth::users::UserError;
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(AccountResult::failure(DENIED));
    };
    let id = match parse_user_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(AccountResult::failure(m)),
    };
    match admin::reset_password(db::pool(), me.id, id).await {
        Ok(username) => Ok(AccountResult {
            ok: true,
            message: format!("Đã đặt lại mật khẩu của {username}."),
            user_id: String::new(),
        }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(AccountResult::failure(e.to_string())),
    }
}

/// Xóa tài khoản (xóa mềm: lịch sử vẫn giữ, hiện kèm "(đã xóa)"). Chỉ Admin; phải gõ lại đúng tên đăng nhập.
#[server]
pub async fn delete_account(user_id: String, confirm_username: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::admin;
    use crate::server::auth::users::UserError;
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_user_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match admin::delete(db::pool(), me.id, id, &confirm_username).await {
        Ok(username) => Ok(MutationResult { ok: true, message: format!("Đã xóa tài khoản {username}"), code: String::new() }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Danh sách người thực hiện để lọc nhật ký (gồm cả tài khoản đã khóa). Chỉ Admin.
#[server]
pub async fn list_audit_actors() -> Result<Vec<AssigneeOption>, ServerFnError> {
    use sqlx::types::Uuid;

    use crate::api::auth::require_admin;
    use crate::server::db;

    require_admin().await?;
    let rows: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, full_name, COALESCE(deleted_username, username) FROM users ORDER BY deleted_at IS NOT NULL, full_name")
            .fetch_all(db::pool())
            .await
            .map_err(db_error)?;
    Ok(rows
        .into_iter()
        .map(|(id, full_name, username)| AssigneeOption {
            id: id.to_string(),
            label: format!("{full_name} ({username})"),
        })
        .collect())
}

/// Values for the three select boxes: each box lists what has rows under the OTHER filters (never its own).
/// The chosen value of a box is always kept, even when no row matches any more.
#[cfg(feature = "ssr")]
async fn audit_facets(pool: &sqlx::PgPool, p: &ParsedAudit) -> Result<AuditFacets, sqlx::Error> {
    use sqlx::types::Uuid;
    use sqlx::{Postgres, QueryBuilder};

    // One statement (one connection, one round trip) with the three lists glued by UNION ALL; each part leaves out its
    // own box. Columns: kind, id/value, full name, login, deleted.
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT 'u', h.user_id::text, u.full_name, COALESCE(u.deleted_username, u.username), u.deleted_at IS NOT NULL \
         FROM (SELECT DISTINCT h.user_id FROM maintenance_history h",
    );
    push_audit_filters(&mut qb, p, Some(AuditFacet::User));
    qb.push(") h LEFT JOIN users u ON u.id = h.user_id UNION ALL SELECT 'e', e.entity_type, NULL, NULL, NULL FROM (SELECT DISTINCT h.entity_type FROM maintenance_history h");
    push_audit_filters(&mut qb, p, Some(AuditFacet::Entity));
    qb.push(") e UNION ALL SELECT 'a', a.action, NULL, NULL, NULL FROM (SELECT DISTINCT h.action FROM maintenance_history h");
    push_audit_filters(&mut qb, p, Some(AuditFacet::Action));
    qb.push(") a");

    type FacetRow = (String, Option<String>, Option<String>, Option<String>, Option<bool>);
    let rows: Vec<FacetRow> = qb.build_query_as::<FacetRow>().fetch_all(pool).await?;
    let mut user_rows = Vec::new();
    let mut entity_rows: Vec<String> = Vec::new();
    let mut action_rows: Vec<String> = Vec::new();
    for (kind, a, b, c, d) in rows {
        match kind.as_str() {
            "u" => user_rows.push((a.and_then(|v| v.parse::<Uuid>().ok()), b, c, d)),
            "e" => entity_rows.extend(a),
            _ => action_rows.extend(a),
        }
    }

    let mut has_system = matches!(p.user, AuditUser::System);
    let mut users: Vec<(bool, String, String, String)> = Vec::new(); // (deleted, full_name, id, label)
    for (id, full_name, username, deleted) in user_rows {
        match (id, full_name) {
            (None, _) => has_system = true,
            (Some(id), Some(full_name)) => {
                let label = format!("{full_name} ({})", username.unwrap_or_default());
                users.push((deleted.unwrap_or(false), full_name, id.to_string(), label));
            }
            _ => {}
        }
    }
    // Chosen actor with no row left under the other filters: still listed
    if let AuditUser::Id(chosen) = &p.user {
        let chosen = chosen.to_string();
        if !users.iter().any(|u| u.2 == chosen) {
            let found: Option<(String, String, bool)> = sqlx::query_as(
                "SELECT full_name, COALESCE(deleted_username, username), deleted_at IS NOT NULL FROM users WHERE id::text = $1",
            )
            .bind(&chosen)
            .fetch_optional(pool)
            .await?;
            let (name, login, deleted) = found.unwrap_or_else(|| (chosen.clone(), String::new(), false));
            let label = if login.is_empty() { name.clone() } else { format!("{name} ({login})") };
            users.push((deleted, name, chosen, label));
        }
    }
    users.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));

    let mut entities: Vec<String> = AUDIT_ENTITY_FILTERS
        .iter()
        .filter(|(key, _)| audit_entity_types(key).iter().any(|t| entity_rows.iter().any(|e| e == t)))
        .map(|(key, _)| key.to_string())
        .collect();
    if let Some(chosen) = &p.entity {
        if let Some((key, _)) = AUDIT_ENTITY_FILTERS.iter().find(|(k, _)| audit_entity_types(k) == chosen.as_slice()) {
            if !entities.iter().any(|e| e == key) {
                entities.push(key.to_string());
            }
        }
    }
    let mut actions: Vec<String> = AUDIT_ACTIONS
        .iter()
        .filter(|a| action_rows.iter().any(|r| r == *a))
        .map(|a| a.to_string())
        .collect();
    if let Some(chosen) = &p.action {
        if !actions.contains(chosen) {
            actions.push(chosen.clone());
        }
    }

    Ok(AuditFacets {
        users: users.into_iter().map(|(_, _, id, label)| AssigneeOption { id, label }).collect(),
        has_system,
        entities,
        actions,
    })
}

/// Nhật ký thay đổi dữ liệu (ai, lúc nào, trước và sau). Chỉ Admin.
#[server]
pub async fn list_audit_log(filter: AuditFilter) -> Result<AuditPage, ServerFnError> {
    use sqlx::{Postgres, QueryBuilder};

    use crate::api::auth::require_admin;
    use crate::server::db;

    require_admin().await?;
    let pool = db::pool();
    let parsed = parse_audit_filter(&filter).map_err(ServerFnError::new)?;
    let page_size = filter.page_size.clamp(10, 100);

    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT count(*) FROM maintenance_history h");
    push_audit_filters(&mut count_qb, &parsed, None);
    let (total, facets) = tokio::try_join!(
        count_qb.build_query_scalar::<i64>().fetch_one(pool),
        audit_facets(pool, &parsed),
    )
    .map_err(db_error)?;

    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = filter.page.clamp(1, total_pages);

    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name, h.entity_type, h.action, h.summary, h.before_data, h.after_data \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id",
    );
    push_audit_filters(&mut qb, &parsed, None);
    qb.push(" ORDER BY h.created_at DESC, h.id LIMIT ").push_bind(page_size);
    qb.push(" OFFSET ").push_bind((page - 1) * page_size);

    type Row = (
        String,
        Option<String>,
        String,
        String,
        Option<String>,
        Option<serde_json::Value>,
        Option<serde_json::Value>,
    );
    let rows: Vec<Row> = qb
        .build_query_as::<Row>()
        .fetch_all(pool)
        .await
        .map_err(db_error)?;

    let items = rows
        .into_iter()
        .map(|(time, who, entity, action, summary, before, after)| {
            let (before, after) = detail_lines(before.as_ref(), after.as_ref(), &action);
            AuditItem {
            time,
            who: who.unwrap_or_else(|| SYSTEM_NAME.to_string()),
            entity,
            action,
            summary: summary.unwrap_or_default(),
            before: clip(before),
            after: clip(after),
            }
        })
        .collect();

    Ok(AuditPage { items, total, page, page_size, facets })
}

/// 100 lần tải dữ liệu gần nhất. Chỉ Admin.
#[server]
pub async fn list_export_log() -> Result<Vec<ExportLogItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::db;
    use crate::server::export::audit::{dataset_label, params_label};

    require_admin().await?;
    type Row = (String, Option<String>, String, String, i32, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT to_char(l.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI:SS'), \
                u.full_name, l.dataset, l.format, l.row_count, l.params::text \
         FROM export_logs l LEFT JOIN users u ON u.id = l.user_id \
         ORDER BY l.created_at DESC LIMIT 100",
    )
    .fetch_all(db::pool())
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(|(time, who, dataset, format, rows, params)| ExportLogItem {
            time,
            who: who.unwrap_or_else(|| SYSTEM_NAME.to_string()),
            dataset: dataset_label(&dataset),
            format: if format == "xlsx" { "Excel".to_string() } else { "CSV".to_string() },
            rows,
            detail: params_label(&params),
        })
        .collect())
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoginLogItem {
    pub time: String,
    /// Tên đăng nhập nếu tài khoản có thật; rỗng nếu tên được gõ không tồn tại
    /// (không hiện để tránh lộ mật khẩu bị gõ nhầm vào ô tên).
    pub account: String,
    pub full_name: String,
    pub ip: String,
    pub success: bool,
}

/// Mở khóa đăng nhập tạm thời (xóa các lần sai gần đây). Chỉ Admin.
#[server]
pub async fn unlock_account_login(user_id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::admin;
    use crate::server::auth::users::UserError;
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_user_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match admin::unlock_login(db::pool(), me.id, id).await {
        Ok(username) => Ok(MutationResult {
            ok: true,
            message: format!("Đã mở khóa đăng nhập cho {username}"),
            code: String::new(),
        }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// 100 lần thử đăng nhập gần nhất. Chỉ Admin.
#[server]
pub async fn list_login_log() -> Result<Vec<LoginLogItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::db;

    require_admin().await?;
    type Row = (String, Option<String>, Option<String>, String, bool);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT to_char(a.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI:SS'), \
                u.username, u.full_name, a.ip, a.success \
         FROM login_attempts a LEFT JOIN LATERAL (SELECT COALESCE(deleted_username, username) AS username, full_name FROM users \
                             WHERE username = a.username OR deleted_username = a.username \
                             ORDER BY deleted_at NULLS FIRST, deleted_at DESC LIMIT 1) u ON TRUE \
         ORDER BY a.created_at DESC, a.id DESC LIMIT 100",
    )
    .fetch_all(db::pool())
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(|(time, account, full_name, ip, success)| LoginLogItem {
            time,
            account: account.unwrap_or_default(),
            full_name: full_name.unwrap_or_default(),
            ip,
            success,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_cover_every_known_value() {
        for role in ROLES {
            assert_ne!(role_label(role), "Không rõ", "{role}");
        }
        for (key, label) in AUDIT_ENTITY_FILTERS {
            let types = audit_entity_types(key);
            assert!(!types.is_empty(), "{key}");
            for t in types {
                assert_ne!(entity_label(t), "Khác", "{t}");
            }
            assert_eq!(entity_label(types[0]), label, "{key}");
        }
        assert_eq!(entity_label("department"), "Bộ phận");
        assert_eq!(entity_label("facility_repair_settings"), "Sửa chữa");
        assert_eq!(entity_label("annual_plan"), "Kế hoạch năm");
        assert_eq!(entity_label("import_log"), "Nhập dữ liệu");
        assert_eq!(audit_entity_types("repair").len(), 3);
        for action in AUDIT_ACTIONS {
            assert_ne!(action_label(action), "Khác", "{action}");
        }
        assert_eq!(role_label("ADMIN"), "Admin");
        assert_eq!(role_label("lạ"), "Không rõ");
    }

    #[test]
    fn badges_differ_by_role_and_action() {
        assert_ne!(role_badge_class("ADMIN"), role_badge_class("EDITOR"));
        assert_ne!(role_badge_class("EDITOR"), role_badge_class("VIEWER"));
        assert_ne!(action_badge_class("CREATE"), action_badge_class("DELETE"));
    }

    #[test]
    fn audit_page_count() {
        let page = AuditPage { items: vec![], total: 120, page: 1, page_size: 50, facets: AuditFacets::default() };
        assert_eq!(page.total_pages(), 3);
        let empty = AuditPage { items: vec![], total: 0, page: 1, page_size: 50, facets: AuditFacets::default() };
        assert_eq!(empty.total_pages(), 1);
    }

    #[test]
    fn failure_results_carry_no_password() {
        let r = AccountResult::failure("lỗi");
        assert!(!r.ok);
            }

    #[cfg(feature = "ssr")]
    #[test]
    fn audit_filter_is_validated() {
        let ok = parse_audit_filter(&AuditFilter {
            entity: "account".into(),
            action: "UPDATE".into(),
            from: "2026-10-01".into(),
            to: "2026-10-31".into(),
            user_id: "SYSTEM".into(),
            ..Default::default()
        });
        assert!(ok.is_ok());

        let bad = |f: AuditFilter| parse_audit_filter(&f).is_err();
        assert!(bad(AuditFilter { entity: "bang_la".into(), ..Default::default() }));
        assert!(bad(AuditFilter { entity: "annual_plan".into(), ..Default::default() }));
        assert!(bad(AuditFilter { action: "XOA_HET".into(), ..Default::default() }));
        assert!(bad(AuditFilter { from: "01/10/2026".into(), ..Default::default() }));
        assert!(bad(AuditFilter { user_id: "không-phải-uuid".into(), ..Default::default() }));
        // Ngày bắt đầu sau ngày kết thúc
        assert!(bad(AuditFilter {
            from: "2026-11-01".into(),
            to: "2026-10-01".into(),
            ..Default::default()
        }));
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn long_json_is_clipped() {
        assert_eq!(clip("ngắn".to_string()), "ngắn");
        let clipped = clip("x".repeat(3000));
        assert_eq!(clipped.chars().count(), 1501);
        assert!(clipped.ends_with('…'));
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn detail_lines_lists_changed_keys() {
        use serde_json::json;
        let b = json!({"code":"A1","location":"Tầng 3","name":"X"});
        let a = json!({"code":"A1","location":"Tầng 4","name":"X"});
        let (bt, at) = detail_lines(Some(&b), Some(&a), "UPDATE");
        assert_eq!(bt, "code: A1\nlocation: Tầng 3");
        assert_eq!(at, "code: A1\nlocation: Tầng 4");
        let (bt, at) = detail_lines(None, Some(&json!({"name":"X","note":null})), "CREATE");
        assert_eq!(bt, "");
        assert_eq!(at, "name: X\nnote: —");
    }
}

/// Conditional filters of the audit log on a real PostgreSQL (TASK-214). Fake data only.
/// Skipped (passes) without TEST_DATABASE_URL. It DROPS and recreates schema `public`: throwaway database only,
/// run with `--test-threads=1`.
#[cfg(all(test, feature = "ssr"))]
mod facet_tests {
    use super::*;
    use sqlx::postgres::PgPoolOptions;
    use sqlx::types::Uuid;
    use sqlx::PgPool;

    async fn fresh_pool() -> Option<PgPool> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return None;
        };
        let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("connect test database");
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        crate::server::db::run_migrations(&pool).await.expect("run migrations");
        Some(pool)
    }

    async fn mk_user(pool: &PgPool, name: &str) -> Uuid {
        sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $2, 'x', 'EDITOR') RETURNING id")
            .bind(name)
            .bind(format!("Tên {name}"))
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn log(pool: &PgPool, user: Option<Uuid>, entity: &str, action: &str, at: &str) {
        sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary, created_at) VALUES ($1, $2, $3, 'x', $4::timestamptz)")
            .bind(user)
            .bind(entity)
            .bind(action)
            .bind(at)
            .execute(pool)
            .await
            .unwrap();
    }

    fn parsed(f: AuditFilter) -> ParsedAudit {
        parse_audit_filter(&f).unwrap()
    }

    fn ids(f: &AuditFacets) -> Vec<String> {
        f.users.iter().map(|u| u.id.clone()).collect()
    }

    #[tokio::test]
    async fn tc02_boxes_follow_the_other_filters() {
        let Some(pool) = fresh_pool().await else { return };
        let (u1, u2) = (mk_user(&pool, "nguoi1").await, mk_user(&pool, "nguoi2").await);
        log(&pool, Some(u1), "equipment", "UPDATE", "2026-12-10 03:00+00").await;
        log(&pool, Some(u2), "user", "CREATE", "2026-12-11 03:00+00").await;
        log(&pool, None, "sheet_source", "IMPORT", "2026-12-12 03:00+00").await;
        log(&pool, Some(u2), "facility_repair", "DELETE", "2026-11-01 03:00+00").await;

        // No filter: everything that has rows (AC: unused entities such as "event" are gone)
        let f = audit_facets(&pool, &parsed(AuditFilter::default())).await.unwrap();
        assert_eq!(f.entities, ["equipment", "account", "sheet_source", "repair"]);
        assert_eq!(f.actions, ["CREATE", "UPDATE", "DELETE", "IMPORT"]);
        assert_eq!(f.users.len(), 2);
        assert!(f.has_system);

        // AC-05: entity = equipment narrows actor + action, the entity box keeps every entity with rows
        let f = audit_facets(&pool, &parsed(AuditFilter { entity: "equipment".into(), ..Default::default() }))
            .await
            .unwrap();
        assert_eq!(ids(&f), [u1.to_string()]);
        assert_eq!(f.actions, ["UPDATE"]);
        assert_eq!(f.entities, ["equipment", "account", "sheet_source", "repair"]);
        assert!(!f.has_system);

        // The other direction: actor u2 -> entities user + repair, actions CREATE + DELETE
        let f = audit_facets(&pool, &parsed(AuditFilter { user_id: u2.to_string(), ..Default::default() }))
            .await
            .unwrap();
        assert_eq!(f.entities, ["account", "repair"]);
        assert_eq!(f.actions, ["CREATE", "DELETE"]);
        assert_eq!(ids(&f).len(), 2, "the actor box does not filter itself");

        // AC-06: date range 10-12/12 drops the November row (the repair entity, the DELETE action)
        let range = AuditFilter { from: "2026-12-10".into(), to: "2026-12-12".into(), ..Default::default() };
        let f = audit_facets(&pool, &parsed(range)).await.unwrap();
        assert_eq!(f.entities, ["equipment", "account", "sheet_source"]);
        assert_eq!(f.actions, ["CREATE", "UPDATE", "IMPORT"]);

        // AC-07: "Hệ thống" only while a system row passes the other filters
        let f = audit_facets(&pool, &parsed(AuditFilter { action: "UPDATE".into(), ..Default::default() })).await.unwrap();
        assert!(!f.has_system);
        let f = audit_facets(&pool, &parsed(AuditFilter { action: "IMPORT".into(), ..Default::default() })).await.unwrap();
        assert!(f.has_system);
    }

    #[tokio::test]
    async fn tc02_chosen_value_stays_listed() {
        let Some(pool) = fresh_pool().await else { return };
        let (u1, u2) = (mk_user(&pool, "nguoi1").await, mk_user(&pool, "nguoi2").await);
        log(&pool, Some(u1), "equipment", "UPDATE", "2026-12-10 03:00+00").await;
        log(&pool, Some(u2), "user", "CREATE", "2026-12-11 03:00+00").await;
        // u2 chosen together with entity = equipment: no row, but u2 / equipment / UPDATE stay in their boxes
        let f = audit_facets(
            &pool,
            &parsed(AuditFilter { user_id: u2.to_string(), entity: "equipment".into(), action: "DELETE".into(), ..Default::default() }),
        )
        .await
        .unwrap();
        assert!(ids(&f).contains(&u2.to_string()));
        assert!(f.entities.contains(&"equipment".to_string()));
        assert_eq!(f.actions, ["DELETE"]);
        // System chosen while no system row exists
        let f = audit_facets(&pool, &parsed(AuditFilter { user_id: "SYSTEM".into(), ..Default::default() })).await.unwrap();
        assert!(f.has_system);
    }

    #[tokio::test]
    async fn tc03_lists_unchanged_without_skip() {
        let Some(pool) = fresh_pool().await else { return };
        let u1 = mk_user(&pool, "nguoi1").await;
        log(&pool, Some(u1), "equipment", "UPDATE", "2026-12-10 03:00+00").await;
        log(&pool, None, "equipment", "IMPORT", "2026-12-10 04:00+00").await;
        let p = parsed(AuditFilter { entity: "equipment".into(), action: "UPDATE".into(), ..Default::default() });
        let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT count(*) FROM maintenance_history h");
        push_audit_filters(&mut qb, &p, None);
        let n: i64 = qb.build_query_scalar().fetch_one(&pool).await.unwrap();
        assert_eq!(n, 1, "the row query still applies all three boxes");
    }
}
