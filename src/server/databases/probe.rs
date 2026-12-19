//! Connect to a database once and read: does it answer, how much space it uses, and its size limit when the server
//! tells it. Works with any Postgres ("used" = `pg_database_size`); the limit is read only where the server exposes it
//! (Neon: setting `neon.max_cluster_size` [Chưa xác minh trên mọi gói]); otherwise the limit is unknown.

use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{Connection, PgPool};

/// Longest wait for a database to answer, in seconds: default and the range the user may set (per database, in ⋯ →
/// "Sửa thời gian chờ"; a sleeping Neon database needs a few seconds to wake up).
pub const DEFAULT_TIMEOUT_SECS: i32 = 15;
pub const MIN_TIMEOUT_SECS: i32 = 5;
pub const MAX_TIMEOUT_SECS: i32 = 120;

/// Seconds as typed by the user → checked value, or the sentence to show.
pub fn parse_timeout(secs: i32) -> Result<i32, String> {
    if (MIN_TIMEOUT_SECS..=MAX_TIMEOUT_SECS).contains(&secs) {
        Ok(secs)
    } else {
        Err(format!("Thời gian chờ phải từ {MIN_TIMEOUT_SECS} đến {MAX_TIMEOUT_SECS} giây."))
    }
}

/// A stored value as a `Duration`; anything out of range falls back to the default.
pub fn timeout(secs: i32) -> Duration {
    Duration::from_secs(parse_timeout(secs).unwrap_or(DEFAULT_TIMEOUT_SECS) as u64)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub used_bytes: i64,
    /// `None` = the server does not tell its limit ("Không rõ giới hạn").
    pub limit_bytes: Option<i64>,
}

/// Connect with `opts`, read the numbers, close. Error = sentence for the user (never the address).
pub async fn probe_options(opts: &PgConnectOptions, wait: Duration) -> Result<Probe, String> {
    let work = async {
        let mut conn = PgConnection::connect_with(opts).await.map_err(|e| error_text(&e))?;
        let result = read(&mut conn).await;
        let _ = conn.close().await;
        result
    };
    match tokio::time::timeout(wait, work).await {
        Ok(r) => r,
        Err(_) => Err(format!("Database không trả lời sau {} giây. Kiểm tra địa chỉ, thử lại sau, hoặc tăng thời gian chờ (⋯ → Sửa thời gian chờ).", wait.as_secs())),
    }
}

/// Same numbers for the main database, through the app's own pool.
pub async fn probe_pool(pool: &PgPool, wait: Duration) -> Result<Probe, String> {
    let work = async {
        let mut conn = pool.acquire().await.map_err(|e| error_text(&e))?;
        read(&mut *conn).await
    };
    match tokio::time::timeout(wait, work).await {
        Ok(r) => r,
        Err(_) => Err(format!("Database không trả lời sau {} giây.", wait.as_secs())),
    }
}

async fn read(conn: &mut PgConnection) -> Result<Probe, String> {
    let used_bytes: i64 = sqlx::query_scalar("SELECT pg_database_size(current_database())")
        .fetch_one(&mut *conn)
        .await
        .map_err(|e| error_text(&e))?;
    // `true` = no error when the setting does not exist (any non-Neon server)
    let limit: Option<String> = sqlx::query_scalar("SELECT current_setting('neon.max_cluster_size', true)")
        .fetch_one(&mut *conn)
        .await
        .unwrap_or(None);
    Ok(Probe { used_bytes, limit_bytes: limit.as_deref().and_then(parse_size_setting) })
}

/// A Postgres size setting ("512MB", "1GB", "524288kB", "512" = MB) in bytes. `-1`, `0`, empty or unreadable = `None`.
pub fn parse_size_setting(s: &str) -> Option<i64> {
    let s = s.trim();
    let digits_end = s.find(|c: char| !c.is_ascii_digit() && c != '-').unwrap_or(s.len());
    let n: i64 = s[..digits_end].parse().ok()?;
    if n <= 0 {
        return None;
    }
    let unit: i64 = match s[digits_end..].trim().to_ascii_lowercase().as_str() {
        "" | "mb" => 1024 * 1024,
        "kb" => 1024,
        "gb" => 1024 * 1024 * 1024,
        "tb" => 1024_i64.pow(4),
        "b" => 1,
        _ => return None,
    };
    n.checked_mul(unit)
}

/// Vietnamese reason for a connection / query error. The server's own message is kept short and never holds the
/// password (Postgres does not echo it).
pub fn error_text(e: &sqlx::Error) -> String {
    match e {
        sqlx::Error::Database(d) => {
            let msg = d.message().to_lowercase();
            if msg.contains("password authentication failed") || msg.contains("authentication") {
                "Sai tên đăng nhập hoặc mật khẩu trong địa chỉ kết nối.".to_string()
            } else if msg.contains("does not exist") {
                "Không có database này trên máy chủ (sai tên database).".to_string()
            } else {
                format!("Máy chủ database báo lỗi: {}", short(d.message()))
            }
        }
        sqlx::Error::Io(io) => {
            let m = io.to_string().to_lowercase();
            if m.contains("failed to lookup") || m.contains("name or service not known") || m.contains("no such host") {
                "Không tìm thấy máy chủ database (sai tên máy chủ).".to_string()
            } else {
                "Không kết nối được tới máy chủ database. Kiểm tra địa chỉ, cổng hoặc mạng.".to_string()
            }
        }
        sqlx::Error::Tls(_) => "Lỗi kết nối bảo mật (SSL). Thêm ?sslmode=require vào cuối địa chỉ nếu nhà cung cấp yêu cầu.".to_string(),
        sqlx::Error::PoolTimedOut => "Database chính đang bận, thử lại sau.".to_string(),
        _ => "Không kết nối được database.".to_string(),
    }
}

fn short(m: &str) -> String {
    m.chars().take(200).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeouts() {
        assert_eq!(parse_timeout(15), Ok(15));
        assert!(parse_timeout(5).is_ok() && parse_timeout(120).is_ok());
        assert!(parse_timeout(4).is_err() && parse_timeout(121).is_err());
        assert_eq!(timeout(30), Duration::from_secs(30));
        assert_eq!(timeout(0), Duration::from_secs(15));
    }

    #[test]
    fn size_settings() {
        const MB: i64 = 1024 * 1024;
        assert_eq!(parse_size_setting("512MB"), Some(512 * MB));
        assert_eq!(parse_size_setting("512"), Some(512 * MB));
        assert_eq!(parse_size_setting(" 1GB "), Some(1024 * MB));
        assert_eq!(parse_size_setting("524288kB"), Some(512 * MB));
        assert_eq!(parse_size_setting("-1"), None);
        assert_eq!(parse_size_setting("0"), None);
        assert_eq!(parse_size_setting(""), None);
        assert_eq!(parse_size_setting("abc"), None);
        assert_eq!(parse_size_setting("5PB"), None);
    }
}
