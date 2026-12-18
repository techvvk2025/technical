//! Cấu hình hộp thư (POP3) lưu trong bảng `server_settings` (kind = 'mail').
//!
//! - Phần thường nằm ở cột `config` (JSON), mật khẩu nằm riêng ở cột `secret`.
//! - Mật khẩu không bao giờ được trả ra API, ghi log hay ghi vào nhật ký thay đổi.
//! - Không nhớ tạm trong bộ nhớ: mỗi lần quét/kiểm tra đọc thẳng database (một truy vấn nhỏ), nên nhiều nơi dùng chung
//!   Neon (máy Tuấn, service Render khác) luôn thấy cấu hình mới nhất (RV-1-01 TASK-218, sửa ở TASK-219).
//! - Không còn đọc biến `MAIL_*` (TASK-219): cấu hình chỉ nhập ở tab Cài đặt.

use super::internal;
use crate::event_visual::api::{MailSettingsInput, MailSettingsView};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use sqlx::types::Uuid;
use sqlx::PgPool;

#[cfg(test)]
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

/// Cấu hình + mật khẩu hiện tại; `None` nếu chưa cấu hình.
pub async fn load(pool: &PgPool) -> Result<Option<(MailConfig, String)>, sqlx::Error> {
    Ok(load_stamped(pool).await?.map(|(c, p, _)| (c, p)))
}

/// Như `load`, kèm dấu thời gian `updated_at` của dòng cấu hình (để `record_check` biết kết quả kiểm tra thuộc bản nào).
pub async fn load_stamped(pool: &PgPool) -> Result<Option<(MailConfig, String, DateTime<Utc>)>, sqlx::Error> {
    let row: Option<(serde_json::Value, Option<String>, DateTime<Utc>)> =
        sqlx::query_as("SELECT config, secret, updated_at FROM server_settings WHERE kind = 'mail'").fetch_optional(pool).await?;
    Ok(match row {
        Some((cfg, secret, at)) => match serde_json::from_value::<MailConfig>(cfg) {
            Ok(c) => Some((c, secret.unwrap_or_default(), at)),
            Err(_) => {
                tracing::error!("mail_settings: cột config không đọc được");
                None
            }
        },
        None => None,
    })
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
    Ok(())
}

/// Lưu kết quả lần kiểm tra kết nối gần nhất (message đã cắt, đã che mật khẩu bởi người gọi).
/// `config_at` = `updated_at` của cấu hình đã được kiểm: nếu Admin lưu cấu hình mới trong lúc đang kiểm (tối đa 25 giây)
/// thì dòng đã đổi `updated_at`, kết quả của cấu hình cũ KHÔNG ghi đè trạng thái "Chưa kiểm tra" của cấu hình mới.
/// Trả `true` nếu đã ghi.
pub async fn record_check(pool: &PgPool, ok: bool, message: &str, config_at: DateTime<Utc>) -> bool {
    let msg: String = message.chars().take(300).collect();
    match sqlx::query(
        "UPDATE server_settings SET last_check_at = now(), last_check_ok = $1, last_check_message = $2 \
         WHERE kind = 'mail' AND updated_at = $3",
    )
    .bind(ok)
    .bind(msg)
    .bind(config_at)
    .execute(pool)
    .await
    {
        Ok(r) => r.rows_affected() > 0,
        Err(e) => {
            tracing::error!("mail_settings: không lưu được kết quả kiểm tra: {e}");
            false
        }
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

/// Dùng ở server fn: đổi lỗi DB thành câu chung.
pub fn db_err(e: sqlx::Error) -> leptos::prelude::ServerFnError {
    internal(e)
}

#[cfg(test)]
#[path = "mail_settings_tests.rs"]
mod tests;
