//! Cấu hình hộp thư (POP3) lưu trong bảng `server_settings` (kind = 'mail').
//!
//! - Phần thường nằm ở cột `config` (JSON), mật khẩu nằm riêng ở cột `secret`.
//! - Mật khẩu không bao giờ được trả ra API, ghi log hay ghi vào nhật ký thay đổi.
//! - Cấu hình được nhớ tạm trong bộ nhớ; lưu cấu hình thì xóa nhớ tạm.
//! - Đây là chỗ DUY NHẤT còn đọc biến `MAIL_*` (nhập một lần ở lần khởi động đầu; TASK-219 sẽ bỏ).

use super::internal;
use crate::event_visual::api::{MailSettingsInput, MailSettingsView};
use serde::{Deserialize, Serialize};
use sqlx::types::Uuid;
use sqlx::PgPool;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

pub const DEFAULT_PREFIX: &str = "[beo.np.vvk]";
const GENERIC_DB_ERROR: &str = "Lỗi hệ thống, vui lòng thử lại.";

/// Phần cấu hình không bí mật (đúng dạng cột `config`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MailConfig {
    pub host: String,
    pub port: u16,
    /// `ssl` | `starttls` | `none`
    pub tls: String,
    pub user: String,
    pub subject_prefix: String,
    pub initial_days: i64,
    pub accept_invalid_certs: bool,
}

/// `None` = chưa nạp; `Some(None)` = đã nạp, chưa có cấu hình.
type Cached = Option<Option<(MailConfig, String)>>;
static CACHE: RwLock<Cached> = RwLock::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Xóa nhớ tạm (sau khi lưu, hoặc trong test).
pub fn invalidate() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Cấu hình + mật khẩu hiện tại; `None` nếu chưa cấu hình.
pub async fn load(pool: &PgPool) -> Result<Option<(MailConfig, String)>, sqlx::Error> {
    if let Some(v) = CACHE.read().unwrap_or_else(|e| e.into_inner()).clone() {
        return Ok(v);
    }
    let gen = GENERATION.load(Ordering::SeqCst);
    let row: Option<(serde_json::Value, Option<String>)> =
        sqlx::query_as("SELECT config, secret FROM server_settings WHERE kind = 'mail'").fetch_optional(pool).await?;
    let value = match row {
        Some((cfg, secret)) => match serde_json::from_value::<MailConfig>(cfg) {
            Ok(c) => Some((c, secret.unwrap_or_default())),
            Err(_) => {
                tracing::error!("mail_settings: cột config không đọc được");
                None
            }
        },
        None => None,
    };
    if GENERATION.load(Ordering::SeqCst) == gen {
        *CACHE.write().unwrap_or_else(|e| e.into_inner()) = Some(value.clone());
    }
    Ok(value)
}

fn has_control(s: &str) -> bool {
    s.chars().any(|c| c.is_control())
}

/// Kiểm hợp lệ (thuần). Trả câu lỗi hiện cho Admin.
pub fn validate(c: &MailConfig) -> Result<(), String> {
    if c.host.trim().is_empty() {
        return Err("Nhập máy chủ.".into());
    }
    if c.user.trim().is_empty() {
        return Err("Nhập tên đăng nhập.".into());
    }
    if c.subject_prefix.trim().is_empty() {
        return Err("Nhập tiền tố tiêu đề.".into());
    }
    // Ký tự điều khiển (xuống dòng...) sẽ chèn được lệnh POP3 khác vào đường truyền.
    if has_control(&c.host) || has_control(&c.user) || has_control(&c.subject_prefix) {
        return Err("Thông tin không được chứa ký tự điều khiển hoặc xuống dòng.".into());
    }
    if c.host.chars().any(|ch| ch.is_whitespace()) {
        return Err("Máy chủ không được chứa khoảng trắng.".into());
    }
    if c.port == 0 {
        return Err("Cổng phải từ 1 đến 65535.".into());
    }
    if !matches!(c.tls.as_str(), "ssl" | "starttls" | "none") {
        return Err("Bảo mật phải là ssl, starttls hoặc none.".into());
    }
    if !(1..=365).contains(&c.initial_days) {
        return Err("Số ngày lấy mail lần đầu phải từ 1 đến 365.".into());
    }
    Ok(())
}

fn input_to_config(i: &MailSettingsInput) -> Result<MailConfig, String> {
    if i.port == 0 || i.port > 65535 {
        return Err("Cổng phải từ 1 đến 65535.".into());
    }
    Ok(MailConfig {
        host: i.host.trim().to_string(),
        port: i.port as u16,
        tls: i.tls.trim().to_lowercase(),
        user: i.user.trim().to_string(),
        subject_prefix: i.subject_prefix.trim().to_string(),
        initial_days: i.initial_days,
        accept_invalid_certs: i.accept_invalid_certs,
    })
}

async fn audit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Option<Uuid>,
    action: &str,
    summary: String,
    before: Option<serde_json::Value>,
    after: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'mail_server', NULL, $2, $3, $4, $5)",
    )
    .bind(actor)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Lưu cấu hình. `new_password` rỗng = giữ mật khẩu cũ (bắt buộc nhập nếu chưa có).
pub async fn save(pool: &PgPool, actor: Option<Uuid>, input: &MailSettingsInput) -> Result<(), String> {
    let cfg = input_to_config(input)?;
    validate(&cfg)?;
    let new_password = input.password.as_str();
    if has_control(new_password) {
        return Err("Mật khẩu không được chứa ký tự điều khiển hoặc xuống dòng.".into());
    }
    let db = |e: sqlx::Error| {
        tracing::error!("mail_settings: lỗi cơ sở dữ liệu: {e}");
        GENERIC_DB_ERROR.to_string()
    };
    let mut tx = pool.begin().await.map_err(db)?;
    let old: Option<(serde_json::Value, bool)> = sqlx::query_as(
        "SELECT config, (secret IS NOT NULL AND secret <> '') FROM server_settings WHERE kind = 'mail' FOR UPDATE",
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(db)?;
    let had_password = old.as_ref().map(|(_, p)| *p).unwrap_or(false);
    if !had_password && new_password.is_empty() {
        return Err("Nhập mật khẩu hộp thư.".into());
    }
    let config_json = serde_json::to_value(&cfg).map_err(|_| GENERIC_DB_ERROR.to_string())?;
    let new_secret: Option<&str> = (!new_password.is_empty()).then_some(new_password);
    sqlx::query(
        "INSERT INTO server_settings (kind, config, secret, updated_by) VALUES ('mail', $1, $2, $3) \
         ON CONFLICT (kind) DO UPDATE SET config = EXCLUDED.config, \
            secret = COALESCE($2, server_settings.secret), updated_at = now(), updated_by = $3, \
            last_check_at = NULL, last_check_ok = NULL, last_check_message = NULL",
    )
    .bind(&config_json)
    .bind(new_secret)
    .bind(actor)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    let mut after = config_json.clone();
    after["password_changed"] = serde_json::Value::Bool(new_secret.is_some());
    let (action, before) = match old {
        Some((b, _)) => ("UPDATE", Some(b)),
        None => ("CREATE", None),
    };
    audit(&mut tx, actor, action, format!("Sửa cấu hình mail ({}, {})", cfg.host, cfg.user), before, after)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    invalidate();
    Ok(())
}

/// Lưu kết quả lần kiểm tra kết nối gần nhất (message đã cắt, đã che mật khẩu bởi người gọi).
pub async fn record_check(pool: &PgPool, ok: bool, message: &str) {
    let msg: String = message.chars().take(300).collect();
    if let Err(e) = sqlx::query(
        "UPDATE server_settings SET last_check_at = now(), last_check_ok = $1, last_check_message = $2 WHERE kind = 'mail'",
    )
    .bind(ok)
    .bind(msg)
    .execute(pool)
    .await
    {
        tracing::error!("mail_settings: không lưu được kết quả kiểm tra: {e}");
    }
}

/// Dữ liệu cho giao diện: 7 trường thường + cờ đã có mật khẩu + trạng thái kiểm tra. KHÔNG chọn cột `secret`.
pub async fn view(pool: &PgPool) -> Result<MailSettingsView, sqlx::Error> {
    let row: Option<(serde_json::Value, bool, Option<bool>, String, Option<String>)> = sqlx::query_as(
        "SELECT config, (secret IS NOT NULL AND secret <> ''), last_check_ok, \
                COALESCE(to_char(last_check_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                last_check_message \
         FROM server_settings WHERE kind = 'mail'",
    )
    .fetch_optional(pool)
    .await?;
    let empty = MailSettingsView {
        host: String::new(),
        port: 0,
        tls: String::new(),
        user: String::new(),
        subject_prefix: String::new(),
        initial_days: 0,
        accept_invalid_certs: false,
        has_password: false,
        configured: false,
        last_check_ok: None,
        last_check_label: String::new(),
        last_check_message: String::new(),
    };
    let Some((cfg, has_password, ok, label, message)) = row else { return Ok(empty) };
    let Ok(c) = serde_json::from_value::<MailConfig>(cfg) else { return Ok(empty) };
    Ok(MailSettingsView {
        host: c.host,
        port: c.port as u32,
        tls: c.tls,
        user: c.user,
        subject_prefix: c.subject_prefix,
        initial_days: c.initial_days,
        accept_invalid_certs: c.accept_invalid_certs,
        has_password,
        configured: true,
        last_check_ok: ok,
        last_check_label: label,
        last_check_message: message.unwrap_or_default(),
    })
}

/// Đọc cấu hình từ một bộ biến (thuần, để test). Cần MAIL_HOST, MAIL_USER, MAIL_PASSWORD khác rỗng.
pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Option<(MailConfig, String)> {
    let val = |k: &str| get(k).filter(|v| !v.trim().is_empty());
    let or = |k: &str, d: &str| val(k).unwrap_or_else(|| d.to_string());
    let host = val("MAIL_HOST")?;
    let user = val("MAIL_USER")?;
    let password = val("MAIL_PASSWORD")?;
    let tls = match or("MAIL_TLS", "ssl").to_lowercase().as_str() {
        "starttls" | "stls" => "starttls",
        "none" | "plain" => "none",
        _ => "ssl",
    };
    let default_port = if tls == "ssl" { "995" } else { "110" };
    Some((
        MailConfig {
            host,
            port: or("MAIL_PORT", default_port).parse().unwrap_or(995),
            tls: tls.to_string(),
            user,
            subject_prefix: or("MAIL_SUBJECT_PREFIX", DEFAULT_PREFIX),
            initial_days: or("MAIL_INITIAL_SINCE_DAYS", "7").parse().unwrap_or(7),
            accept_invalid_certs: matches!(or("MAIL_ACCEPT_INVALID_CERTS", "false").to_lowercase().as_str(), "true" | "1" | "yes"),
        },
        password,
    ))
}

/// Đọc từ biến môi trường của tiến trình (chỗ duy nhất còn đọc `MAIL_*`).
pub fn from_env() -> Option<(MailConfig, String)> {
    from_vars(|k| std::env::var(k).ok())
}

/// Nhập cấu hình cho trước nếu chưa có dòng `mail`. Trả `true` nếu đã nhập.
pub async fn bootstrap_with(pool: &PgPool, env: Option<(MailConfig, String)>) -> Result<bool, sqlx::Error> {
    let Some((cfg, password)) = env else { return Ok(false) };
    if let Err(m) = validate(&cfg) {
        tracing::warn!("mail_settings: cấu hình trong biến môi trường không hợp lệ ({m}), không nhập");
        return Ok(false);
    }
    let config_json = serde_json::to_value(&cfg).unwrap_or_default();
    let mut tx = pool.begin().await?;
    let inserted = sqlx::query(
        "INSERT INTO server_settings (kind, config, secret) VALUES ('mail', $1, $2) ON CONFLICT (kind) DO NOTHING",
    )
    .bind(&config_json)
    .bind(&password)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if inserted == 0 {
        return Ok(false);
    }
    let mut after = config_json;
    after["password_changed"] = serde_json::Value::Bool(true);
    audit(&mut tx, None, "CREATE", "Nhập cấu hình mail từ biến môi trường".into(), None, after).await?;
    tx.commit().await?;
    invalidate();
    Ok(true)
}

/// Lần khởi động đầu: chưa có dòng `mail` mà biến `MAIL_*` đủ ⇒ nhập một lần.
pub async fn bootstrap_from_env(pool: &PgPool) -> Result<bool, sqlx::Error> {
    bootstrap_with(pool, from_env()).await
}

/// Dùng ở server fn: đổi lỗi DB thành câu chung.
pub fn db_err(e: sqlx::Error) -> leptos::prelude::ServerFnError {
    internal(e)
}

#[cfg(test)]
#[path = "mail_settings_tests.rs"]
mod tests;
