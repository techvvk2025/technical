//! Đồng bộ định kỳ: đọc/ghi chu kỳ và kết quả lần chạy của từng nguồn Google Sheet (bảng `sheet_sources`, migration 0021).
//! Việc chạy nền nằm ở `scheduler.rs`; file này chỉ làm việc với database.

use std::time::Duration;

/// Đánh thức bộ lập lịch (`server/scheduler.rs`) khi vừa có việc mới hoặc đổi chu kỳ.
pub static WAKE: tokio::sync::Notify = tokio::sync::Notify::const_new();

pub fn wake() {
    WAKE.notify_one();
}

use sqlx::types::Uuid;
use sqlx::PgPool;

/// Chu kỳ được chọn trong Cài đặt (phút). 0 = tắt.
pub const INTERVAL_CHOICES: [i32; 9] = [5, 15, 30, 60, 180, 360, 720, 1440, 10080];

/// Chu kỳ hợp lệ: `None` = tắt; còn lại phải trong 5 phút đến 7 ngày.
pub fn validate_interval(minutes: Option<i32>) -> Result<Option<i32>, String> {
    match minutes {
        None | Some(0) => Ok(None),
        Some(m) if (5..=10080).contains(&m) => Ok(Some(m)),
        Some(_) => Err("Chu kỳ đồng bộ phải từ 5 phút đến 7 ngày.".to_string()),
    }
}

/// Thời gian chờ trước lần kiểm tra kế tiếp: không dưới 15 giây (tránh quay vòng liên tục), không quá 10 phút
/// (để nguồn mới đặt lịch sớm không phải chờ lâu, và Neon được ngủ yên khi không có lịch nào).
pub fn clamp_wait(secs_until_next: Option<f64>) -> Duration {
    match secs_until_next {
        None => Duration::from_secs(600),
        Some(s) if s.is_nan() => Duration::from_secs(60),
        Some(s) => Duration::from_secs_f64(s.clamp(15.0, 600.0)),
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyncInfo {
    pub interval: Option<i32>,
    pub last_at: String,
    pub last_ok: Option<bool>,
    pub last_message: String,
    pub last_auto: bool,
    pub next_at: String,
}

pub async fn info(pool: &PgPool) -> Result<std::collections::HashMap<Uuid, SyncInfo>, sqlx::Error> {
    type Row = (Uuid, Option<i32>, Option<String>, Option<bool>, Option<String>, bool, Option<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, sync_interval_minutes, \
                to_char(last_sync_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                last_sync_ok, last_sync_message, last_sync_auto, \
                CASE WHEN is_active AND sync_interval_minutes IS NOT NULL THEN \
                  to_char(GREATEST(COALESCE(last_sync_at + make_interval(mins => sync_interval_minutes), now()), now()) \
                          AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') END \
         FROM sheet_sources",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, interval, at, ok, msg, auto, next)| {
            (id, SyncInfo { interval, last_at: at.unwrap_or_default(), last_ok: ok, last_message: msg.unwrap_or_default(), last_auto: auto, next_at: next.unwrap_or_default() })
        })
        .collect())
}

pub async fn set_interval(pool: &PgPool, actor: Uuid, id: Uuid, minutes: Option<i32>) -> Result<(), String> {
    let minutes = validate_interval(minutes)?;
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let before: Option<(String, Option<i32>)> = sqlx::query_as("SELECT label, sync_interval_minutes FROM sheet_sources WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    let Some((label, old)) = before else {
        return Err("Không tìm thấy nguồn".to_string());
    };
    sqlx::query("UPDATE sheet_sources SET sync_interval_minutes = $2 WHERE id = $1")
        .bind(id)
        .bind(minutes)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'sheet_source', $2, 'UPDATE', $3, $4, $5)",
    )
    .bind(actor)
    .bind(id)
    .bind(format!("Đặt chu kỳ tự đồng bộ nguồn \"{label}\": {}", describe(minutes)))
    .bind(serde_json::json!({ "sync_interval_minutes": old }))
    .bind(serde_json::json!({ "sync_interval_minutes": minutes }))
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    wake();
    Ok(())
}

pub fn describe(minutes: Option<i32>) -> String {
    match minutes {
        None => "tắt".to_string(),
        Some(m) if m < 60 => format!("mỗi {m} phút"),
        Some(m) if m % 1440 == 0 => format!("mỗi {} ngày", m / 1440),
        Some(m) if m % 60 == 0 => format!("mỗi {} giờ", m / 60),
        Some(m) => format!("mỗi {m} phút"),
    }
}

/// Ghi kết quả một lần đồng bộ (tay hoặc tự động). Lỗi ghi không làm hỏng việc đồng bộ.
pub async fn record(pool: &PgPool, id: Uuid, ok: bool, message: &str, auto: bool) {
    let message: String = message.chars().take(300).collect();
    if let Err(e) = sqlx::query("UPDATE sheet_sources SET last_sync_at = now(), last_sync_ok = $2, last_sync_message = $3, last_sync_auto = $4 WHERE id = $1")
        .bind(id)
        .bind(ok)
        .bind(message)
        .bind(auto)
        .execute(pool)
        .await
    {
        tracing::warn!("không ghi được kết quả đồng bộ: {e}");
    }
}

/// Các nguồn đang bật, có chu kỳ và đã đến hạn.
pub async fn due(pool: &PgPool) -> Result<Vec<(Uuid, String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, label FROM sheet_sources \
         WHERE is_active AND sync_interval_minutes IS NOT NULL \
           AND (last_sync_at IS NULL OR last_sync_at + make_interval(mins => sync_interval_minutes) <= now()) \
         ORDER BY last_sync_at NULLS FIRST",
    )
    .fetch_all(pool)
    .await
}

/// Số giây đến lần đến hạn sớm nhất (âm hoặc 0 nếu đã quá hạn); `None` nếu không nguồn nào có lịch.
pub async fn secs_until_next(pool: &PgPool) -> Result<Option<f64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXTRACT(EPOCH FROM MIN(COALESCE(last_sync_at + make_interval(mins => sync_interval_minutes), now())) - now())::float8 \
         FROM sheet_sources WHERE is_active AND sync_interval_minutes IS NOT NULL",
    )
    .fetch_one(pool)
    .await
}

/// Người ghi nhật ký cho lần chạy tự động: Admin đang hoạt động lâu đời nhất.
pub async fn system_actor(pool: &PgPool) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM users WHERE role = 'ADMIN' AND is_active ORDER BY created_at, id LIMIT 1").fetch_optional(pool).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_validation() {
        assert_eq!(validate_interval(None), Ok(None));
        assert_eq!(validate_interval(Some(0)), Ok(None));
        assert_eq!(validate_interval(Some(5)), Ok(Some(5)));
        assert_eq!(validate_interval(Some(10080)), Ok(Some(10080)));
        assert!(validate_interval(Some(4)).is_err());
        assert!(validate_interval(Some(-1)).is_err());
        assert!(validate_interval(Some(10081)).is_err());
        assert!(INTERVAL_CHOICES.iter().all(|m| validate_interval(Some(*m)).is_ok()));
    }

    #[test]
    fn wait_is_bounded() {
        assert_eq!(clamp_wait(None), Duration::from_secs(600));
        assert_eq!(clamp_wait(Some(-30.0)), Duration::from_secs(15));
        assert_eq!(clamp_wait(Some(120.0)), Duration::from_secs(120));
        assert_eq!(clamp_wait(Some(99999.0)), Duration::from_secs(600));
        assert_eq!(clamp_wait(Some(f64::NAN)), Duration::from_secs(60));
    }

    #[test]
    fn describe_reads_naturally() {
        assert_eq!(describe(None), "tắt");
        assert_eq!(describe(Some(15)), "mỗi 15 phút");
        assert_eq!(describe(Some(180)), "mỗi 3 giờ");
        assert_eq!(describe(Some(1440)), "mỗi 1 ngày");
        assert_eq!(describe(Some(10080)), "mỗi 7 ngày");
    }
}
