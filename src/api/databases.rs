//! Server functions (ADMIN only) for Cài đặt › C. Database. No function here returns a connection address:
//! only name, host, provider, status and size. The shared helpers (mask, size text) run in the browser too.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// Data groups that live on the main database today (phase 1: every group is still on the main database).
pub const MAIN_GROUPS: [&str; 7] =
    ["Danh sách thiết bị", "Lịch sử bảo trì", "Lịch sử sửa chữa", "Phiếu yêu cầu", "Tiệc", "Hồ sơ", "Hệ thống"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseItem {
    /// Empty for the main database.
    pub id: String,
    pub name: String,
    pub is_main: bool,
    pub host: String,
    pub provider: String,
    /// `Some(true)` connected, `Some(false)` error, `None` not checked yet.
    pub ok: Option<bool>,
    /// `dd/mm/yyyy HH:MM` (VN time); empty = never.
    pub last_ok_at: String,
    pub last_error: String,
    pub error_since: String,
    pub used_bytes: Option<i64>,
    /// `None` = "Không rõ giới hạn".
    pub limit_bytes: Option<i64>,
    pub scanned_at: String,
    pub groups: Vec<String>,
    pub added_at: String,
    pub added_by_name: String,
    /// Longest wait for "Kiểm tra" and the size scan, in seconds (⋯ → "Sửa thời gian chờ").
    pub timeout_secs: i32,
}

/// Range of the wait the user may set (same as the server check).
pub const MIN_TIMEOUT_SECS: i32 = 5;
pub const MAX_TIMEOUT_SECS: i32 = 120;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabasePreview {
    pub host: String,
    pub provider: String,
    pub used_bytes: i64,
    pub limit_bytes: Option<i64>,
}

/// Address with the password replaced by `••••••••` (for showing the field when it is not being typed in).
pub fn mask_url(raw: &str) -> String {
    let Some(start) = raw.find("://").map(|i| i + 3) else { return raw.to_string() };
    let rest = &raw[start..];
    let auth_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let Some(at) = rest[..auth_end].rfind('@') else { return raw.to_string() };
    let Some(colon) = rest[..at].find(':') else { return raw.to_string() };
    format!("{}{}••••••••{}", &raw[..start], &rest[..=colon], &rest[at..])
}

/// "820 KB", "186 MB", "1,2 GB" (Vietnamese decimal comma).
pub fn size_text(bytes: i64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes.max(0) as f64;
    if b < MB {
        format!("{} KB", (b / KB).round() as i64)
    } else if b < GB {
        format!("{} MB", (b / MB).round() as i64)
    } else {
        format!("{:.1} GB", b / GB).replace('.', ",")
    }
}

/// Whole percent used, capped at 100; `None` when the limit is unknown.
pub fn percent(used: i64, limit: Option<i64>) -> Option<u8> {
    let limit = limit.filter(|l| *l > 0)?;
    Some(((used.max(0) as f64 / limit as f64 * 100.0).round().min(100.0)) as u8)
}

#[cfg(feature = "ssr")]
fn parse_id(s: &str) -> Result<sqlx::types::Uuid, String> {
    sqlx::types::Uuid::parse_str(s.trim()).map_err(|_| "Mã database không hợp lệ".to_string())
}

#[cfg(feature = "ssr")]
fn done(r: Result<String, String>) -> MutationResult {
    match r {
        Ok(message) => MutationResult { ok: true, message, code: String::new() },
        Err(message) => MutationResult { ok: false, message, code: String::new() },
    }
}

#[server]
pub async fn list_databases() -> Result<Vec<DatabaseItem>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::{probe, store};
    use crate::server::db;

    require_root_admin().await?;
    let pool = db::pool();

    // old numbers are shown now; the next load shows the fresh ones
    let bg = pool.clone();
    tokio::spawn(async move { store::refresh_stale(&bg).await });

    let main_secs = store::main_timeout(pool).await;
    let main = probe::probe_pool(pool, probe::timeout(main_secs)).await;
    let now: String = sqlx::query_scalar("SELECT to_char(now() AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI')")
        .fetch_one(pool)
        .await
        .unwrap_or_default();
    let target = store::main_target();
    let mut out = vec![DatabaseItem {
        id: String::new(),
        name: "Database chính".to_string(),
        is_main: true,
        host: target.as_ref().map(|t| t.host.clone()).unwrap_or_default(),
        provider: target.as_ref().map(|t| t.provider.to_string()).unwrap_or_default(),
        ok: Some(main.is_ok()),
        last_ok_at: if main.is_ok() { now.clone() } else { String::new() },
        last_error: main.as_ref().err().cloned().unwrap_or_default(),
        error_since: String::new(),
        used_bytes: main.as_ref().ok().map(|p| p.used_bytes),
        limit_bytes: main.as_ref().ok().and_then(|p| p.limit_bytes),
        scanned_at: now,
        groups: MAIN_GROUPS.iter().map(|g| g.to_string()).collect(),
        added_at: String::new(),
        added_by_name: String::new(),
        timeout_secs: main_secs,
    }];

    let rows = store::list(pool).await.map_err(ServerFnError::new)?;
    out.extend(rows.into_iter().map(|r| DatabaseItem {
        ok: if !r.last_error.is_empty() {
            Some(false)
        } else if !r.last_ok_at.is_empty() {
            Some(true)
        } else {
            None
        },
        id: r.id.to_string(),
        name: r.name,
        is_main: false,
        host: r.host,
        provider: r.provider,
        last_ok_at: r.last_ok_at,
        last_error: r.last_error,
        error_since: r.error_since,
        used_bytes: r.used_bytes,
        limit_bytes: r.limit_bytes,
        scanned_at: r.scanned_at,
        groups: Vec::new(),
        added_at: r.added_at,
        added_by_name: r.added_by_name,
        timeout_secs: r.timeout_secs,
    }));
    Ok(out)
}

/// Try an address before saving (box "Kết quả kiểm tra"). Err = sentence for the user.
#[server]
pub async fn preview_database(raw: String) -> Result<Result<DatabasePreview, String>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    require_root_admin().await?;
    Ok(store::preview(db::pool(), &raw).await.map(|(t, p)| DatabasePreview {
        host: t.host,
        provider: t.provider.to_string(),
        used_bytes: p.used_bytes,
        limit_bytes: p.limit_bytes,
    }))
}

#[server]
pub async fn add_database(name: String, raw: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    Ok(done(store::add(db::pool(), Some(user.id), &name, &raw).await))
}

#[server]
pub async fn rename_database(id: String, name: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::rename(db::pool(), Some(user.id), id, &name).await))
}

#[server]
pub async fn delete_database(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::delete(db::pool(), Some(user.id), id).await))
}

/// "Kiểm tra" button. Empty id = the main database.
#[server]
pub async fn check_database(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::{probe, store};
    use crate::server::db;

    require_root_admin().await?;
    if id.trim().is_empty() {
        let pool = db::pool();
        let wait = probe::timeout(store::main_timeout(pool).await);
        return Ok(done(probe::probe_pool(pool, wait).await.map(|_| "Database chính: kết nối được.".to_string())));
    }
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::check(db::pool(), id).await))
}

/// "Sửa thời gian chờ". Empty id = the main database.
#[server]
pub async fn set_database_timeout(id: String, secs: i32) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = if id.trim().is_empty() {
        None
    } else {
        match parse_id(&id) {
            Ok(id) => Some(id),
            Err(e) => return Ok(done(Err(e))),
        }
    };
    Ok(done(store::set_timeout(db::pool(), Some(user.id), id, secs).await))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_only_the_password() {
        assert_eq!(
            mask_url("postgresql://chu:matkhau@ep-mau-123.ap-southeast-1.aws.neon.tech/neondb?sslmode=require"),
            "postgresql://chu:••••••••@ep-mau-123.ap-southeast-1.aws.neon.tech/neondb?sslmode=require"
        );
        assert_eq!(mask_url("postgres://chu@db.may-chu-mau.example/app"), "postgres://chu@db.may-chu-mau.example/app");
        assert_eq!(mask_url("postgres://chu:p@ss@db.may-chu-mau.example/app"), "postgres://chu:••••••••@db.may-chu-mau.example/app");
        assert_eq!(mask_url("dang go do"), "dang go do");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn timeout_range_matches_server() {
        use crate::server::databases::probe;
        assert_eq!((MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS), (probe::MIN_TIMEOUT_SECS, probe::MAX_TIMEOUT_SECS));
    }

    #[test]
    fn sizes() {
        assert_eq!(size_text(820 * 1024), "820 KB");
        assert_eq!(size_text(186 * 1024 * 1024), "186 MB");
        assert_eq!(size_text(1288490189), "1,2 GB");
        assert_eq!(percent(186, Some(512)), Some(36));
        assert_eq!(percent(600, Some(512)), Some(100));
        assert_eq!(percent(1, None), None);
    }
}
