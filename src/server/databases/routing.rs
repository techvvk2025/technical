//! Đợt 3 of section D: which database each data group lives on, and the pool the group's code uses.
//!
//! - A group with no row in `data_group_locations` (or `database_id` NULL) lives on the main database: `pool(code)`
//!   is then `db::pool()`, exactly as before this phase.
//! - A group on an extra database gets one lazy pool per database (built from the stored address; the address is never
//!   logged or returned).
//! - Writing: code that WRITES a group's tables takes `writer(code)` first and keeps it until the write is done. While
//!   that group is being moved (`transfer.rs` holds the write side of the same gate) `writer` fails at once with
//!   `READ_ONLY`, so the app is really read-only for that group, not only on screen. One app process (Render) = one gate.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;
use tokio::sync::{OwnedRwLockReadGuard, OwnedRwLockWriteGuard, RwLock as Gate};

use super::url;

/// Sentence for a write refused while the group is being moved.
pub const READ_ONLY: &str = "Đang chuyển dữ liệu của nhóm này sang database khác, tạm thời chỉ xem. Thử lại sau khi chuyển xong.";

/// group code → extra database id (absent = main database).
static ROUTES: OnceLock<RwLock<HashMap<String, Uuid>>> = OnceLock::new();
/// extra database id → its pool.
static POOLS: OnceLock<RwLock<HashMap<Uuid, PgPool>>> = OnceLock::new();
/// group code → (lookup code, sentence): a group update failed at startup, the group is read-only until a restart.
static BLOCKS: OnceLock<RwLock<HashMap<String, (String, String)>>> = OnceLock::new();
/// group code → write gate.
static GATES: OnceLock<Mutex<HashMap<String, Arc<Gate<()>>>>> = OnceLock::new();

fn routes() -> &'static RwLock<HashMap<String, Uuid>> {
    ROUTES.get_or_init(Default::default)
}
fn pools() -> &'static RwLock<HashMap<Uuid, PgPool>> {
    POOLS.get_or_init(Default::default)
}
fn blocks() -> &'static RwLock<HashMap<String, (String, String)>> {
    BLOCKS.get_or_init(Default::default)
}
fn gate(code: &str) -> Arc<Gate<()>> {
    let mut map = GATES.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    map.entry(code.to_string()).or_insert_with(|| Arc::new(Gate::new(()))).clone()
}

/// Database the group lives on now (`None` = main).
pub fn database_of(code: &str) -> Option<Uuid> {
    routes().read().unwrap_or_else(|e| e.into_inner()).get(code).copied()
}

/// Pool for READING the group's tables.
pub fn pool(code: &str) -> PgPool {
    extra(code).unwrap_or_else(|| crate::server::db::pool().clone())
}

/// Same as `pool`, for code that already holds the main pool (`main` is returned when the group is on it).
pub fn pool_or(code: &str, main: &PgPool) -> PgPool {
    extra(code).unwrap_or_else(|| main.clone())
}

fn extra(code: &str) -> Option<PgPool> {
    database_of(code).and_then(|id| pools().read().unwrap_or_else(|e| e.into_inner()).get(&id).cloned())
}

/// True when the group lives on the main database (its writes may then share a transaction with the change log).
pub fn on_main(code: &str) -> bool {
    database_of(code).is_none()
}

/// Permission to write the group's tables; keep it until the write is finished.
pub struct Writer {
    _guard: OwnedRwLockReadGuard<()>,
    pub pool: PgPool,
    pub on_main: bool,
}

/// Sentence for a write refused because the group's update failed at startup (`group_migrations.rs`).
pub fn update_failed_text(lookup: &str) -> String {
    format!("Nhóm dữ liệu này tạm thời chỉ xem: chưa cập nhật được cấu trúc dữ liệu khi máy chủ khởi động. Báo quản trị viên mã tra cứu {lookup}.")
}

/// Marks the group read-only (its update failed): `lookup` = lookup code, `text` = cause (no database address).
pub fn block(code: &str, lookup: &str, text: &str) {
    blocks().write().unwrap_or_else(|e| e.into_inner()).insert(code.to_string(), (lookup.to_string(), text.to_string()));
}

/// Back to normal (an update of the group ran again without error).
pub fn unblock(code: &str) {
    blocks().write().unwrap_or_else(|e| e.into_inner()).remove(code);
}

/// (lookup code, cause) when the group is read-only because its update failed.
pub fn blocked(code: &str) -> Option<(String, String)> {
    blocks().read().unwrap_or_else(|e| e.into_inner()).get(code).cloned()
}

fn check_blocked(code: &str) -> Result<(), String> {
    match blocked(code) {
        Some((lookup, _)) => Err(update_failed_text(&lookup)),
        None => Ok(()),
    }
}

/// `Err(READ_ONLY)` while the group is being moved; `Err(update_failed_text)` when its update failed at startup.
pub fn writer(code: &str) -> Result<Writer, String> {
    check_blocked(code)?;
    let guard = gate(code).try_read_owned().map_err(|_| READ_ONLY.to_string())?;
    Ok(Writer { _guard: guard, pool: pool(code), on_main: on_main(code) })
}

/// Same as `writer`, for code that already holds the main pool.
pub fn writer_with(code: &str, main: &PgPool) -> Result<Writer, String> {
    check_blocked(code)?;
    let guard = gate(code).try_read_owned().map_err(|_| READ_ONLY.to_string())?;
    Ok(Writer { _guard: guard, pool: pool_or(code, main), on_main: on_main(code) })
}

/// True while a move of the group holds (or waits for) the gate.
pub fn is_moving(code: &str) -> bool {
    gate(code).try_read().is_err()
}

/// Used by the transfer: waits until running writes end, then refuses new ones until the guard is dropped.
pub(super) async fn lock_writes(code: &str) -> OwnedRwLockWriteGuard<()> {
    gate(code).write_owned().await
}

/// Lazy pool for an extra database (cached by id). Err = the stored address can no longer be read (sentence).
pub(super) fn extra_pool(id: Uuid, raw_url: &str, timeout_secs: i32) -> Result<PgPool, String> {
    if let Some(p) = pools().read().unwrap_or_else(|e| e.into_inner()).get(&id) {
        return Ok(p.clone());
    }
    let (opts, _) = url::parse(raw_url)?;
    let wait = Duration::from_secs(u64::try_from(timeout_secs.max(5)).unwrap_or(15).max(20));
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .min_connections(0)
        .idle_timeout(Duration::from_secs(240))
        .max_lifetime(Duration::from_secs(1800))
        .acquire_timeout(wait)
        .connect_lazy_with(opts);
    pools().write().unwrap_or_else(|e| e.into_inner()).insert(id, pool.clone());
    Ok(pool)
}

/// Forget the pool of a database removed from section C.
pub(super) fn forget_pool(id: Uuid) {
    pools().write().unwrap_or_else(|e| e.into_inner()).remove(&id);
}

/// Point the group at a database (`None` = main). The pool of an extra database must be in the cache already.
pub(super) fn set(code: &str, database: Option<Uuid>) {
    let mut map = routes().write().unwrap_or_else(|e| e.into_inner());
    match database {
        Some(id) => map.insert(code.to_string(), id),
        None => map.remove(code),
    };
}

/// Startup (after migrations): read where every group lives and build the pools. Err (the app then stops) when a
/// moved group's database address cannot be read: running on would send that group's writes to the main database.
pub async fn load(main: &PgPool) -> Result<(), String> {
    let rows: Vec<(String, Uuid, String, i32)> = sqlx::query_as(
        "SELECT l.code, d.id, d.url, d.timeout_secs FROM data_group_locations l JOIN data_databases d ON d.id = l.database_id",
    )
    .fetch_all(main)
    .await
    .map_err(|e| e.to_string())?;
    for (code, id, raw, secs) in rows {
        extra_pool(id, &raw, secs).map_err(|e| format!("nhóm dữ liệu {code}: không đọc được địa chỉ database đã cất ({e})"))?;
        set(&code, Some(id));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn writes_are_refused_while_moving() {
        let code = "nhom_thu_cong";
        assert!(!is_moving(code));
        // a write in progress: the move waits for it
        let w = gate(code).try_read_owned().unwrap();
        let mover = tokio::spawn(async move { lock_writes("nhom_thu_cong").await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!mover.is_finished(), "chuyển phải chờ lượt ghi đang chạy");
        // the move is queued: new writes are refused at once
        assert!(gate(code).try_read_owned().is_err());
        drop(w);
        let g = mover.await.unwrap();
        assert!(is_moving(code));
        assert!(gate(code).try_read_owned().is_err());
        drop(g);
        assert!(!is_moving(code));
        assert!(gate(code).try_read_owned().is_ok());
    }
}
