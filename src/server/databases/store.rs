//! Table `data_databases`: list, add, rename, delete, check. The address (`url`, holds the password) is read only by
//! `check`/`refresh_stale` to connect; no query here returns it to the caller, and it is never logged or audited.

use std::time::Duration;

use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, Transaction};

use super::probe::{self, Probe};
use super::url::{self, Target};

/// List checks again (in the background of the list call) a database whose numbers are older than this.
pub const STALE_AFTER: Duration = Duration::from_secs(3600);
const NAME_MAX_CHARS: usize = 80;
const SYSTEM_ERROR: &str = "Lỗi hệ thống, vui lòng thử lại.";

/// One extra database, WITHOUT its address. Times are `dd/mm/yyyy HH:MM` (VN time), empty = never.
#[derive(Clone, Debug)]
pub struct DbRow {
    pub id: Uuid,
    pub name: String,
    pub host: String,
    pub provider: String,
    pub last_ok_at: String,
    pub last_error: String,
    pub error_since: String,
    pub used_bytes: Option<i64>,
    pub limit_bytes: Option<i64>,
    pub scanned_at: String,
    pub added_at: String,
    pub added_by_name: String,
    pub timeout_secs: i32,
}

fn db_err(e: sqlx::Error) -> String {
    tracing::error!("lỗi cơ sở dữ liệu (data_databases): {e}");
    SYSTEM_ERROR.to_string()
}

pub fn parse_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Tên database không được để trống.".to_string());
    }
    if n.chars().count() > NAME_MAX_CHARS {
        return Err(format!("Tên database tối đa {NAME_MAX_CHARS} ký tự."));
    }
    Ok(n.to_string())
}

/// Where the main database is (from `DATABASE_URL`); `None` if the variable is missing or unreadable.
pub fn main_target() -> Option<Target> {
    let raw = std::env::var("DATABASE_URL").ok()?;
    url::parse(&raw).ok().map(|(_, t)| t)
}

pub async fn list(pool: &PgPool) -> Result<Vec<DbRow>, String> {
    type Row = (Uuid, String, String, String, String, String, String, Option<i64>, Option<i64>, String, String, String, i32);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT d.id, d.name, d.host, d.provider, \
                COALESCE(to_char(d.last_ok_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                COALESCE(d.last_error, ''), \
                COALESCE(to_char(d.error_since AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                d.used_bytes, d.limit_bytes, \
                COALESCE(to_char(d.scanned_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                to_char(d.added_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                COALESCE(u.full_name, ''), d.timeout_secs \
         FROM data_databases d LEFT JOIN users u ON u.id = d.added_by \
         ORDER BY d.added_at, d.name",
    )
    .fetch_all(pool)
    .await
    .map_err(db_err)?;
    Ok(rows
        .into_iter()
        .map(|r| DbRow {
            id: r.0,
            name: r.1,
            host: r.2,
            provider: r.3,
            last_ok_at: r.4,
            last_error: r.5,
            error_since: r.6,
            used_bytes: r.7,
            limit_bytes: r.8,
            scanned_at: r.9,
            added_at: r.10,
            added_by_name: r.11,
            timeout_secs: r.12,
        })
        .collect())
}

/// Refuse an address that points at the main database or at one already in the list.
pub async fn check_duplicate(pool: &PgPool, target: &Target) -> Result<(), String> {
    if main_target().is_some_and(|m| m.key() == target.key()) {
        return Err("Đây là database chính, đã có sẵn trong danh sách.".to_string());
    }
    // compared in Rust: the key folds the Neon "-pooler" host, which SQL `lower(host)` would not
    let rows: Vec<(String, String, i32, String)> =
        sqlx::query_as("SELECT name, host, port, db_name FROM data_databases").fetch_all(pool).await.map_err(db_err)?;
    let key = target.key();
    let found = rows.into_iter().find(|(_, host, port, db)| {
        let other = Target { host: host.clone(), port: u16::try_from(*port).unwrap_or(0), db_name: db.clone(), provider: "" };
        other.key() == key
    });
    match found {
        Some((n, ..)) => Err(format!("Database này đã có trong danh sách với tên \"{n}\".")),
        None => Ok(()),
    }
}

/// Parse + duplicate check + one connection. Used by the "Kết quả kiểm tra" box before saving.
pub async fn preview(pool: &PgPool, raw: &str) -> Result<(Target, Probe), String> {
    let (opts, target) = url::parse(raw)?;
    check_duplicate(pool, &target).await?;
    let p = probe::probe_options(&opts, probe::timeout(probe::DEFAULT_TIMEOUT_SECS)).await?;
    Ok((target, p))
}

/// Save a new database. It must answer first: an address that does not connect is not saved.
pub async fn add(pool: &PgPool, actor: Option<Uuid>, name: &str, raw: &str) -> Result<String, String> {
    let name = parse_name(name)?;
    let (target, p) = preview(pool, raw).await?;
    let mut tx = pool.begin().await.map_err(db_err)?;
    let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO data_databases \
             (name, url, host, port, db_name, provider, added_by, last_ok_at, used_bytes, limit_bytes, scanned_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, now(), $8, $9, now()) RETURNING id",
    )
    .bind(&name)
    .bind(raw.trim())
    .bind(&target.host)
    .bind(i32::from(target.port))
    .bind(&target.db_name)
    .bind(target.provider)
    .bind(actor)
    .bind(p.used_bytes)
    .bind(p.limit_bytes)
    .fetch_one(&mut *tx)
    .await;
    let id = match inserted {
        Ok(id) => id,
        Err(e) => return Err(unique_message(e)),
    };
    let after = serde_json::json!({ "name": name, "host": target.host, "provider": target.provider });
    audit(&mut tx, actor, Some(id), "CREATE", format!("Thêm database \"{name}\" ({})", target.host), None, Some(after))
        .await
        .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    Ok(format!("Đã thêm database \"{name}\"."))
}

pub async fn rename(pool: &PgPool, actor: Option<Uuid>, id: Uuid, name: &str) -> Result<String, String> {
    let name = parse_name(name)?;
    let mut tx = pool.begin().await.map_err(db_err)?;
    let old: Option<String> = sqlx::query_scalar("SELECT name FROM data_databases WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_err)?;
    let Some(old) = old else {
        return Err("Database không còn trong danh sách. Tải lại trang.".to_string());
    };
    if old == name {
        return Ok("Tên không đổi.".to_string());
    }
    if let Err(e) = sqlx::query("UPDATE data_databases SET name = $2 WHERE id = $1").bind(id).bind(&name).execute(&mut *tx).await {
        return Err(unique_message(e));
    }
    audit(
        &mut tx,
        actor,
        Some(id),
        "UPDATE",
        format!("Đổi tên database \"{old}\" thành \"{name}\""),
        Some(serde_json::json!({ "name": old })),
        Some(serde_json::json!({ "name": name })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    Ok(format!("Đã đổi tên thành \"{name}\"."))
}

/// Remove a database from the list. Data on that server is not touched. Refused while it holds a group, an old copy
/// or a running move (`transfer::database_in_use`; the foreign keys of `data_group_locations` refuse it too).
pub async fn delete(pool: &PgPool, actor: Option<Uuid>, id: Uuid) -> Result<String, String> {
    if let Some(why) = super::transfer::database_in_use(pool, id).await? {
        return Err(why);
    }
    let mut tx = pool.begin().await.map_err(db_err)?;
    let row: Option<(String, String)> =
        sqlx::query_as("DELETE FROM data_databases WHERE id = $1 RETURNING name, host")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(db_err)?;
    let Some((name, host)) = row else {
        return Err("Database không còn trong danh sách. Tải lại trang.".to_string());
    };
    audit(
        &mut tx,
        actor,
        Some(id),
        "DELETE",
        format!("Xóa database \"{name}\" ({host}) khỏi danh sách"),
        Some(serde_json::json!({ "name": name, "host": host })),
        None,
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    super::transfer::forget_database(id);
    Ok(format!("Đã xóa \"{name}\" khỏi danh sách."))
}

/// Connect to one database now and save the result. Ok = message for the toast; Err = why it failed.
pub async fn check(pool: &PgPool, id: Uuid) -> Result<String, String> {
    let row: Option<(String, String, i32)> = sqlx::query_as("SELECT name, url, timeout_secs FROM data_databases WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db_err)?;
    let Some((name, raw, secs)) = row else {
        return Err("Database không còn trong danh sách. Tải lại trang.".to_string());
    };
    let result = match url::parse(&raw) {
        Ok((opts, _)) => probe::probe_options(&opts, probe::timeout(secs)).await,
        Err(e) => Err(e),
    };
    save_result(pool, id, &result).await?;
    result.map(|_| format!("\"{name}\": kết nối được."))
}

/// Check again, all at the same time, every database whose numbers are missing or older than `STALE_AFTER`.
pub async fn refresh_stale(pool: &PgPool) {
    let ids: Vec<Uuid> = match sqlx::query_scalar(
        "SELECT id FROM data_databases WHERE scanned_at IS NULL OR scanned_at < now() - make_interval(secs => $1)",
    )
    .bind(STALE_AFTER.as_secs_f64())
    .fetch_all(pool)
    .await
    {
        Ok(ids) => ids,
        Err(e) => {
            let _ = db_err(e);
            return;
        }
    };
    let mut set = tokio::task::JoinSet::new();
    for id in ids {
        let pool = pool.clone();
        set.spawn(async move {
            let _ = check(&pool, id).await;
        });
    }
    while set.join_next().await.is_some() {}
}

/// Wait set for the main database (row `main_database` of `server_settings`); default when never set.
pub async fn main_timeout(pool: &PgPool) -> i32 {
    let v: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT config FROM server_settings WHERE kind = 'main_database'").fetch_optional(pool).await.unwrap_or(None);
    v.and_then(|c| c.get("timeout_secs").and_then(|n| n.as_i64()))
        .and_then(|n| i32::try_from(n).ok())
        .and_then(|n| probe::parse_timeout(n).ok())
        .unwrap_or(probe::DEFAULT_TIMEOUT_SECS)
}

/// "Sửa thời gian chờ": `id` = `None` for the main database. Written to the change log.
pub async fn set_timeout(pool: &PgPool, actor: Option<Uuid>, id: Option<Uuid>, secs: i32) -> Result<String, String> {
    let secs = probe::parse_timeout(secs)?;
    let mut tx = pool.begin().await.map_err(db_err)?;
    let (name, old) = match id {
        Some(id) => {
            let row: Option<(String, i32)> =
                sqlx::query_as("SELECT name, timeout_secs FROM data_databases WHERE id = $1 FOR UPDATE")
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(db_err)?;
            let Some((name, old)) = row else {
                return Err("Database không còn trong danh sách. Tải lại trang.".to_string());
            };
            sqlx::query("UPDATE data_databases SET timeout_secs = $2 WHERE id = $1")
                .bind(id)
                .bind(secs)
                .execute(&mut *tx)
                .await
                .map_err(db_err)?;
            (name, old)
        }
        None => {
            let old = main_timeout(pool).await;
            sqlx::query(
                "INSERT INTO server_settings (kind, config, updated_by) VALUES ('main_database', $1, $2) \
                 ON CONFLICT (kind) DO UPDATE SET config = EXCLUDED.config, updated_at = now(), updated_by = EXCLUDED.updated_by",
            )
            .bind(serde_json::json!({ "timeout_secs": secs }))
            .bind(actor)
            .execute(&mut *tx)
            .await
            .map_err(db_err)?;
            ("Database chính".to_string(), old)
        }
    };
    if old == secs {
        return Ok("Thời gian chờ không đổi.".to_string());
    }
    audit(
        &mut tx,
        actor,
        id,
        "UPDATE",
        format!("Đổi thời gian chờ kết nối của \"{name}\" {old} → {secs} giây"),
        Some(serde_json::json!({ "timeout_secs": old })),
        Some(serde_json::json!({ "timeout_secs": secs })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    Ok(format!("Đã đặt thời gian chờ của \"{name}\" là {secs} giây."))
}

async fn save_result(pool: &PgPool, id: Uuid, result: &Result<Probe, String>) -> Result<(), String> {
    let q = match result {
        Ok(p) => sqlx::query(
            "UPDATE data_databases SET last_ok_at = now(), last_error = NULL, error_since = NULL, \
                 used_bytes = $2, limit_bytes = $3, scanned_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(p.used_bytes)
        .bind(p.limit_bytes),
        Err(msg) => sqlx::query(
            "UPDATE data_databases SET last_error = $2, error_since = COALESCE(error_since, now()), \
                 scanned_at = now() WHERE id = $1",
        )
        .bind(id)
        .bind(msg.clone()),
    };
    q.execute(pool).await.map_err(db_err)?;
    Ok(())
}

fn unique_message(e: sqlx::Error) -> String {
    let constraint = e.as_database_error().and_then(|d| d.constraint()).unwrap_or_default().to_string();
    match constraint.as_str() {
        "data_databases_name_uq" => "Tên này đã dùng cho database khác. Chọn tên khác.".to_string(),
        "data_databases_target_uq" => "Database này đã có trong danh sách.".to_string(),
        _ => db_err(e),
    }
}

async fn audit(
    tx: &mut Transaction<'_, Postgres>,
    actor: Option<Uuid>,
    entity_id: Option<Uuid>,
    action: &str,
    summary: String,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'database', $2, $3, $4, $5, $6)",
    )
    .bind(actor)
    .bind(entity_id)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(parse_name("  Neon phụ  ").unwrap(), "Neon phụ");
        assert!(parse_name("   ").is_err());
        assert!(parse_name(&"a".repeat(81)).is_err());
        assert!(parse_name(&"ă".repeat(80)).is_ok());
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod store_tests;
