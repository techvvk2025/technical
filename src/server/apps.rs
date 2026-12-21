//! Hub ứng dụng, phía server: đọc/ghi `app_settings`, quyết định ai được vào app nào, và lớp chặn
//! (middleware) cho trang + hàm server của app đang tắt.
//!
//! Tính độc lập: mỗi app có đúng một dòng cài đặt và một nhóm đường dẫn riêng. Tắt app A chỉ đổi dòng của A,
//! và lớp chặn chỉ xét đường dẫn thuộc A, nên B, C... không bị chạm tới. Phần lõi (đăng nhập, hub, Cài đặt) không có
//! trong danh mục nên không bao giờ bị chặn.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::apps::{self, FeatureDef, APPS, FEATURES, ROLES};
use crate::server::auth::{http, session};
use crate::server::db;

/// Cache ngắn để mỗi yêu cầu không phải hỏi database. Đổi cài đặt sẽ xóa cache ngay trên tiến trình này.
const CACHE_TTL: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub enabled: bool,
    pub allowed_roles: Vec<String>,
}

impl Setting {
    fn default_for(def: &apps::AppDef) -> Self {
        Setting { enabled: true, allowed_roles: def.default_roles.iter().map(|r| r.to_string()).collect() }
    }

    fn default_for_feature(def: &FeatureDef) -> Self {
        Setting { enabled: true, allowed_roles: def.initial_roles().iter().map(|r| r.to_string()).collect() }
    }

    /// Mọi vai trò đều được dùng (khi đó khỏi cần tra phiên đăng nhập để biết vai trò).
    fn open_to_all(&self) -> bool {
        self.open_from("VIEWER")
    }

    /// Mọi vai trò từ `min` trở lên đều được dùng. Với tính năng, vai trò thấp hơn `min` đã bị chính hàm server
    /// chặn nên không cần tra phiên đăng nhập chỉ để chặn thêm lần nữa.
    fn open_from(&self, min: &str) -> bool {
        apps::roles_at_least(min).iter().all(|r| self.allowed_roles.iter().any(|a| a == r))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Access {
    Allowed,
    /// Đang tắt: mọi người bị chặn, trừ quản trị viên (quản trị viên vẫn xem và dùng được).
    Disabled,
    /// App đang bật nhưng vai trò này không được dùng.
    Forbidden,
}

/// Quyết định truy cập. Admin luôn được vào, kể cả khi mục đang tắt (công tắc chỉ dành cho người khác).
/// `role = None` (chưa biết người dùng) chỉ bị chặn khi mục tắt; việc bắt đăng nhập do lớp đăng nhập và các
/// hàm `require_*` lo.
pub fn decide(setting: &Setting, role: Option<&str>) -> Access {
    if role == Some("ADMIN") {
        return Access::Allowed;
    }
    if !setting.enabled {
        return Access::Disabled;
    }
    match role {
        None => Access::Allowed,
        Some(r) if setting.allowed_roles.iter().any(|a| a == r) => Access::Allowed,
        Some(_) => Access::Forbidden,
    }
}

type SettingsMap = HashMap<String, Setting>;

/// Cài đặt của mọi app và mọi tính năng, đọc cùng lúc để dùng chung một cache.
#[derive(Clone, Default)]
pub struct Snapshot {
    pub apps: SettingsMap,
    pub features: SettingsMap,
    /// Tính năng chỉ dành cho một số bộ phận: khóa tính năng -> các bộ phận được dùng. Tính năng không có mặt = mọi bộ phận. Người chưa có bộ phận không dùng được tính năng có mặt ở đây.
    pub departments: HashMap<String, Vec<Uuid>>,
    /// Ngoại lệ theo người: khóa tính năng -> (người dùng -> true = luôn hiện, false = luôn ẩn).
    pub overrides: HashMap<String, HashMap<Uuid, bool>>,
}

static CACHE: RwLock<Option<(Instant, Snapshot)>> = RwLock::new(None);

pub(crate) fn invalidate() {
    if let Ok(mut c) = CACHE.write() {
        *c = None;
    }
}

/// Cài đặt của mọi app và tính năng trong danh mục (mục chưa có dòng trong database dùng mặc định).
pub async fn snapshot(pool: &PgPool) -> Result<Snapshot, sqlx::Error> {
    if let Ok(c) = CACHE.read() {
        if let Some((at, snap)) = c.as_ref() {
            if at.elapsed() < CACHE_TTL {
                return Ok(snap.clone());
            }
        }
    }
    let app_rows: Vec<(String, bool, Vec<String>)> =
        sqlx::query_as("SELECT app_key, enabled, allowed_roles FROM app_settings").fetch_all(pool).await?;
    let feature_rows: Vec<(String, bool, Vec<String>)> =
        sqlx::query_as("SELECT feature_key, enabled, allowed_roles FROM feature_settings").fetch_all(pool).await?;
    let department_rows: Vec<(String, Vec<Uuid>)> = sqlx::query_as(
        "SELECT feature_key, allowed_departments FROM feature_settings WHERE allowed_departments IS NOT NULL",
    )
    .fetch_all(pool)
    .await?;
    let override_rows: Vec<(String, Uuid, String)> =
        sqlx::query_as("SELECT feature_key, user_id, mode FROM feature_user_overrides").fetch_all(pool).await?;
    let snap = build_snapshot(app_rows, feature_rows, department_rows, override_rows);
    if let Ok(mut c) = CACHE.write() {
        *c = Some((Instant::now(), snap.clone()));
    }
    Ok(snap)
}

/// Builds the snapshot from the stored rows (pure, unit tested). Rows of keys outside the catalogue are ignored.
/// Keys in `UNMANAGED_APPS` / `UNMANAGED_FEATURES` (no row in "Cài đặt ứng dụng") keep the code defaults: their stored
/// switch, roles and per-person exceptions are ignored so nobody is locked by a value no screen can change. Their
/// department limits are still read (the app row can set and clear them).
fn build_snapshot(
    app_rows: Vec<(String, bool, Vec<String>)>,
    feature_rows: Vec<(String, bool, Vec<String>)>,
    department_rows: Vec<(String, Vec<Uuid>)>,
    override_rows: Vec<(String, Uuid, String)>,
) -> Snapshot {
    let mut snap = Snapshot {
        apps: APPS.iter().map(|a| (a.key.to_string(), Setting::default_for(a))).collect(),
        features: FEATURES.iter().map(|f| (f.key.to_string(), Setting::default_for_feature(f))).collect(),
        ..Snapshot::default()
    };
    for (key, ids) in department_rows {
        if snap.features.contains_key(&key) {
            snap.departments.insert(key, ids);
        }
    }
    for (key, user_id, mode) in override_rows {
        if snap.features.contains_key(&key) && !apps::UNMANAGED_FEATURES.contains(&key.as_str()) {
            snap.overrides.entry(key).or_default().insert(user_id, mode == "SHOW");
        }
    }
    for (key, enabled, allowed_roles) in app_rows {
        if snap.apps.contains_key(&key) && !apps::UNMANAGED_APPS.contains(&key.as_str()) {
            snap.apps.insert(key, Setting { enabled, allowed_roles });
        }
    }
    for (key, enabled, allowed_roles) in feature_rows {
        if snap.features.contains_key(&key) && !apps::UNMANAGED_FEATURES.contains(&key.as_str()) {
            snap.features.insert(key, Setting { enabled, allowed_roles });
        }
    }
    snap
}

/// Người đang được xét quyền.
#[derive(Clone, Copy, Debug)]
pub struct Who<'a> {
    pub id: Uuid,
    pub role: &'a str,
    pub department: Option<Uuid>,
}

impl<'a> Who<'a> {
    pub fn of(user: &'a crate::server::auth::users::AuthUser) -> Self {
        Who { id: user.id, role: user.role.as_str(), department: user.department_id }
    }
}

/// Kết quả xét quyền một tính năng của một người.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Verdict {
    Allowed,
    /// `feature` = bị chặn ở mức tính năng (không phải cả app).
    Blocked { why: Access, feature: bool },
}

/// Luật quyền (mọi nơi dùng chung đúng một hàm này: lớp chặn, menu, màn "xem thử"):
/// 1. Admin luôn được dùng.
/// 2. App hoặc tính năng đang TẮT: chặn mọi người khác (kể cả khi có ngoại lệ "luôn hiện").
/// 3. Ngoại lệ "luôn ẩn": chặn. Ngoại lệ "luôn hiện": được dùng, bất kể vai trò và bộ phận.
/// 4. Không có ngoại lệ: phải đúng vai trò của app, đúng vai trò của tính năng, VÀ (nếu tính năng giới hạn bộ phận)
///    thuộc một bộ phận được phép — người chưa có bộ phận bị chặn (QT15).
/// Quyền tối thiểu trong code (`min_role`) vẫn do từng hàm server tự kiểm tra, ngoại lệ không vượt qua được mức đó.
pub fn evaluate(snap: &Snapshot, app_key: &str, feature: Option<&FeatureDef>, who: Option<&Who>) -> Verdict {
    let role = who.map(|w| w.role);
    if role == Some("ADMIN") {
        return Verdict::Allowed;
    }
    let Some(app_setting) = snap.apps.get(app_key) else { return Verdict::Allowed };
    let exception = feature.zip(who).and_then(|(f, w)| snap.overrides.get(f.key)?.get(&w.id).copied());
    match decide(app_setting, role) {
        Access::Allowed => {}
        Access::Forbidden if exception == Some(true) => {}
        why => return Verdict::Blocked { why, feature: false },
    }
    let Some(def) = feature else { return Verdict::Allowed };
    let Some(setting) = snap.features.get(def.key) else { return Verdict::Allowed };
    if exception == Some(false) {
        return Verdict::Blocked { why: Access::Forbidden, feature: true };
    }
    match decide(setting, role) {
        Access::Allowed => {}
        Access::Forbidden if exception == Some(true) => return Verdict::Allowed,
        why => return Verdict::Blocked { why, feature: true },
    }
    if exception != Some(true) {
        if let (Some(w), Some(allowed)) = (who, snap.departments.get(def.key)) {
            // QT15: no department, or a department outside the list => blocked.
            if !w.department.is_some_and(|d| allowed.contains(&d)) {
                return Verdict::Blocked { why: Access::Forbidden, feature: true };
            }
        }
    }
    Verdict::Allowed
}

/// Tính năng mà ngoại lệ "Luôn hiện" được vượt mức Người quản trị trong code (`min_role = EDITOR`), để Người theo dõi
/// có ngoại lệ dùng được. Người dùng chọn 20/12/2026 (read.md L019, cách c): chỉ "Thêm lần bảo trì", không mở Xóa.
/// Không bao giờ vượt mức Admin; muốn thêm tính năng vào đây phải được người dùng duyệt.
pub const EXCEPTION_ABOVE_ROLE: [&str; 1] = ["maintenance.history_add"];

/// Người dưới mức Người quản trị được dùng `feature_key` chỉ khi: tính năng nằm trong `EXCEPTION_ABOVE_ROLE`, có
/// `min_role = EDITOR`, người này có ngoại lệ "Luôn hiện" và luật chung `evaluate` cho phép (app, tính năng đang bật).
pub fn exception_above_role(snap: &Snapshot, feature_key: &str, who: &Who) -> bool {
    let Some(def) = apps::find_feature(feature_key) else { return false };
    EXCEPTION_ABOVE_ROLE.contains(&feature_key)
        && def.min_role == "EDITOR"
        && snap.overrides.get(feature_key).and_then(|m| m.get(&who.id)) == Some(&true)
        && evaluate(snap, def.app(), Some(def), Some(who)) == Verdict::Allowed
}

/// Khóa các tính năng một người được dùng (xem `evaluate`).
pub fn allowed_feature_keys(snap: &Snapshot, who: &Who) -> Vec<String> {
    FEATURES
        .iter()
        .filter(|f| evaluate(snap, f.app(), Some(f), Some(who)) == Verdict::Allowed)
        .map(|f| f.key.to_string())
        .collect()
}

/// App hiện trên launcher: app đang bật và đúng vai trò, hoặc người này có ngoại lệ "luôn hiện" cho một tính năng của app.
pub fn app_visible(snap: &Snapshot, app_key: &str, who: &Who) -> bool {
    let Some(setting) = snap.apps.get(app_key) else { return false };
    if decide(setting, Some(who.role)) == Access::Allowed {
        return true;
    }
    setting.enabled
        && apps::features_of(app_key).any(|f| {
            snap.overrides.get(f.key).and_then(|m| m.get(&who.id)) == Some(&true)
                && evaluate(snap, app_key, Some(f), Some(who)) == Verdict::Allowed
        })
}

/// Cài đặt của mọi app trong danh mục.
pub async fn settings(pool: &PgPool) -> Result<SettingsMap, sqlx::Error> {
    Ok(snapshot(pool).await?.apps)
}

/// Cài đặt của mọi tính năng trong danh mục.
pub async fn feature_settings(pool: &PgPool) -> Result<SettingsMap, sqlx::Error> {
    Ok(snapshot(pool).await?.features)
}

/// Thêm dòng cài đặt mặc định cho app mới trong danh mục. Không đụng tới dòng đã có.
pub async fn ensure_defaults(pool: &PgPool) -> Result<(), sqlx::Error> {
    for a in APPS {
        let roles: Vec<String> = a.default_roles.iter().map(|r| r.to_string()).collect();
        sqlx::query("INSERT INTO app_settings (app_key, allowed_roles) VALUES ($1, $2) ON CONFLICT (app_key) DO NOTHING")
            .bind(a.key)
            .bind(&roles)
            .execute(pool)
            .await?;
    }
    for f in FEATURES {
        let roles: Vec<String> = f.initial_roles().iter().map(|r| r.to_string()).collect();
        sqlx::query(
            "INSERT INTO feature_settings (feature_key, allowed_roles) VALUES ($1, $2) ON CONFLICT (feature_key) DO NOTHING",
        )
        .bind(f.key)
        .bind(&roles)
        .execute(pool)
        .await?;
    }
    invalidate();
    Ok(())
}

#[derive(Debug)]
pub enum AppError {
    /// Thông báo cho người dùng (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Db(e)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Invalid(m) => f.write_str(m),
            AppError::Db(e) => write!(f, "{e}"),
        }
    }
}

/// Làm sạch danh sách vai trò: chỉ nhận vai trò hợp lệ, bỏ trùng, giữ thứ tự chuẩn. Vai trò lạ là lỗi.
pub fn clean_roles(input: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for r in input {
        let r = r.trim().to_uppercase();
        if !ROLES.contains(&r.as_str()) {
            return Err(format!("Vai trò không hợp lệ: {r}"));
        }
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out.sort_by_key(|r| ROLES.iter().position(|x| x == r));
    Ok(out)
}

async fn current(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, def: &apps::AppDef) -> Result<Setting, sqlx::Error> {
    let row: Option<(bool, Vec<String>)> =
        sqlx::query_as("SELECT enabled, allowed_roles FROM app_settings WHERE app_key = $1 FOR UPDATE")
            .bind(def.key)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(match row {
        Some((enabled, allowed_roles)) => Setting { enabled, allowed_roles },
        None => Setting::default_for(def),
    })
}

async fn save(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    def: &apps::AppDef,
    before: &Setting,
    after: &Setting,
    summary: String,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO app_settings (app_key, enabled, allowed_roles, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (app_key) DO UPDATE SET enabled = EXCLUDED.enabled, allowed_roles = EXCLUDED.allowed_roles, \
             updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(def.key)
    .bind(after.enabled)
    .bind(&after.allowed_roles)
    .bind(actor)
    .execute(&mut **tx)
    .await?;
    let view = |s: &Setting| json!({ "app": def.key, "enabled": s.enabled, "allowed_roles": s.allowed_roles });
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', $2, $3, $4)",
    )
    .bind(actor)
    .bind(summary)
    .bind(view(before))
    .bind(view(after))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Bật/tắt một app. Chỉ đổi đúng dòng của app đó. Trả về tên app.
pub async fn set_enabled(pool: &PgPool, actor: Uuid, key: &str, enabled: bool) -> Result<&'static str, AppError> {
    let def = apps::find(key).ok_or_else(|| AppError::Invalid("Không có ứng dụng này".into()))?;
    let mut tx = pool.begin().await?;
    let before = current(&mut tx, def).await?;
    if before.enabled != enabled {
        let after = Setting { enabled, ..before.clone() };
        let verb = if enabled { "Bật" } else { "Tắt" };
        save(&mut tx, actor, def, &before, &after, format!("{verb} ứng dụng {}", def.name)).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Đặt vai trò được dùng app. Admin luôn được dùng khi app bật, nên không cần có trong danh sách.
pub async fn set_roles(pool: &PgPool, actor: Uuid, key: &str, roles: &[String]) -> Result<&'static str, AppError> {
    let def = apps::find(key).ok_or_else(|| AppError::Invalid("Không có ứng dụng này".into()))?;
    let roles = clean_roles(roles).map_err(AppError::Invalid)?;
    let mut tx = pool.begin().await?;
    let before = current(&mut tx, def).await?;
    if before.allowed_roles != roles {
        let after = Setting { allowed_roles: roles.clone(), ..before.clone() };
        let shown = if roles.is_empty() { "chỉ quản trị viên".to_string() } else { roles.join(", ") };
        save(&mut tx, actor, def, &before, &after, format!("Đổi quyền ứng dụng {}: {shown}", def.name)).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

async fn current_feature(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    def: &FeatureDef,
) -> Result<Setting, sqlx::Error> {
    let row: Option<(bool, Vec<String>)> =
        sqlx::query_as("SELECT enabled, allowed_roles FROM feature_settings WHERE feature_key = $1 FOR UPDATE")
            .bind(def.key)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(match row {
        Some((enabled, allowed_roles)) => Setting { enabled, allowed_roles },
        None => Setting::default_for_feature(def),
    })
}

async fn save_feature(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    def: &FeatureDef,
    before: &Setting,
    after: &Setting,
    summary: String,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO feature_settings (feature_key, enabled, allowed_roles, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (feature_key) DO UPDATE SET enabled = EXCLUDED.enabled, allowed_roles = EXCLUDED.allowed_roles, \
             updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(def.key)
    .bind(after.enabled)
    .bind(&after.allowed_roles)
    .bind(actor)
    .execute(&mut **tx)
    .await?;
    let view = |s: &Setting| json!({ "feature": def.key, "enabled": s.enabled, "allowed_roles": s.allowed_roles });
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', $2, $3, $4)",
    )
    .bind(actor)
    .bind(summary)
    .bind(view(before))
    .bind(view(after))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn find_feature(key: &str) -> Result<&'static FeatureDef, AppError> {
    apps::find_feature(key).ok_or_else(|| AppError::Invalid("Không có tính năng này".into()))
}

fn feature_label(def: &FeatureDef) -> String {
    let app = apps::find(def.app()).map(|a| a.name).unwrap_or(def.app());
    format!("{app} › {}", def.name)
}

/// Bật/tắt một tính năng. Chỉ đổi đúng dòng của tính năng đó. Trả về tên tính năng.
pub async fn set_feature_enabled(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    enabled: bool,
) -> Result<&'static str, AppError> {
    let def = find_feature(key)?;
    let mut tx = pool.begin().await?;
    let before = current_feature(&mut tx, def).await?;
    if before.enabled != enabled {
        let after = Setting { enabled, ..before.clone() };
        let verb = if enabled { "Bật" } else { "Tắt" };
        save_feature(&mut tx, actor, def, &before, &after, format!("{verb} tính năng {}", feature_label(def))).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Làm sạch vai trò của tính năng: như `clean_roles`, và bỏ vai trò thấp hơn mức tối thiểu của tính năng
/// (công tắc chỉ thu hẹp được quyền, không mở rộng hơn những gì code cho phép).
pub fn clean_feature_roles(def: &FeatureDef, input: &[String]) -> Result<Vec<String>, String> {
    let allowed = def.default_roles();
    Ok(clean_roles(input)?.into_iter().filter(|r| allowed.contains(&r.as_str())).collect())
}

/// Đặt vai trò được dùng tính năng. Admin luôn được dùng khi tính năng bật.
pub async fn set_feature_roles(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    roles: &[String],
) -> Result<&'static str, AppError> {
    let def = find_feature(key)?;
    let roles = clean_feature_roles(def, roles).map_err(AppError::Invalid)?;
    let mut tx = pool.begin().await?;
    let before = current_feature(&mut tx, def).await?;
    if before.allowed_roles != roles {
        let after = Setting { allowed_roles: roles.clone(), ..before.clone() };
        let shown = if roles.is_empty() { "chỉ quản trị viên".to_string() } else { roles.join(", ") };
        save_feature(&mut tx, actor, def, &before, &after, format!("Đổi quyền tính năng {}: {shown}", feature_label(def)))
            .await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Phản hồi khi bị chặn. `feature` là tính năng bị chặn (nếu chặn ở mức tính năng, không phải cả app).
fn blocked(path: &str, key: &str, feature: Option<&FeatureDef>, why: Access) -> Response {
    let app_name = apps::find(key).map(|a| a.name).unwrap_or(key);
    let reason = if why == Access::Disabled { "off" } else { "role" };
    let what = match feature {
        Some(f) => format!("Tính năng \"{}\" của {app_name}", f.name),
        None => format!("Ứng dụng \"{app_name}\""),
    };
    if path.starts_with("/api/") {
        let message = if why == Access::Disabled {
            format!("{what} đang tắt.")
        } else {
            format!("Bạn không có quyền dùng: {what}.")
        };
        return (StatusCode::FORBIDDEN, message).into_response();
    }
    let mut to = format!("/apps?app={key}&why={reason}");
    if let Some(f) = feature {
        to.push_str("&feature=");
        to.push_str(f.key);
    }
    Redirect::to(&to).into_response()
}

/// Chặn trang và hàm server của app (hoặc tính năng) đang tắt hoặc vai trò không được dùng.
/// Đặt bên trong lớp đăng nhập. Xét app trước, rồi mới xét tính năng.
pub async fn guard(mut request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let Some(key) = apps::app_for_path(&path) else {
        return next.run(request).await;
    };
    let feature = apps::feature_for_path(&path).and_then(apps::find_feature);
    let pool = db::pool();
    let snap = match snapshot(pool).await {
        Ok(m) => m,
        Err(e) => {
            // Không đọc được cài đặt thì cho qua: các hàm phía sau cũng cần database và sẽ tự báo lỗi.
            eprintln!("Lỗi đọc cài đặt ứng dụng: {e}");
            return next.run(request).await;
        }
    };
    let Some(app_setting) = snap.apps.get(key) else {
        return next.run(request).await;
    };
    let feature_setting = feature.and_then(|f| snap.features.get(f.key));
    // Chỉ tra phiên đăng nhập khi thật sự cần biết người dùng: mục đang tắt (quản trị viên vẫn được vào), chưa mở cho
    // mọi vai trò, hoặc tính năng có giới hạn bộ phận / có ngoại lệ theo người.
    let scoped = feature.is_some_and(|f| {
        snap.departments.contains_key(f.key) || snap.overrides.get(f.key).is_some_and(|m| !m.is_empty())
    });
    let needs_user = scoped
        || !app_setting.enabled
        || !app_setting.open_to_all()
        || feature.zip(feature_setting).is_some_and(|(f, s)| !s.enabled || !s.open_from(f.min_role));
    let user = if needs_user {
        if let Some(session::RequestUser(u)) = request.extensions().get::<session::RequestUser>() {
            // Lớp đăng nhập đã tra phiên cho yêu cầu này rồi: dùng lại, khỏi tra thêm một vòng database
            Some(u.clone())
        } else {
            match http::session_token(request.headers()) {
                Some(token) => match session::lookup(pool, &token).await {
                    Ok(user) => {
                        if let Some(u) = &user {
                            request.extensions_mut().insert(session::RequestUser(u.clone()));
                        }
                        user
                    }
                    Err(e) => {
                        eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                        None
                    }
                },
                None => None,
            }
        }
    } else {
        None
    };
    let who = user.as_ref().map(Who::of);
    if let Verdict::Blocked { why, feature: at_feature } = evaluate(&snap, key, feature, who.as_ref()) {
        return blocked(&path, key, if at_feature { feature } else { None }, why);
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(enabled: bool, roles: &[&str]) -> Setting {
        Setting { enabled, allowed_roles: roles.iter().map(|r| r.to_string()).collect() }
    }

    /// Cài đặt mặc định của mọi app và tính năng (đúng như khi database chưa có dòng nào).
    fn default_snapshot() -> Snapshot {
        Snapshot {
            apps: APPS.iter().map(|a| (a.key.to_string(), Setting::default_for(a))).collect(),
            features: FEATURES.iter().map(|f| (f.key.to_string(), Setting::default_for_feature(f))).collect(),
            ..Snapshot::default()
        }
    }

    fn keys(snap: &Snapshot, role: &str) -> Vec<String> {
        allowed_feature_keys(snap, &Who { id: Uuid::nil(), role, department: None })
    }

    fn can(snap: &Snapshot, who: &Who, feature: &str) -> bool {
        let def = apps::find_feature(feature).unwrap();
        evaluate(snap, def.app(), Some(def), Some(who)) == Verdict::Allowed
    }

    #[test]
    fn exception_above_role_only_for_history_add() {
        let viewer = Who { id: Uuid::from_u128(30), role: "VIEWER", department: None };
        let other = Who { id: Uuid::from_u128(31), role: "VIEWER", department: None };
        let mut snap = default_snapshot();
        assert!(!exception_above_role(&snap, "maintenance.history_add", &viewer), "chưa có ngoại lệ thì không được");
        for key in ["maintenance.history_add", "maintenance.history_delete"] {
            snap.overrides.entry(key.into()).or_default().insert(viewer.id, true);
        }
        assert!(exception_above_role(&snap, "maintenance.history_add", &viewer), "có Luôn hiện thì được Thêm");
        assert!(!exception_above_role(&snap, "maintenance.history_delete", &viewer), "Xóa không mở bằng ngoại lệ");
        assert!(!exception_above_role(&snap, "maintenance.history_add", &other), "người khác không có ngoại lệ");
        snap.overrides.get_mut("maintenance.history_add").unwrap().insert(viewer.id, false);
        assert!(!exception_above_role(&snap, "maintenance.history_add", &viewer), "Luôn ẩn thì không được");
        snap.overrides.get_mut("maintenance.history_add").unwrap().insert(viewer.id, true);
        snap.features.insert("maintenance.history_add".into(), setting(false, &["ADMIN", "EDITOR"]));
        assert!(!exception_above_role(&snap, "maintenance.history_add", &viewer), "tính năng tắt thì không được");
        snap.features.insert("maintenance.history_add".into(), setting(true, &["ADMIN", "EDITOR"]));
        snap.apps.insert("maintenance".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        assert!(!exception_above_role(&snap, "maintenance.history_add", &viewer), "app tắt thì không được");
    }

    #[test]
    fn department_and_exception_rules() {
        let (kt, bep) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let editor = |id: u128, department: Option<Uuid>| Who { id: Uuid::from_u128(id), role: "EDITOR", department };
        let viewer = |id: u128, department: Option<Uuid>| Who { id: Uuid::from_u128(id), role: "VIEWER", department };
        let f = "maintenance.repairs";
        let mut snap = default_snapshot();

        // Chưa giới hạn bộ phận: ai đúng vai trò cũng dùng được
        assert!(can(&snap, &editor(10, Some(kt)), f));
        assert!(can(&snap, &editor(11, Some(bep)), f));

        // Giới hạn cho KT: BEP và người chưa có bộ phận bị chặn (QT15); Admin luôn được
        snap.departments.insert(f.into(), vec![kt]);
        assert!(can(&snap, &editor(10, Some(kt)), f));
        assert!(!can(&snap, &editor(11, Some(bep)), f), "bộ phận không được phép phải bị chặn");
        assert!(!can(&snap, &editor(12, None), f), "người chưa có bộ phận bị chặn khi tính năng giới hạn bộ phận");
        assert!(can(&snap, &Who { id: Uuid::from_u128(16), role: "ADMIN", department: None }, f), "Admin chưa có bộ phận vẫn được");
        assert!(!allowed_feature_keys(&snap, &editor(12, None)).iter().any(|k| k == f), "menu không có tính năng đang giới hạn");
        assert!(allowed_feature_keys(&snap, &editor(10, Some(kt))).iter().any(|k| k == f));
        assert!(can(&snap, &Who { id: Uuid::from_u128(13), role: "ADMIN", department: Some(bep) }, f));
        // Đúng bộ phận nhưng sai vai trò vẫn bị chặn (cần ĐÚNG VAI TRÒ VÀ ĐÚNG BỘ PHẬN)
        snap.features.insert(f.into(), setting(true, &["ADMIN", "EDITOR"]));
        assert!(!can(&snap, &viewer(14, Some(kt)), f));
        assert!(can(&snap, &editor(10, Some(kt)), f));

        // Danh sách rỗng: không bộ phận nào dùng được, người chưa có bộ phận cũng bị chặn; Admin vẫn dùng
        snap.departments.insert(f.into(), vec![]);
        assert!(!can(&snap, &editor(10, Some(kt)), f));
        assert!(!can(&snap, &editor(12, None), f));
        assert!(can(&snap, &Who { id: Uuid::from_u128(13), role: "ADMIN", department: None }, f));

        // Ngoại lệ luôn hiện thắng cả bộ phận lẫn vai trò
        snap.overrides.entry(f.into()).or_default().insert(Uuid::from_u128(11), true);
        snap.overrides.entry(f.into()).or_default().insert(Uuid::from_u128(14), true);
        assert!(can(&snap, &editor(11, Some(bep)), f));
        assert!(can(&snap, &viewer(14, Some(kt)), f), "luôn hiện thắng vai trò của tính năng");
        snap.overrides.entry(f.into()).or_default().insert(Uuid::from_u128(12), true);
        assert!(can(&snap, &editor(12, None), f), "luôn hiện cứu cả người chưa có bộ phận");
        // Ngoại lệ luôn ẩn thắng mọi thứ khác
        snap.departments.remove(f);
        snap.features.insert(f.into(), setting(true, &["ADMIN", "EDITOR", "VIEWER"]));
        assert!(can(&snap, &editor(17, None), f), "không giới hạn bộ phận: người chưa có bộ phận đúng vai trò vẫn dùng");
        snap.overrides.entry(f.into()).or_default().insert(Uuid::from_u128(10), false);
        assert!(!can(&snap, &editor(10, Some(kt)), f));
        assert!(can(&snap, &editor(15, Some(kt)), f), "ngoại lệ chỉ áp cho đúng một người");
        // Công tắc TẮT vẫn chặn kể cả khi có ngoại lệ luôn hiện
        snap.features.insert(f.into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        assert!(!can(&snap, &editor(11, Some(bep)), f));
        snap.features.insert(f.into(), setting(true, &["ADMIN", "EDITOR", "VIEWER"]));
        snap.apps.insert("maintenance".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        assert!(!can(&snap, &editor(11, Some(bep)), f), "app đang tắt vẫn chặn");
    }

    #[test]
    fn unmanaged_keys_ignore_stored_switch_roles_and_exceptions() {
        let uid = Uuid::from_u128(5);
        let rows = |k: &str| vec![(k.to_string(), false, Vec::<String>::new())];
        let snap = build_snapshot(
            rows("mail"),
            [rows("events.pdf"), rows("maintenance.import"), rows("events.week")].concat(),
            vec![("events.pdf".to_string(), vec![Uuid::from_u128(1)])],
            vec![("events.pdf".to_string(), uid, "HIDE".to_string()), ("events.week".to_string(), uid, "HIDE".to_string())],
        );
        // unmanaged: code defaults, exception dropped
        assert_eq!(snap.apps["mail"], Setting::default_for(apps::find("mail").unwrap()));
        assert_eq!(snap.features["events.pdf"], Setting::default_for_feature(apps::find_feature("events.pdf").unwrap()));
        assert!(snap.overrides.get("events.pdf").is_none());
        let viewer = Who { id: uid, role: "VIEWER", department: Some(Uuid::from_u128(1)) };
        assert!(can(&snap, &viewer, "events.pdf"), "disabled/HIDE stored on an unmanaged key no longer locks the person");
        // department limit of an unmanaged key still applies
        let other = Who { id: Uuid::from_u128(6), role: "VIEWER", department: Some(Uuid::from_u128(2)) };
        assert!(!can(&snap, &other, "events.pdf"));
        // managed keys keep their stored values
        assert!(!snap.features["events.week"].enabled);
        assert_eq!(snap.overrides["events.week"][&uid], false);
        assert!(!can(&snap, &viewer, "events.week"));
        // admin-only unmanaged keys stay admin-only by default
        assert!(!can(&snap, &viewer, "maintenance.import"));
    }

    #[test]
    fn exception_show_opens_the_app_card() {
        let mut snap = default_snapshot();
        let who = Who { id: Uuid::from_u128(7), role: "VIEWER", department: None };
        assert!(!app_visible(&snap, "mail", &who), "mail mặc định chỉ dành cho Admin");
        snap.overrides.entry("mail.scan".into()).or_default().insert(who.id, true);
        // mail.scan cần ADMIN trong code nhưng luật quyền chỉ lo phần công tắc; hàm server vẫn tự chặn
        assert!(app_visible(&snap, "mail", &who));
        snap.apps.insert("mail".into(), setting(false, &["ADMIN"]));
        assert!(!app_visible(&snap, "mail", &who), "app tắt thì không hiện");
    }

    #[test]
    fn viewer_features_follow_switches_and_roles() {
        let mut snap = default_snapshot();
        let all = keys(&snap, "ADMIN");
        assert_eq!(all.len(), FEATURES.len(), "quản trị viên luôn được dùng mọi tính năng");
        let viewer = keys(&snap, "VIEWER");
        assert!(viewer.contains(&"maintenance.overview".to_string()));
        assert!(!viewer.contains(&"events.sync".to_string()), "tính năng chỉ dành cho ADMIN không được lộ ra");

        // Tắt một tính năng: chỉ mình nó biến mất khỏi danh sách của người xem, quản trị viên vẫn thấy
        snap.features.insert("maintenance.overview".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        let viewer = keys(&snap, "VIEWER");
        assert!(!viewer.contains(&"maintenance.overview".to_string()));
        assert!(viewer.contains(&"maintenance.annual_view".to_string()));
        assert!(keys(&snap, "ADMIN").contains(&"maintenance.overview".to_string()));

        // Đổi vai trò được phép: VIEWER bị loại, EDITOR vẫn được
        snap.features.insert("maintenance.repairs".into(), setting(true, &["ADMIN", "EDITOR"]));
        assert!(!keys(&snap, "VIEWER").contains(&"maintenance.repairs".to_string()));
        assert!(keys(&snap, "EDITOR").contains(&"maintenance.repairs".to_string()));

        // Tắt cả app: mọi tính năng của app đó biến mất khỏi danh sách của người xem
        snap.apps.insert("mail".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        let viewer = keys(&snap, "VIEWER");
        assert!(viewer.iter().all(|k| !k.starts_with("mail.")));
        assert!(viewer.iter().any(|k| k.starts_with("events.")));
    }

    #[test]
    fn disabled_blocks_everyone_except_admin() {
        let s = setting(false, &["ADMIN", "EDITOR", "VIEWER"]);
        for role in [None, Some("EDITOR"), Some("VIEWER")] {
            assert_eq!(decide(&s, role), Access::Disabled, "{role:?}");
        }
        assert_eq!(decide(&s, Some("ADMIN")), Access::Allowed, "quản trị viên luôn được xem");
    }

    #[test]
    fn roles_are_checked_but_admin_always_passes_when_enabled() {
        let s = setting(true, &["EDITOR"]);
        assert_eq!(decide(&s, Some("EDITOR")), Access::Allowed);
        assert_eq!(decide(&s, Some("VIEWER")), Access::Forbidden);
        assert_eq!(decide(&s, Some("ADMIN")), Access::Allowed);
        assert_eq!(decide(&s, None), Access::Allowed, "chưa biết người dùng: để lớp đăng nhập xử lý");
        assert_eq!(decide(&setting(true, &[]), Some("ADMIN")), Access::Allowed);
    }

    #[test]
    fn open_to_all_detection() {
        assert!(setting(true, &["VIEWER", "ADMIN", "EDITOR"]).open_to_all());
        assert!(!setting(true, &["ADMIN", "EDITOR"]).open_to_all());
    }

    #[test]
    fn roles_are_cleaned() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(clean_roles(&v(&["viewer", "ADMIN", "viewer"])).unwrap(), v(&["ADMIN", "VIEWER"]));
        assert_eq!(clean_roles(&[]).unwrap(), Vec::<String>::new());
        assert!(clean_roles(&v(&["ROOT"])).is_err());
    }

    #[test]
    fn feature_roles_never_exceed_the_minimum() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let edit = apps::find_feature("maintenance.equipment_edit").unwrap();
        assert_eq!(clean_feature_roles(edit, &v(&["VIEWER", "EDITOR"])).unwrap(), v(&["EDITOR"]));
        let sync = apps::find_feature("maintenance.sheet_sync").unwrap();
        assert_eq!(clean_feature_roles(sync, &v(&["EDITOR", "VIEWER"])).unwrap(), Vec::<String>::new());
        assert!(clean_feature_roles(sync, &v(&["ROOT"])).is_err());
    }

    #[test]
    fn open_from_ignores_roles_below_the_minimum() {
        let s = setting(true, &["ADMIN", "EDITOR"]);
        assert!(s.open_from("EDITOR"));
        assert!(!s.open_from("VIEWER"));
        assert!(setting(true, &["ADMIN"]).open_from("ADMIN"));
    }

    #[test]
    fn default_feature_setting_follows_min_role() {
        let f = apps::find_feature("maintenance.history_edit").unwrap();
        assert_eq!(Setting::default_for_feature(f), setting(true, &["ADMIN", "EDITOR"]));
    }

    #[test]
    fn repair_add_starts_with_admin_and_editor_but_viewer_may_be_added() {
        let f = apps::find_feature("maintenance.repair_add").unwrap();
        assert_eq!(f.min_role, "VIEWER");
        assert_eq!(Setting::default_for_feature(f), setting(true, &["ADMIN", "EDITOR"]));
        assert_eq!(clean_feature_roles(f, &["VIEWER".to_string()]).unwrap(), vec!["VIEWER".to_string()]);
        let d = apps::find_feature("maintenance.repair_delete").unwrap();
        assert_eq!(clean_feature_roles(d, &["VIEWER".to_string()]).unwrap(), Vec::<String>::new());
        assert!(!EXCEPTION_ABOVE_ROLE.contains(&"maintenance.repair_add"));
    }
}
