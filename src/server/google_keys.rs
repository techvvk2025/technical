//! Google service account keys stored in the main database (TASK-215).
//!
//! Many keys, exactly one marked Default, each app may pick a key (no pick = Default key).
//! The key material (`key_json`) is a SECRET: it is only read here, kept in an in-memory cache,
//! and never returned to a browser, logged, or written to the change log.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, RwLock};
use std::time::{Duration, Instant};

use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, Transaction};

use crate::server::sheets::{request_token, SheetError, TokenFail};

pub const DEFAULT_TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
/// A key file larger than this is not a service account key (real ones are ~2.3 KB).
pub const MAX_KEY_BYTES: usize = 64 * 1024;
const READONLY_SCOPE: &str = "https://www.googleapis.com/auth/spreadsheets.readonly";
/// Max one "connected" write per key per this long (errors are always written).
const OK_WRITE_EVERY: Duration = Duration::from_secs(300);

// ---------------------------------------------------------------------------
// Apps
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GoogleApp {
    Maintenance,
    SuaChua,
    Events,
    HoSo,
    NangLuong,
    CommonData,
}

impl GoogleApp {
    pub const ALL: [GoogleApp; 6] = [
        GoogleApp::Maintenance,
        GoogleApp::SuaChua,
        GoogleApp::Events,
        GoogleApp::HoSo,
        GoogleApp::NangLuong,
        GoogleApp::CommonData,
    ];

    /// Stable code stored in `app_google_keys.app`.
    pub fn as_str(self) -> &'static str {
        match self {
            GoogleApp::Maintenance => "maintenance",
            GoogleApp::SuaChua => "suachua",
            GoogleApp::Events => "events",
            GoogleApp::HoSo => "hoso",
            GoogleApp::NangLuong => "nangluong",
            GoogleApp::CommonData => "common_data",
        }
    }

    pub fn parse(s: &str) -> Option<GoogleApp> {
        GoogleApp::ALL.into_iter().find(|a| a.as_str() == s.trim())
    }

    /// Name shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            GoogleApp::Maintenance => "Bảo trì",
            GoogleApp::SuaChua => "MAINTENANCE REQUIRED",
            GoogleApp::Events => "Lịch tiệc",
            GoogleApp::HoSo => "Hồ sơ",
            GoogleApp::NangLuong => "Năng Lượng",
            GoogleApp::CommonData => "Dữ liệu chung",
        }
    }

    /// App behind a Google Sheet source kind (`sheet_sources.kind`).
    pub fn from_source_kind(kind: &str) -> GoogleApp {
        match kind {
            "banquet" => GoogleApp::Events,
            crate::api::du_lieu_chung::KIND => GoogleApp::CommonData,
            k if crate::nang_luong::cot::la_nang_luong(k) => GoogleApp::NangLuong,
            _ => GoogleApp::Maintenance,
        }
    }
}

// ---------------------------------------------------------------------------
// Key JSON parsing (pure)
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq)]
pub struct ParsedKey {
    pub client_email: String,
    pub private_key: String,
    pub token_uri: String,
}

// The private key must never show up in `{:?}` output.
impl std::fmt::Debug for ParsedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParsedKey").field("client_email", &self.client_email).finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyJsonError {
    NotJson,
    NotServiceAccount,
    MissingPrivateKey,
    MissingClientEmail,
    BadPrivateKey,
    BadTokenUri,
    TooLarge,
}

impl KeyJsonError {
    pub fn message(self) -> &'static str {
        match self {
            KeyJsonError::NotJson => "Nội dung không phải JSON hợp lệ.",
            KeyJsonError::NotServiceAccount => "Đây không phải khóa Service Account (thiếu \"type\": \"service_account\").",
            KeyJsonError::MissingPrivateKey => "Khóa thiếu private_key. Có thể chưa chép hết nội dung file — chép lại toàn bộ rồi dán lại.",
            KeyJsonError::MissingClientEmail => "Khóa thiếu client_email.",
            KeyJsonError::BadPrivateKey => "private_key không đọc được (không đúng định dạng khóa RSA).",
            KeyJsonError::BadTokenUri => "token_uri không phải địa chỉ token của Google (https://oauth2.googleapis.com/token).",
            KeyJsonError::TooLarge => "Nội dung quá lớn, không phải file khóa.",
        }
    }

    /// The same reason as a lower-case fragment, for the sentence "Chưa dùng được khóa này: <reason>" shown by the
    /// reading preview (mockup `NguonDuLieu_KhoaGoogle_Dan`).
    pub fn reason(self) -> &'static str {
        match self {
            KeyJsonError::NotJson => "nội dung không phải JSON hợp lệ.",
            KeyJsonError::NotServiceAccount => "đây không phải khóa Service Account (thiếu \"type\": \"service_account\").",
            KeyJsonError::MissingPrivateKey => "thiếu phần private_key. Có thể chưa chép hết nội dung file — chép lại toàn bộ rồi dán lại.",
            KeyJsonError::MissingClientEmail => "thiếu phần client_email.",
            KeyJsonError::BadPrivateKey => "private_key không đọc được (không đúng định dạng khóa RSA).",
            KeyJsonError::BadTokenUri => "token_uri không phải địa chỉ token của Google (https://oauth2.googleapis.com/token).",
            KeyJsonError::TooLarge => "nội dung quá lớn, không phải file khóa.",
        }
    }
}

/// Only Google's token address is accepted (RV-1-01 TASK-215, QA-1-06): otherwise an Admin could make the server POST a
/// signed token request to any URL. A release build accepts exactly `DEFAULT_TOKEN_URI`.
/// A debug build (tests, local QA with a fake token server) also accepts a URL on an origin listed in
/// `GOOGLE_TOKEN_URI_ALLOW_PREFIX` (comma separated, e.g. `http://127.0.0.1:41301`): the whole origin
/// (scheme + host + port) must be equal, not a text prefix. The variable is ignored in release builds.
pub fn token_uri_allowed(uri: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(uri) else { return false };
    if url.as_str() == DEFAULT_TOKEN_URI {
        return true;
    }
    #[cfg(debug_assertions)]
    {
        if let Ok(list) = std::env::var("GOOGLE_TOKEN_URI_ALLOW_PREFIX") {
            return list.split(',').filter_map(|o| reqwest::Url::parse(o.trim()).ok()).any(|o| {
                o.scheme() == url.scheme()
                    && o.host_str() == url.host_str()
                    && o.port_or_known_default() == url.port_or_known_default()
                    && url.username().is_empty()
                    && url.password().is_none()
            });
        }
    }
    false
}

/// Structure check only (no network, no PEM check). The checks come in a fixed order so the user gets the first real problem.
pub fn parse_key_json(raw: &str) -> Result<ParsedKey, KeyJsonError> {
    if raw.len() > MAX_KEY_BYTES {
        return Err(KeyJsonError::TooLarge);
    }
    let v: serde_json::Value = serde_json::from_str(raw.trim()).map_err(|_| KeyJsonError::NotJson)?;
    let obj = v.as_object().ok_or(KeyJsonError::NotJson)?;
    let text = |k: &str| obj.get(k).and_then(|x| x.as_str()).map(str::trim).filter(|s| !s.is_empty());
    if text("type") != Some("service_account") {
        return Err(KeyJsonError::NotServiceAccount);
    }
    let private_key = text("private_key").ok_or(KeyJsonError::MissingPrivateKey)?;
    let client_email = text("client_email").ok_or(KeyJsonError::MissingClientEmail)?;
    let token_uri = text("token_uri").unwrap_or(DEFAULT_TOKEN_URI);
    if !token_uri_allowed(token_uri) {
        return Err(KeyJsonError::BadTokenUri);
    }
    Ok(ParsedKey { client_email: client_email.to_string(), private_key: private_key.to_string(), token_uri: token_uri.to_string() })
}

/// `parse_key_json` plus a check that the private key is a readable RSA PEM.
pub fn parse_and_check(raw: &str) -> Result<ParsedKey, KeyJsonError> {
    let k = parse_key_json(raw)?;
    jsonwebtoken::EncodingKey::from_rsa_pem(k.private_key.as_bytes()).map_err(|_| KeyJsonError::BadPrivateKey)?;
    Ok(k)
}

// ---------------------------------------------------------------------------
// In-memory cache
// ---------------------------------------------------------------------------

/// A key ready to sign with. Debug output hides the private key.
#[derive(Clone)]
pub struct KeyRef {
    pub id: Uuid,
    pub version: i32,
    pub client_email: String,
    pub private_key: String,
    pub token_uri: String,
}

impl std::fmt::Debug for KeyRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeyRef").field("id", &self.id).field("version", &self.version).finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Cache {
    keys: HashMap<Uuid, KeyRef>,
    default_id: Option<Uuid>,
    app_map: HashMap<GoogleApp, Uuid>,
}

#[derive(Default, Clone, Copy)]
struct KeyState {
    last_ok_write: Option<Instant>,
    has_error: bool,
}

static CACHE: LazyLock<RwLock<Cache>> = LazyLock::new(|| RwLock::new(Cache::default()));
static STATE: LazyLock<Mutex<HashMap<Uuid, KeyState>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static POOL: RwLock<Option<PgPool>> = RwLock::new(None);

fn pool_handle() -> Option<PgPool> {
    POOL.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Key used by `app`: the one the app picked, else the Default key.
fn resolve(cache: &Cache, app: GoogleApp) -> Option<&KeyRef> {
    let id = cache.app_map.get(&app).filter(|id| cache.keys.contains_key(id)).or(cache.default_id.as_ref())?;
    cache.keys.get(id)
}

/// Key for `app`. No key at all (table empty) = `BadKey` ("chưa có khóa").
pub fn key_for(app: GoogleApp) -> Result<KeyRef, SheetError> {
    let c = CACHE.read().unwrap_or_else(|e| e.into_inner());
    resolve(&c, app).cloned().ok_or(SheetError::BadKey)
}

/// Only the service account email of the key used by `app`.
pub fn email_for(app: GoogleApp) -> Option<String> {
    let c = CACHE.read().unwrap_or_else(|e| e.into_inner());
    resolve(&c, app).map(|k| k.client_email.clone())
}

/// (key id, version) of the key `app` uses now. A changed stamp means a cached token must be dropped.
pub fn key_stamp(app: GoogleApp) -> Option<(Uuid, i32)> {
    let c = CACHE.read().unwrap_or_else(|e| e.into_inner());
    resolve(&c, app).map(|k| (k.id, k.version))
}

/// Cheap text fingerprint of everything the cache is built from (ids, versions, default flag, app picks).
/// Another process sharing the same database (a second Render service, the owner's machine) changes it by saving a key.
async fn fingerprint(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(id::text || ':' || version::text || ':' || is_default::text, ',' ORDER BY id) FROM google_keys), '') \
         || '|' || coalesce((SELECT string_agg(app || ':' || coalesce(key_id::text, ''), ',' ORDER BY app) FROM app_google_keys), '')",
    )
    .fetch_one(pool)
    .await
}

/// How often at most a process compares its cache with the database (RV-1-01 TASK-218, same limit as TASK-215).
const FRESH_EVERY: Duration = Duration::from_secs(20);
static FRESH: Mutex<(Option<Instant>, String)> = Mutex::new((None, String::new()));

/// Before using a key: if another process changed the keys in the shared database, reload the cache.
/// Costs one small query at most every 20 s, and only while keys are being used (so a sleeping Neon is not kept awake).
/// Errors are ignored (the cache stays as it is).
pub async fn ensure_fresh() {
    let Some(pool) = pool_handle() else { return };
    {
        let mut f = FRESH.lock().unwrap_or_else(|e| e.into_inner());
        if f.0.is_some_and(|t| t.elapsed() < FRESH_EVERY) {
            return;
        }
        f.0 = Some(Instant::now());
    }
    let Ok(now) = fingerprint(&pool).await else { return };
    let same = FRESH.lock().unwrap_or_else(|e| e.into_inner()).1 == now;
    if !same {
        reload(&pool).await;
    }
}

/// (Re)load every key and the app picks from the database into memory and remember the pool for status writes.
pub async fn load_all(pool: &PgPool) -> Result<(), sqlx::Error> {
    // Read the fingerprint BEFORE the rows: a change in between only makes the next check reload once more.
    let fp = fingerprint(pool).await?;
    let rows: Vec<(Uuid, String, i32, bool, bool)> =
        sqlx::query_as("SELECT id, key_json, version, is_default, last_error IS NOT NULL FROM google_keys").fetch_all(pool).await?;
    let picks: Vec<(String, Uuid)> = sqlx::query_as("SELECT app, key_id FROM app_google_keys WHERE key_id IS NOT NULL").fetch_all(pool).await?;
    let mut cache = Cache::default();
    let mut errors: HashMap<Uuid, bool> = HashMap::new();
    for (id, key_json, version, is_default, has_error) in rows {
        let Ok(p) = parse_key_json(&key_json) else {
            tracing::warn!("google_keys: khóa {id} đọc không được, bỏ qua");
            continue;
        };
        cache.keys.insert(
            id,
            KeyRef { id, version, client_email: p.client_email, private_key: p.private_key, token_uri: p.token_uri },
        );
        errors.insert(id, has_error);
        if is_default {
            cache.default_id = Some(id);
        }
    }
    for (app, key_id) in picks {
        if let Some(a) = GoogleApp::parse(&app) {
            cache.app_map.insert(a, key_id);
        }
    }
    {
        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
        st.retain(|id, _| errors.contains_key(id));
        for (id, has_error) in errors {
            st.entry(id).or_default().has_error = has_error;
        }
    }
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = cache;
    *FRESH.lock().unwrap_or_else(|e| e.into_inner()) = (Some(Instant::now()), fp);
    *POOL.write().unwrap_or_else(|e| e.into_inner()) = Some(pool.clone());
    Ok(())
}

async fn reload(pool: &PgPool) {
    if let Err(e) = load_all(pool).await {
        tracing::error!("google_keys: nạp lại khóa thất bại: {e}");
    }
}

/// Tests only: let the next `ensure_fresh` compare with the database at once.
#[cfg(any(test, feature = "thu"))]
pub fn expire_fresh_for_test() {
    FRESH.lock().unwrap_or_else(|e| e.into_inner()).0 = None;
}

/// Tests only: forget every key and the pool.
#[cfg(any(test, feature = "thu"))]
pub fn clear_for_test() {
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = Cache::default();
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *POOL.write().unwrap_or_else(|e| e.into_inner()) = None;
    *FRESH.lock().unwrap_or_else(|e| e.into_inner()) = (None, String::new());
}

// ---------------------------------------------------------------------------
// Key status (connected / error)
// ---------------------------------------------------------------------------

/// A token was obtained with this key. Written at most once per key per 5 minutes, or at once if the key had an error.
pub async fn record_ok(id: Uuid) {
    {
        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let s = st.entry(id).or_default();
        let due = s.has_error || s.last_ok_write.is_none_or(|t| t.elapsed() >= OK_WRITE_EVERY);
        if !due {
            return;
        }
        s.last_ok_write = Some(Instant::now());
        s.has_error = false;
    }
    let Some(pool) = pool_handle() else { return };
    if let Err(e) = sqlx::query("UPDATE google_keys SET last_ok_at = now(), last_error = NULL, error_since = NULL, fail_count = 0 WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
    {
        tracing::warn!("google_keys: không ghi được trạng thái khóa {id}: {e}");
    }
}

/// The key was refused / is broken. Keeps the first error time, counts the failures. `message` is cut to 300 chars.
pub async fn record_error(id: Uuid, message: &str) {
    {
        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
        st.entry(id).or_default().has_error = true;
    }
    let Some(pool) = pool_handle() else { return };
    let message = safe_message(message);
    if let Err(e) = sqlx::query(
        "UPDATE google_keys SET last_error = $2, error_since = COALESCE(error_since, now()), fail_count = fail_count + 1 WHERE id = $1",
    )
    .bind(id)
    .bind(message)
    .execute(&pool)
    .await
    {
        tracing::warn!("google_keys: không ghi được lỗi khóa {id}: {e}");
    }
}

/// Error text stored on a key: cut to 300 chars and never anything that looks like key material.
fn safe_message(m: &str) -> String {
    if m.contains("PRIVATE KEY") {
        return "Lỗi khóa (nội dung bị ẩn)".to_string();
    }
    m.chars().take(300).collect()
}

// ---------------------------------------------------------------------------
// Admin operations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct KeyInfo {
    pub id: Uuid,
    pub name: String,
    pub client_email: String,
    pub is_default: bool,
    /// `dd/mm/yyyy HH:MM` (VN time) or empty.
    pub last_ok_at: String,
    pub last_error: String,
    pub error_since: String,
    pub fail_count: i32,
    pub uploaded_at: String,
    pub uploaded_by_name: String,
}

fn db_err(e: sqlx::Error) -> String {
    tracing::error!("google_keys: lỗi cơ sở dữ liệu: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".to_string()
}

fn parse_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Tên khóa không được để trống.".to_string());
    }
    if n.chars().count() > 80 {
        return Err("Tên khóa tối đa 80 ký tự.".to_string());
    }
    Ok(n.to_string())
}

/// List keys WITHOUT the key material (the query never selects `key_json`).
pub async fn list(pool: &PgPool) -> Result<Vec<KeyInfo>, sqlx::Error> {
    type Row = (Uuid, String, String, bool, String, String, String, i32, String, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT k.id, k.name, k.client_email, k.is_default, \
                COALESCE(to_char(k.last_ok_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                COALESCE(k.last_error, ''), \
                COALESCE(to_char(k.error_since AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                k.fail_count, \
                to_char(k.uploaded_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                COALESCE(u.full_name, '') \
         FROM google_keys k LEFT JOIN users u ON u.id = k.uploaded_by \
         ORDER BY k.is_default DESC, k.uploaded_at, k.id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, client_email, is_default, last_ok_at, last_error, error_since, fail_count, uploaded_at, uploaded_by_name)| KeyInfo {
            id,
            name,
            client_email,
            is_default,
            last_ok_at,
            last_error,
            error_since,
            fail_count,
            uploaded_at,
            uploaded_by_name,
        })
        .collect())
}

/// Per app: the key it picked (None = uses Default).
pub async fn app_picks(pool: &PgPool) -> Result<Vec<(GoogleApp, Option<Uuid>)>, sqlx::Error> {
    let rows: Vec<(String, Option<Uuid>)> = sqlx::query_as("SELECT app, key_id FROM app_google_keys").fetch_all(pool).await?;
    let map: HashMap<String, Option<Uuid>> = rows.into_iter().collect();
    Ok(GoogleApp::ALL.into_iter().map(|a| (a, map.get(a.as_str()).copied().flatten())).collect())
}

/// Apps that end up using key `id`: the ones that picked it, plus every app without a pick when it is the Default key.
pub fn apps_using(id: Uuid, is_default: bool, picks: &[(GoogleApp, Option<Uuid>)]) -> Vec<GoogleApp> {
    picks.iter().filter(|(_, k)| *k == Some(id) || (k.is_none() && is_default)).map(|(a, _)| *a).collect()
}

async fn email_taken(pool: &PgPool, email: &str, except: Option<Uuid>) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM google_keys WHERE lower(client_email) = lower($1) AND ($2::uuid IS NULL OR id <> $2) LIMIT 1")
        .bind(email)
        .bind(except)
        .fetch_optional(pool)
        .await
}

/// Read a key without saving it: returns its email, or the Vietnamese reason it is not usable.
pub async fn preview(pool: &PgPool, raw: &str, replacing: Option<Uuid>) -> Result<String, String> {
    let k = parse_and_check(raw).map_err(|e| e.reason().to_string())?;
    if let Some(name) = email_taken(pool, &k.client_email, replacing).await.map_err(db_err)? {
        return Err(format!("email {} đã có trong danh sách khóa (khóa \"{name}\").", k.client_email));
    }
    Ok(k.client_email)
}

/// Ask Google for a token with this key. Error = text for the user (real Google message, no key content).
async fn try_token(k: &ParsedKey) -> Result<(), String> {
    match request_token(&k.client_email, &k.private_key, &k.token_uri, READONLY_SCOPE).await {
        Ok(_) => Ok(()),
        Err(TokenFail::BadPem) => Err(KeyJsonError::BadPrivateKey.message().to_string()),
        Err(TokenFail::Network) => Err("Không kết nối được Google. Thử lại sau.".to_string()),
        Err(TokenFail::Rejected(status, body)) => Err(safe_message(&format!("Google từ chối khóa này ({status}): {body}"))),
    }
}

#[allow(clippy::too_many_arguments)]
async fn audit(
    tx: &mut Transaction<'_, Postgres>,
    actor: Option<Uuid>,
    entity_type: &str,
    entity_id: Option<Uuid>,
    action: &str,
    summary: String,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(actor)
    .bind(entity_type)
    .bind(entity_id)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Serialise key changes (add / set default / delete) so "exactly one Default" cannot race.
async fn lock(tx: &mut Transaction<'_, Postgres>) -> Result<(), sqlx::Error> {
    sqlx::query("LOCK TABLE google_keys IN SHARE ROW EXCLUSIVE MODE").execute(&mut **tx).await?;
    Ok(())
}

/// Keys exist but none is Default (should not happen): make the oldest one Default.
async fn ensure_default(tx: &mut Transaction<'_, Postgres>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE google_keys SET is_default = true WHERE id = (SELECT id FROM google_keys ORDER BY uploaded_at, id LIMIT 1) \
         AND NOT EXISTS (SELECT 1 FROM google_keys WHERE is_default)",
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn unique_message(e: sqlx::Error) -> String {
    match &e {
        sqlx::Error::Database(d) if d.constraint() == Some("google_keys_email_uq") => "Email này đã có trong danh sách khóa.".to_string(),
        _ => db_err(e),
    }
}

/// Insert a key that was already validated, inside the caller's transaction (table already locked).
/// The first key is Default.
async fn insert_key_tx(
    tx: &mut Transaction<'_, Postgres>,
    actor: Option<Uuid>,
    name: &str,
    raw: &str,
    k: &ParsedKey,
    summary: String,
    source: &str,
) -> Result<Uuid, String> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO google_keys (name, client_email, key_json, is_default, uploaded_by) \
         VALUES ($1, $2, $3, NOT EXISTS (SELECT 1 FROM google_keys), $4) RETURNING id",
    )
    .bind(name)
    .bind(&k.client_email)
    .bind(raw.trim())
    .bind(actor)
    .fetch_one(&mut **tx)
    .await
    .map_err(unique_message)?;
    let is_default: bool = sqlx::query_scalar("SELECT is_default FROM google_keys WHERE id = $1").bind(id).fetch_one(&mut **tx).await.map_err(db_err)?;
    audit(
        tx,
        actor,
        "google_key",
        Some(id),
        "CREATE",
        summary,
        None,
        Some(serde_json::json!({ "name": name, "client_email": k.client_email, "is_default": is_default, "source": source })),
    )
    .await
    .map_err(db_err)?;
    Ok(id)
}

/// Add a key: read it, make sure Google accepts it, then save. Google refusing = nothing saved.
pub async fn add(pool: &PgPool, actor: Uuid, name: &str, raw: &str) -> Result<Uuid, String> {
    let name = parse_name(name)?;
    let k = parse_and_check(raw).map_err(|e| e.message().to_string())?;
    if let Some(n) = email_taken(pool, &k.client_email, None).await.map_err(db_err)? {
        return Err(format!("Email {} đã có trong danh sách khóa (khóa \"{n}\").", k.client_email));
    }
    try_token(&k).await?;
    let summary = format!("Thêm khóa Google \"{name}\" ({})", k.client_email);
    let mut tx = pool.begin().await.map_err(db_err)?;
    lock(&mut tx).await.map_err(db_err)?;
    let id = insert_key_tx(&mut tx, Some(actor), &name, raw, &k, summary, "upload").await?;
    tx.commit().await.map_err(db_err)?;
    reload(pool).await;
    // The key was just accepted by Google.
    mark_ok_now(pool, id).await;
    Ok(id)
}

async fn mark_ok_now(pool: &PgPool, id: Uuid) {
    if let Err(e) = sqlx::query("UPDATE google_keys SET last_ok_at = now(), last_error = NULL, error_since = NULL, fail_count = 0 WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
    {
        tracing::warn!("google_keys: không ghi được trạng thái khóa {id}: {e}");
    }
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let s = st.entry(id).or_default();
    s.has_error = false;
    s.last_ok_write = Some(Instant::now());
}

/// Replace the key material of key `id` (keeps name, Default flag and app picks). Google refusing = nothing changed.
pub async fn replace(pool: &PgPool, actor: Uuid, id: Uuid, raw: &str) -> Result<(), String> {
    let k = parse_and_check(raw).map_err(|e| e.message().to_string())?;
    let (name, old_email): (String, String) = sqlx::query_as("SELECT name, client_email FROM google_keys WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| "Không tìm thấy khóa.".to_string())?;
    if let Some(n) = email_taken(pool, &k.client_email, Some(id)).await.map_err(db_err)? {
        return Err(format!("Email {} đã có trong danh sách khóa (khóa \"{n}\").", k.client_email));
    }
    try_token(&k).await?;
    let mut tx = pool.begin().await.map_err(db_err)?;
    let n = sqlx::query(
        "UPDATE google_keys SET key_json = $2, client_email = $3, version = version + 1, uploaded_at = now(), uploaded_by = $4, \
                last_ok_at = now(), last_error = NULL, error_since = NULL, fail_count = 0 WHERE id = $1",
    )
    .bind(id)
    .bind(raw.trim())
    .bind(&k.client_email)
    .bind(actor)
    .execute(&mut *tx)
    .await
    .map_err(unique_message)?
    .rows_affected();
    if n == 0 {
        return Err("Không tìm thấy khóa.".to_string());
    }
    audit(
        &mut tx,
        Some(actor),
        "google_key",
        Some(id),
        "UPDATE",
        format!("Thay khóa Google \"{name}\": {old_email} → {}", k.client_email),
        Some(serde_json::json!({ "client_email": old_email })),
        Some(serde_json::json!({ "client_email": k.client_email })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    reload(pool).await;
    Ok(())
}

pub async fn rename(pool: &PgPool, actor: Uuid, id: Uuid, name: &str) -> Result<(), String> {
    let name = parse_name(name)?;
    let mut tx = pool.begin().await.map_err(db_err)?;
    let old: String = sqlx::query_scalar("SELECT name FROM google_keys WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_err)?
        .ok_or_else(|| "Không tìm thấy khóa.".to_string())?;
    if old == name {
        return Ok(());
    }
    sqlx::query("UPDATE google_keys SET name = $2 WHERE id = $1").bind(id).bind(&name).execute(&mut *tx).await.map_err(db_err)?;
    audit(
        &mut tx,
        Some(actor),
        "google_key",
        Some(id),
        "UPDATE",
        format!("Đổi tên khóa Google \"{old}\" thành \"{name}\""),
        Some(serde_json::json!({ "name": old })),
        Some(serde_json::json!({ "name": name })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    reload(pool).await;
    Ok(())
}

pub async fn set_default(pool: &PgPool, actor: Uuid, id: Uuid) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(db_err)?;
    lock(&mut tx).await.map_err(db_err)?;
    let (name, is_default): (String, bool) = sqlx::query_as("SELECT name, is_default FROM google_keys WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_err)?
        .ok_or_else(|| "Không tìm thấy khóa.".to_string())?;
    if is_default {
        return Ok(());
    }
    let old: Option<String> = sqlx::query_scalar("SELECT name FROM google_keys WHERE is_default").fetch_optional(&mut *tx).await.map_err(db_err)?;
    sqlx::query("UPDATE google_keys SET is_default = false WHERE is_default").execute(&mut *tx).await.map_err(db_err)?;
    sqlx::query("UPDATE google_keys SET is_default = true WHERE id = $1").bind(id).execute(&mut *tx).await.map_err(db_err)?;
    audit(
        &mut tx,
        Some(actor),
        "google_key",
        Some(id),
        "UPDATE",
        format!("Đặt khóa Google \"{name}\" làm Mặc định (trước đó: {})", old.as_deref().map(|n| format!("\"{n}\"")).unwrap_or_else(|| "không có".to_string())),
        Some(serde_json::json!({ "is_default": false })),
        Some(serde_json::json!({ "is_default": true })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    reload(pool).await;
    Ok(())
}

/// Delete a key. The Default key can only go when it is the last key. Apps that used the key fall back to Default.
pub async fn delete(pool: &PgPool, actor: Uuid, id: Uuid) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(db_err)?;
    lock(&mut tx).await.map_err(db_err)?;
    let (name, email, is_default): (String, String, bool) = sqlx::query_as("SELECT name, client_email, is_default FROM google_keys WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_err)?
        .ok_or_else(|| "Không tìm thấy khóa.".to_string())?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM google_keys").fetch_one(&mut *tx).await.map_err(db_err)?;
    if is_default && total > 1 {
        return Err("Đặt khóa khác làm Mặc định trước.".to_string());
    }
    let picked: Vec<String> = sqlx::query_scalar("SELECT app FROM app_google_keys WHERE key_id = $1 ORDER BY app").bind(id).fetch_all(&mut *tx).await.map_err(db_err)?;
    let apps: Vec<&str> = picked.iter().filter_map(|a| GoogleApp::parse(a)).map(GoogleApp::label).collect();
    sqlx::query("DELETE FROM google_keys WHERE id = $1").bind(id).execute(&mut *tx).await.map_err(db_err)?;
    ensure_default(&mut tx).await.map_err(db_err)?;
    let note = if apps.is_empty() { String::new() } else { format!("; ứng dụng chuyển về Mặc định: {}", apps.join(", ")) };
    audit(
        &mut tx,
        Some(actor),
        "google_key",
        Some(id),
        "DELETE",
        format!("Xóa khóa Google \"{name}\" ({email}){note}"),
        Some(serde_json::json!({ "name": name, "client_email": email, "is_default": is_default })),
        None,
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    STATE.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
    reload(pool).await;
    Ok(())
}

/// Check a saved key against Google now and record the result on the key. Err = the real reason.
pub async fn check(pool: &PgPool, id: Uuid) -> Result<(), String> {
    let raw: String = sqlx::query_scalar("SELECT key_json FROM google_keys WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| "Không tìm thấy khóa.".to_string())?;
    let k = parse_and_check(&raw).map_err(|e| e.message().to_string())?;
    match try_token(&k).await {
        Ok(()) => {
            mark_ok_now(pool, id).await;
            Ok(())
        }
        Err(msg) => {
            // A network failure says nothing about the key itself.
            if !msg.starts_with("Không kết nối") {
                record_error(id, &msg).await;
            }
            Err(msg)
        }
    }
}

/// Pick the key for an app (`None` = use the Default key).
pub async fn set_app_key(pool: &PgPool, actor: Uuid, app: GoogleApp, key_id: Option<Uuid>) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(db_err)?;
    let new_name: Option<String> = match key_id {
        Some(k) => Some(
            sqlx::query_scalar("SELECT name FROM google_keys WHERE id = $1")
                .bind(k)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db_err)?
                .ok_or_else(|| "Không tìm thấy khóa.".to_string())?,
        ),
        None => None,
    };
    let old: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT k.name FROM app_google_keys a LEFT JOIN google_keys k ON k.id = a.key_id WHERE a.app = $1 FOR UPDATE OF a",
    )
    .bind(app.as_str())
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_err)?;
    let old_name = old.and_then(|o| o.0);
    if old_name == new_name {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO app_google_keys (app, key_id, updated_at) VALUES ($1, $2, now()) \
         ON CONFLICT (app) DO UPDATE SET key_id = EXCLUDED.key_id, updated_at = now()",
    )
    .bind(app.as_str())
    .bind(key_id)
    .execute(&mut *tx)
    .await
    .map_err(db_err)?;
    let shown = |n: &Option<String>| n.as_ref().map(|n| format!("\"{n}\"")).unwrap_or_else(|| "Mặc định".to_string());
    audit(
        &mut tx,
        Some(actor),
        "app_google_key",
        None,
        "UPDATE",
        format!("Đổi khóa Google của {}: {} → {}", app.label(), shown(&old_name), shown(&new_name)),
        Some(serde_json::json!({ "app": app.as_str(), "key": old_name })),
        Some(serde_json::json!({ "app": app.as_str(), "key": new_name })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    reload(pool).await;
    Ok(())
}

#[cfg(test)]
#[path = "google_keys_tests.rs"]
mod tests;
