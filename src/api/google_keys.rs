//! Server functions (ADMIN only) to manage Google service account keys and the key each app uses.
//! No function here ever returns key material: only name, email, status and who uses the key.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoogleKeyItem {
    pub id: String,
    pub name: String,
    pub email: String,
    pub is_default: bool,
    /// `Some(true)` connected, `Some(false)` error, `None` never used yet.
    pub ok: Option<bool>,
    /// `dd/mm/yyyy HH:MM` (VN time); empty = never.
    pub last_ok_at: String,
    pub last_error: String,
    pub error_since: String,
    pub fail_count: i32,
    /// App codes (`maintenance`, `suachua`, ...) that use this key now.
    pub apps: Vec<String>,
    pub uploaded_at: String,
    pub uploaded_by_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppKeyItem {
    pub app: String,
    pub label: String,
    /// Key the app picked; `None` = uses the Default key.
    pub key_id: Option<String>,
    /// Id of the key the app really uses now (picked or Default), if any key exists.
    pub effective_key_id: Option<String>,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
fn parse_id(s: &str) -> Result<sqlx::types::Uuid, String> {
    sqlx::types::Uuid::parse_str(s.trim()).map_err(|_| "Mã khóa không hợp lệ".to_string())
}

#[cfg(feature = "ssr")]
fn done(r: Result<String, String>) -> MutationResult {
    match r {
        Ok(message) => MutationResult { ok: true, message, code: String::new() },
        Err(message) => MutationResult { ok: false, message, code: String::new() },
    }
}

#[server]
pub async fn list_google_keys() -> Result<Vec<GoogleKeyItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, google_keys};

    require_admin().await?;
    let pool = db::pool();
    let keys = google_keys::list(pool).await.map_err(db_error)?;
    let picks = google_keys::app_picks(pool).await.map_err(db_error)?;
    Ok(keys
        .into_iter()
        .map(|k| GoogleKeyItem {
            apps: google_keys::apps_using(k.id, k.is_default, &picks).into_iter().map(|a| a.as_str().to_string()).collect(),
            ok: if !k.last_error.is_empty() {
                Some(false)
            } else if !k.last_ok_at.is_empty() {
                Some(true)
            } else {
                None
            },
            id: k.id.to_string(),
            name: k.name,
            email: k.client_email,
            is_default: k.is_default,
            last_ok_at: k.last_ok_at,
            last_error: k.last_error,
            error_since: k.error_since,
            fail_count: k.fail_count,
            uploaded_at: k.uploaded_at,
            uploaded_by_name: k.uploaded_by_name,
        })
        .collect())
}

#[server]
pub async fn google_app_keys() -> Result<Vec<AppKeyItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, google_keys};

    require_admin().await?;
    let picks = google_keys::app_picks(db::pool()).await.map_err(db_error)?;
    google_keys::ensure_fresh().await;
    Ok(picks
        .into_iter()
        .map(|(app, key_id)| AppKeyItem {
            app: app.as_str().to_string(),
            label: app.label().to_string(),
            key_id: key_id.map(|k| k.to_string()),
            effective_key_id: google_keys::key_stamp(app).map(|(id, _)| id.to_string()),
        })
        .collect())
}

/// Read a key without saving it. Ok = the key's email; Err = the reason in Vietnamese.
#[server]
pub async fn preview_google_key(raw: String, replacing: Option<String>) -> Result<Result<String, String>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    require_root_admin().await?;
    let replacing = match replacing.as_deref().filter(|s| !s.trim().is_empty()) {
        Some(s) => match parse_id(s) {
            Ok(id) => Some(id),
            Err(m) => return Ok(Err(m)),
        },
        None => None,
    };
    Ok(google_keys::preview(db::pool(), &raw, replacing).await)
}

#[server]
pub async fn add_google_key(name: String, raw: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    Ok(done(google_keys::add(db::pool(), user.id, &name, &raw).await.map(|_| "Đã thêm khóa.".to_string())))
}

#[server]
pub async fn replace_google_key(id: String, raw: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(done(Err(m))),
    };
    Ok(done(google_keys::replace(db::pool(), user.id, id, &raw).await.map(|_| "Đã thay khóa.".to_string())))
}

#[server]
pub async fn rename_google_key(id: String, name: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(done(Err(m))),
    };
    Ok(done(google_keys::rename(db::pool(), user.id, id, &name).await.map(|_| "Đã đổi tên khóa.".to_string())))
}

#[server]
pub async fn set_default_google_key(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(done(Err(m))),
    };
    Ok(done(google_keys::set_default(db::pool(), user.id, id).await.map(|_| "Đã đặt làm khóa Mặc định.".to_string())))
}

#[server]
pub async fn delete_google_key(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(done(Err(m))),
    };
    Ok(done(google_keys::delete(db::pool(), user.id, id).await.map(|_| "Đã xóa khóa.".to_string())))
}

/// Ask Google now whether the saved key works; the result is stored on the key.
#[server]
pub async fn check_google_key(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(done(Err(m))),
    };
    Ok(done(google_keys::check(db::pool(), id).await.map(|_| "Kết nối được.".to_string())))
}

/// Pick the key an app uses (`key_id` empty/None = Default key).
#[server]
pub async fn set_app_google_key(app: String, key_id: Option<String>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::{db, google_keys};

    let user = require_root_admin().await?;
    let Some(app) = google_keys::GoogleApp::parse(&app) else {
        return Ok(done(Err("Ứng dụng không hợp lệ".to_string())));
    };
    let key_id = match key_id.as_deref().filter(|s| !s.trim().is_empty()) {
        Some(s) => match parse_id(s) {
            Ok(id) => Some(id),
            Err(m) => return Ok(done(Err(m))),
        },
        None => None,
    };
    Ok(done(google_keys::set_app_key(db::pool(), user.id, app, key_id).await.map(|_| "Đã đổi khóa của ứng dụng.".to_string())))
}
