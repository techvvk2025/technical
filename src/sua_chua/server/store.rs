//! Cài đặt Google Sheet/Drive riêng của mục Sửa chữa (bảng `facility_repair_settings`, một dòng duy nhất).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub use crate::server::nguoi_ho_tro::{default_support_department, support_department, tech_department};

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub sheet_id: String,
    pub tab_name: String,
    pub folder_id: String,
    pub interval_minutes: Option<i32>,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub last_sync_ok: Option<bool>,
    pub last_sync_message: Option<String>,
    pub last_sync_auto: bool,
}

impl Settings {
    pub fn sheet_configured(&self) -> bool {
        !self.sheet_id.is_empty() && !self.tab_name.trim().is_empty()
    }
    pub fn folder_configured(&self) -> bool {
        !self.folder_id.is_empty()
    }
}

type Row = (String, String, String, Option<i32>, Option<DateTime<Utc>>, Option<DateTime<Utc>>, Option<bool>, Option<String>, bool);

pub async fn load(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let row: Row = sqlx::query_as(
        "SELECT sheet_id, tab_name, folder_id, sync_interval_minutes, last_attempt_at, last_sync_at, last_sync_ok, last_sync_message, last_sync_auto \
         FROM facility_repair_settings WHERE id",
    )
    .fetch_one(pool)
    .await?;
    Ok(Settings {
        sheet_id: row.0,
        tab_name: row.1,
        folder_id: row.2,
        interval_minutes: row.3,
        last_attempt_at: row.4,
        last_sync_at: row.5,
        last_sync_ok: row.6,
        last_sync_message: row.7,
        last_sync_auto: row.8,
    })
}

pub async fn save(pool: &PgPool, user: sqlx::types::Uuid, sheet_id: &str, tab: &str, folder_id: &str, interval: Option<i32>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE facility_repair_settings SET sheet_id = $1, tab_name = $2, folder_id = $3, sync_interval_minutes = $4, updated_by = $5, updated_at = now() WHERE id",
    )
    .bind(sheet_id)
    .bind(tab)
    .bind(folder_id)
    .bind(interval)
    .bind(user)
    .execute(pool)
    .await?;
    Ok(())
}

/// Ghi kết quả một lần đồng bộ (thành công hay lỗi) và thời điểm thử.
pub async fn record(pool: &PgPool, ok: bool, message: &str, auto: bool) -> Result<(), sqlx::Error> {
    let message: String = message.chars().take(300).collect();
    sqlx::query(
        "UPDATE facility_repair_settings SET last_attempt_at = now(), last_sync_ok = $1, last_sync_message = $2, last_sync_auto = $3, \
         last_sync_at = CASE WHEN $1 THEN now() ELSE last_sync_at END WHERE id",
    )
    .bind(ok)
    .bind(message)
    .bind(auto)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_tech_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET technical_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}

pub async fn save_support_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET support_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}
