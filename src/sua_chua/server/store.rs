//! Cài đặt Google Sheet/Drive riêng của mục Sửa chữa (bảng `facility_repair_settings`, một dòng duy nhất).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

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

/// Bộ phận kỹ thuật đang chọn (None = chưa chọn: mọi Người quản trị là kỹ thuật như trước).
pub async fn tech_department(pool: &PgPool) -> Result<Option<sqlx::types::Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT technical_department_id FROM facility_repair_settings WHERE id").fetch_one(pool).await
}

pub async fn save_tech_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET technical_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}

/// Bộ phận Admin chọn riêng cho ô "Người hỗ trợ" của form Bảo trì thiết bị (None = theo Bộ phận kỹ thuật).
pub async fn support_department(pool: &PgPool) -> Result<Option<sqlx::types::Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT support_department_id FROM facility_repair_settings WHERE id").fetch_one(pool).await
}

pub async fn save_support_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET support_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}

/// Bộ phận mặc định của ô "Người hỗ trợ": Bộ phận kỹ thuật đã chọn; chưa chọn thì bộ phận đang dùng duy nhất có tên chứa "kỹ thuật".
pub async fn default_support_department(pool: &PgPool) -> Result<Option<(sqlx::types::Uuid, String)>, sqlx::Error> {
    let tech = tech_department(pool).await?;
    let all: Vec<(sqlx::types::Uuid, String)> = sqlx::query_as("SELECT id, name FROM departments WHERE is_active OR id = $1").bind(tech).fetch_all(pool).await?;
    if tech.is_some() {
        return Ok(all.into_iter().find(|(id, _)| Some(*id) == tech));
    }
    let mut hit = all.into_iter().filter(|(_, n)| crate::components::ui::text_fold::fold(n).contains("ky thuat"));
    Ok(match (hit.next(), hit.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    })
}

/// Tên những người đang dùng tài khoản thuộc bộ phận hỗ trợ. `None` = chưa có bộ phận nào để lấy.
pub async fn support_people(pool: &PgPool) -> Result<Option<Vec<String>>, sqlx::Error> {
    let dept = match support_department(pool).await? {
        Some(d) => Some(d),
        None => default_support_department(pool).await?.map(|(id, _)| id),
    };
    let Some(dept) = dept else { return Ok(None) };
    sqlx::query_scalar("SELECT DISTINCT full_name FROM users WHERE department_id = $1 AND is_active AND deleted_at IS NULL ORDER BY full_name").bind(dept).fetch_all(pool).await.map(Some)
}
