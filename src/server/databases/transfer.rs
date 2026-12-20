//! Đợt 4 of section D: "Chuyển dữ liệu" of one group to another database, run on the server (not in the browser).
//!
//! Flow (docs/giao-dien/quan-tri.md, mục D): app CHÉP the group's tables to the target (same rows, same ids), counts
//! the rows on both sides; if a count differs it removes the partial copy and copies again from the start, at most
//! `MAX_ATTEMPTS` times; if it still differs it stops and the group stays where it was. While moving, writes to the
//! group are refused (`routing::writer`). Done = the group reads and writes on the target; the old copy is kept until
//! "Đã kiểm tra, xóa bản cũ". Every step is stored in `data_transfers` (main database), so a restart of the server
//! (Render sleeping) turns a running move into a failed one (`recover`) and the data never changes place half-way.
//!
//! Safety rules kept in code (each one is a `guard`): a partial copy or an old copy is only removed from a database
//! where the group does NOT live now (its tables are dropped, on the main database too, with the group's rows of
//! `_nhom_migrations`); an extra target must not already hold a table of the group (no user table is ever dropped);
//! the main database as target may hold the group's tables only EMPTY (they are dropped and made again with the
//! source's structure, which may have newer group updates). The group's rows of `_nhom_migrations` go with the tables
//! (`group_migrations.rs`). A database address never goes into a message, the log or `data_transfers`.

use std::collections::HashMap;
use std::time::Duration;

use futures_util::TryStreamExt;
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use super::{group_migrations, groups, probe, routing};
use crate::api::databases::{group, move_block, GroupDef};

pub const MAX_ATTEMPTS: i32 = 3;
pub const MAIN_NAME: &str = "Database chính";
const SYSTEM_ERROR: &str = "Lỗi hệ thống, vui lòng thử lại.";

fn db_err(e: sqlx::Error) -> String {
    tracing::error!("lỗi cơ sở dữ liệu (chuyển dữ liệu): {e}");
    SYSTEM_ERROR.to_string()
}

/// One side of a move: `id` `None` = the main database.
#[derive(Clone)]
pub struct Endpoint {
    pub id: Option<Uuid>,
    pub name: String,
    pub pool: PgPool,
    pub timeout_secs: i32,
}

/// The main pool or the pool of an extra database (from its stored address, never shown).
pub async fn endpoint(main: &PgPool, id: Option<Uuid>) -> Result<Endpoint, String> {
    let Some(id) = id else {
        return Ok(Endpoint { id: None, name: MAIN_NAME.to_string(), pool: main.clone(), timeout_secs: super::store::main_timeout(main).await });
    };
    let row: Option<(String, String, i32)> = sqlx::query_as("SELECT name, url, timeout_secs FROM data_databases WHERE id = $1")
        .bind(id)
        .fetch_optional(main)
        .await
        .map_err(db_err)?;
    let Some((name, raw, secs)) = row else {
        return Err("Database không còn trong danh sách. Tải lại trang.".to_string());
    };
    let pool = routing::extra_pool(id, &raw, secs)?;
    Ok(Endpoint { id: Some(id), name, pool, timeout_secs: secs })
}

/// Where a group is now (from `data_group_locations`; no row = main, no old copy).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Location {
    pub database_id: Option<Uuid>,
    pub old_kept: bool,
    pub old_database_id: Option<Uuid>,
    pub transfer_id: Option<Uuid>,
}

pub async fn location(main: &PgPool, code: &str) -> Result<Location, String> {
    let row: Option<(Option<Uuid>, bool, Option<Uuid>, Option<Uuid>)> =
        sqlx::query_as("SELECT database_id, old_kept, old_database_id, transfer_id FROM data_group_locations WHERE code = $1")
            .bind(code)
            .fetch_optional(main)
            .await
            .map_err(db_err)?;
    Ok(row.map(|(database_id, old_kept, old_database_id, transfer_id)| Location { database_id, old_kept, old_database_id, transfer_id }).unwrap_or_default())
}

pub async fn locations(main: &PgPool) -> Result<HashMap<String, Location>, String> {
    let rows: Vec<(String, Option<Uuid>, bool, Option<Uuid>, Option<Uuid>)> =
        sqlx::query_as("SELECT code, database_id, old_kept, old_database_id, transfer_id FROM data_group_locations")
            .fetch_all(main)
            .await
            .map_err(db_err)?;
    Ok(rows
        .into_iter()
        .map(|(c, database_id, old_kept, old_database_id, transfer_id)| (c, Location { database_id, old_kept, old_database_id, transfer_id }))
        .collect())
}

/// One stored move (row of `data_transfers`).
#[derive(Clone, Debug)]
pub struct TransferRow {
    pub id: Uuid,
    pub group_code: String,
    pub from_database_id: Option<Uuid>,
    pub to_database_id: Option<Uuid>,
    pub from_name: String,
    pub to_name: String,
    pub status: String,
    pub step: String,
    pub attempt: i32,
    pub rows_total: i64,
    pub rows_done: i64,
    pub bytes: i64,
    pub missing: Vec<i64>,
    pub error_code: String,
    pub error_text: String,
    /// `dd/mm/yyyy HH:MM` (VN time).
    pub started_at: String,
    /// `dd/mm/yyyy HH:MM`, empty while running.
    pub finished_at: String,
    pub target_ready: bool,
    pub cleaned: bool,
}

const TRANSFER_COLS: &str = "id, group_code, from_database_id, to_database_id, from_name, to_name, status, step, attempt, \
     rows_total, rows_done, bytes, missing, COALESCE(error_code, '') AS error_code, COALESCE(error_text, '') AS error_text, \
     to_char(started_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') AS started_at, \
     COALESCE(to_char(finished_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), '') AS finished_at, target_ready, cleaned";

#[derive(sqlx::FromRow)]
struct RawTransfer {
    id: Uuid,
    group_code: String,
    from_database_id: Option<Uuid>,
    to_database_id: Option<Uuid>,
    from_name: String,
    to_name: String,
    status: String,
    step: String,
    attempt: i32,
    rows_total: i64,
    rows_done: i64,
    bytes: i64,
    missing: serde_json::Value,
    error_code: String,
    error_text: String,
    started_at: String,
    finished_at: String,
    target_ready: bool,
    cleaned: bool,
}

fn to_row(r: RawTransfer) -> TransferRow {
    TransferRow {
        id: r.id,
        group_code: r.group_code,
        from_database_id: r.from_database_id,
        to_database_id: r.to_database_id,
        from_name: r.from_name,
        to_name: r.to_name,
        status: r.status,
        step: r.step,
        attempt: r.attempt,
        rows_total: r.rows_total,
        rows_done: r.rows_done,
        bytes: r.bytes,
        missing: r.missing.as_array().map(|a| a.iter().filter_map(|v| v.as_i64()).collect()).unwrap_or_default(),
        error_code: r.error_code,
        error_text: r.error_text,
        started_at: r.started_at,
        finished_at: r.finished_at,
        target_ready: r.target_ready,
        cleaned: r.cleaned,
    }
}

/// Last move of every group (newest first per group).
pub async fn last_transfers(main: &PgPool) -> Result<HashMap<String, TransferRow>, String> {
    let rows: Vec<RawTransfer> = sqlx::query_as(&format!(
        "SELECT DISTINCT ON (group_code) {TRANSFER_COLS} FROM data_transfers ORDER BY group_code, n DESC"
    ))
    .fetch_all(main)
    .await
    .map_err(db_err)?;
    Ok(rows.into_iter().map(to_row).map(|r| (r.group_code.clone(), r)).collect())
}

pub async fn last_transfer(main: &PgPool, code: &str) -> Result<Option<TransferRow>, String> {
    let row: Option<RawTransfer> = sqlx::query_as(&format!(
        "SELECT {TRANSFER_COLS} FROM data_transfers WHERE group_code = $1 ORDER BY n DESC LIMIT 1"
    ))
    .bind(code)
    .fetch_optional(main)
    .await
    .map_err(db_err)?;
    Ok(row.map(to_row))
}

/// `E-YYYYMMDD-HHMM-XXXX`: failure time (VN) + first 4 hex digits of the move id (searchable in `data_transfers`).
pub fn error_code(at: chrono::NaiveDateTime, id: Uuid) -> String {
    let hex: String = id.simple().to_string().chars().take(4).collect::<String>().to_uppercase();
    format!("E-{}-{hex}", at.format("%Y%m%d-%H%M"))
}

fn now_vn() -> chrono::NaiveDateTime {
    (chrono::Utc::now() + chrono::Duration::hours(7)).naive_utc()
}

/// "Kiểm tra đủ" result text: `[9, 9, 9]` → "lần 1 thiếu 9 dòng · lần 2 thiếu 9 dòng · lần 3 thiếu 9 dòng".
pub fn missing_text(missing: &[i64]) -> String {
    missing
        .iter()
        .enumerate()
        .map(|(i, n)| if *n >= 0 { format!("lần {} thiếu {} dòng", i + 1, n) } else { format!("lần {} thừa {} dòng", i + 1, -n) })
        .collect::<Vec<_>>()
        .join(" · ")
}

// ---------------------------------------------------------------- checks before a move

/// What "Chuyển dữ liệu" shows once a target is chosen.
#[derive(Clone, Debug)]
pub struct Preview {
    pub group_bytes: i64,
    pub from_name: String,
    pub to_name: String,
    pub target_used: i64,
    pub target_limit: Option<i64>,
    /// `false` = not enough room (the start button is refused too).
    pub fits: bool,
}

fn movable(code: &str) -> Result<&'static GroupDef, String> {
    let Some(def) = group(code) else {
        return Err("Không có nhóm dữ liệu này.".to_string());
    };
    if let Some(why) = move_block(code) {
        return Err(why.to_string());
    }
    Ok(def)
}

/// Sum of the group's table sizes on `pool`.
pub async fn group_bytes(pool: &PgPool, def: &GroupDef) -> Result<i64, String> {
    let sizes = groups::table_sizes(pool).await?;
    Ok(def.tables.iter().map(|t| sizes.get(*t).copied().unwrap_or(0)).sum())
}

/// Rows of each table of the group on `pool` (a missing table counts 0).
pub async fn row_counts(pool: &PgPool, def: &GroupDef) -> Result<Vec<i64>, sqlx::Error> {
    let mut out = Vec::new();
    for t in def.tables {
        let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.' || quote_ident($1))::text").bind(t).fetch_one(pool).await?;
        let n: i64 = if exists.is_some() { sqlx::query_scalar(&format!("SELECT count(*) FROM public.\"{t}\"")).fetch_one(pool).await? } else { 0 };
        out.push(n);
    }
    Ok(out)
}

/// Checks shared by the preview and the start. Returns (definition, location, source, target).
async fn prepare(main: &PgPool, code: &str, to: Option<Uuid>) -> Result<(&'static GroupDef, Location, Endpoint, Endpoint), String> {
    let def = movable(code)?;
    let loc = location(main, code).await?;
    if loc.old_kept {
        return Err("Nhóm này còn bản cũ chờ kiểm tra. Bấm \"Đã kiểm tra, xóa bản cũ\" trước khi chuyển tiếp.".to_string());
    }
    if routing::is_moving(code) || last_transfer(main, code).await?.is_some_and(|t| t.status == "running") {
        return Err("Nhóm này đang chuyển dữ liệu.".to_string());
    }
    if let Some((lookup, _)) = routing::blocked(code) {
        return Err(format!(
            "Nhóm này đang chỉ xem vì chưa cập nhật được cấu trúc dữ liệu (mã tra cứu {lookup}). Sửa lỗi rồi khởi động lại máy chủ trước khi chuyển."
        ));
    }
    if loc.database_id == to {
        return Err("Nhóm đang ở database này rồi. Chọn database khác.".to_string());
    }
    if let Some(id) = to {
        one_group_per_extra(main, code, id).await?;
    }
    let from = endpoint(main, loc.database_id).await?;
    let target = endpoint(main, to).await?;
    Ok((def, loc, from, target))
}

/// A4 (b) và A3 (b), người dùng chọn 20/12/2026: mỗi database phụ chỉ giữ một nhóm (kể cả bản cũ chờ kiểm tra, kể cả
/// nhóm đang chuyển tới). Database chính không tính.
async fn one_group_per_extra(main: &PgPool, code: &str, id: Uuid) -> Result<(), String> {
    let names = groups::names(main).await?;
    for (other, l) in locations(main).await? {
        if other == code {
            continue;
        }
        if l.database_id == Some(id) || (l.old_kept && l.old_database_id == Some(id)) {
            return Err(format!(
                "Database này đang giữ nhóm \"{}\". Mỗi database phụ chỉ giữ một nhóm: chọn database khác hoặc thêm database mới ở mục C.",
                groups::shown_name(&other, &names)
            ));
        }
    }
    let running: Option<String> = sqlx::query_scalar("SELECT group_code FROM data_transfers WHERE status = 'running' AND to_database_id = $1 AND group_code <> $2 LIMIT 1")
        .bind(id)
        .bind(code)
        .fetch_optional(main)
        .await
        .map_err(db_err)?;
    if let Some(other) = running {
        return Err(format!("Đang chuyển nhóm \"{}\" tới database này. Mỗi database phụ chỉ giữ một nhóm.", groups::shown_name(&other, &names)));
    }
    Ok(())
}

pub async fn preview(main: &PgPool, code: &str, to: Option<Uuid>) -> Result<Preview, String> {
    let (def, _, from, target) = prepare(main, code, to).await?;
    let group_bytes = group_bytes(&from.pool, def).await?;
    let p = probe::probe_pool(&target.pool, probe::timeout(target.timeout_secs)).await.map_err(|e| format!("\"{}\": {e}", target.name))?;
    let fits = p.limit_bytes.is_none_or(|l| p.used_bytes.saturating_add(group_bytes) <= l);
    Ok(Preview { group_bytes, from_name: from.name, to_name: target.name, target_used: p.used_bytes, target_limit: p.limit_bytes, fits })
}

// ---------------------------------------------------------------- start / retry

/// "Bắt đầu chuyển": stores the move, writes the change log, starts the work in the background. Ok = move id.
pub async fn start(main: &PgPool, actor: Option<Uuid>, code: &str, to: Option<Uuid>) -> Result<Uuid, String> {
    let (def, loc, from, target) = prepare(main, code, to).await?;
    let pv = preview(main, code, to).await?;
    if !pv.fits {
        return Err(format!("\"{}\" không đủ chỗ cho nhóm này. Chọn database khác hoặc dọn bớt dữ liệu.", target.name));
    }
    // a partial copy left by a failed move (restart, lost connection) is removed first, if it is on this target
    if let Some(prev) = last_transfer(main, code).await? {
        if prev.status == "failed" && prev.target_ready && !prev.cleaned && prev.to_database_id == to {
            clear_copy(main, def, &prev, &target).await?;
        }
    }
    let names = groups::names(main).await?;
    let group_name = groups::shown_name(code, &names);
    let mut tx = main.begin().await.map_err(db_err)?;
    let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO data_transfers (group_code, from_database_id, to_database_id, from_name, to_name, bytes, started_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(code)
    .bind(from.id)
    .bind(target.id)
    .bind(&from.name)
    .bind(&target.name)
    .bind(pv.group_bytes)
    .bind(actor)
    .fetch_one(&mut *tx)
    .await;
    let id = match inserted {
        Ok(id) => id,
        Err(e) if e.as_database_error().and_then(|d| d.constraint()) == Some("data_transfers_running_uq") => {
            return Err("Nhóm này đang chuyển dữ liệu.".to_string());
        }
        Err(e) => return Err(db_err(e)),
    };
    audit(
        &mut tx,
        actor,
        id,
        "UPDATE",
        format!("Bắt đầu chuyển dữ liệu nhóm \"{group_name}\" (mã {code}): {} → {}", from.name, target.name),
        Some(serde_json::json!({ "code": code, "database": from.name })),
        Some(serde_json::json!({ "code": code, "database": target.name })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    let main = main.clone();
    let code = code.to_string();
    tokio::spawn(async move { run(main, id, code, group_name, def, loc, from, target, actor).await });
    Ok(id)
}

/// "Thử lại" of the error box: same target as the last failed move.
pub async fn retry(main: &PgPool, actor: Option<Uuid>, code: &str) -> Result<Uuid, String> {
    let Some(prev) = last_transfer(main, code).await? else {
        return Err("Nhóm này chưa có lần chuyển nào để thử lại.".to_string());
    };
    if prev.status != "failed" {
        return Err("Lần chuyển gần nhất không lỗi, không cần thử lại.".to_string());
    }
    start(main, actor, code, prev.to_database_id).await
}

// ---------------------------------------------------------------- the work

enum Failure {
    /// Counts still differ after every attempt (one number per attempt, positive = rows missing).
    Missing(Vec<i64>),
    /// Any other stop: sentence for the user (no address).
    Other(String),
}

impl From<sqlx::Error> for Failure {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!("chuyển dữ liệu: {e}");
        Failure::Other(probe::error_text(&e))
    }
}

#[allow(clippy::too_many_arguments)]
async fn run(
    main: PgPool,
    id: Uuid,
    code: String,
    group_name: String,
    def: &'static GroupDef,
    loc: Location,
    from: Endpoint,
    target: Endpoint,
    actor: Option<Uuid>,
) {
    // waits for writes already running, then refuses new ones until this function returns
    let gate = routing::lock_writes(&code).await;
    let _ = loc;
    // boxed as `Send` here: works around rust-lang/rust#100013 (spawn cannot prove it through the nested futures)
    let work: std::pin::Pin<Box<dyn std::future::Future<Output = Result<(Transaction<'static, Postgres>, i64), Failure>> + Send + '_>> =
        Box::pin(copy_and_check(&main, id, def, &from, &target));
    let result = work.await;
    match result {
        Ok((src_tx, total)) => {
            if let Err(e) = switch(&main, id, &code, &group_name, &from, &target, actor, total).await {
                let _ = src_tx.rollback().await;
                fail(&main, id, &code, &group_name, def, &from, &target, actor, Failure::Other(e)).await;
            } else {
                // the old copy was locked until the group pointed at the target
                let _ = src_tx.rollback().await;
                // Phần 2 (G1 b): bản sao tra cứu thiết bị tạo lại trên database mới từ Danh sách; kiểm dữ liệu lệch (B8 a)
                super::lookup::arrange(&main).await;
                super::checks::check_links(&main).await;
            }
        }
        Err(f) => fail(&main, id, &code, &group_name, def, &from, &target, actor, f).await,
    }
    drop(gate);
}

async fn progress(main: &PgPool, id: Uuid, step: &str, attempt: i32, rows_done: i64) {
    if let Err(e) = sqlx::query("UPDATE data_transfers SET step = $2, attempt = $3, rows_done = $4 WHERE id = $1 AND status = 'running'")
        .bind(id)
        .bind(step)
        .bind(attempt)
        .bind(rows_done)
        .execute(main)
        .await
    {
        tracing::error!("chuyển dữ liệu: ghi tiến độ: {e}");
    }
}

/// Test hooks, only in debug builds (never in the release build that runs on Render): `CHUYEN_DU_LIEU_GIA_LAP`
/// holds `thieu` (each count check sees 9 rows missing) and/or `cham` (waits 1.5 s per table, to watch the progress).
fn simulated(word: &str) -> bool {
    cfg!(debug_assertions) && std::env::var("CHUYEN_DU_LIEU_GIA_LAP").is_ok_and(|v| v.split(',').any(|w| w.trim() == word))
}

async fn slow_down() {
    if simulated("cham") {
        tokio::time::sleep(Duration::from_millis(1500)).await;
    }
}

/// Copy + count, up to `MAX_ATTEMPTS`. Ok = the still-open snapshot of the source (it keeps the source tables locked
/// against writes from any other program until the group points at the target) and the number of rows.
async fn copy_and_check(
    main: &PgPool,
    id: Uuid,
    def: &'static GroupDef,
    from: &Endpoint,
    target: &Endpoint,
) -> Result<(Transaction<'static, Postgres>, i64), Failure> {
    let tables: Vec<&'static str> = def.tables.to_vec();
    let mut src = from.pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ").execute(&mut *src).await?;
    let list = tables.iter().map(|t| format!("public.\"{t}\"")).collect::<Vec<_>>().join(", ");
    sqlx::query(&format!("LOCK TABLE {list} IN SHARE MODE")).execute(&mut *src).await?;
    let mut src_counts = Vec::new();
    for t in &tables {
        let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM public.\"{t}\"")).fetch_one(&mut *src).await?;
        src_counts.push(n);
    }
    let total: i64 = src_counts.iter().sum();
    sqlx::query("UPDATE data_transfers SET rows_total = $2 WHERE id = $1").bind(id).bind(total).execute(main).await?;

    let order = sendable(copy_order(&mut src, &tables)).await?;
    let columns = sendable(copy_columns(&mut src, &tables)).await?;
    sendable(prepare_target(main, id, def, &mut src, &tables, target)).await?;

    let mut missing = Vec::new();
    for attempt in 1..=MAX_ATTEMPTS {
        progress(main, id, "copy", attempt, 0).await;
        if attempt > 1 {
            truncate(&target.pool, &tables).await?;
        }
        let mut done = 0i64;
        for t in &order {
            slow_down().await;
            let cols = &columns[*t];
            let n = sendable(copy_table(&mut src, &target.pool, t, cols)).await?;
            done += n as i64;
            progress(main, id, "copy", attempt, done).await;
        }
        sendable(reset_sequences(&target.pool, &tables)).await?;
        progress(main, id, "verify", attempt, 0).await;
        let mut counted = 0i64;
        for t in &tables {
            slow_down().await;
            let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM public.\"{t}\"")).fetch_one(&target.pool).await?;
            counted += n;
            progress(main, id, "verify", attempt, counted).await;
        }
        if simulated("thieu") {
            counted -= 9;
        }
        let diff = total - counted;
        if diff == 0 && !tables.is_empty() {
            return Ok((src, total));
        }
        missing.push(diff);
        sqlx::query("UPDATE data_transfers SET missing = $2 WHERE id = $1").bind(id).bind(serde_json::json!(missing)).execute(main).await?;
    }
    Err(Failure::Missing(missing))
}

/// Boxes a future as `Send` where it is made: works around rust-lang/rust#100013 (`tokio::spawn` cannot prove `Send`
/// through these nested database futures).
fn sendable<'a, T>(f: impl std::future::Future<Output = T> + Send + 'a) -> std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>> {
    Box::pin(f)
}

/// Order that copies a referenced table before the tables pointing at it (foreign keys inside the group).
async fn copy_order(src: &mut PgConnection, tables: &[&'static str]) -> Result<Vec<&'static str>, sqlx::Error> {
    let refs: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.relname::text, r.relname::text FROM pg_constraint k \
         JOIN pg_class c ON c.oid = k.conrelid JOIN pg_class r ON r.oid = k.confrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE k.contype = 'f' AND n.nspname = 'public' AND c.relname = ANY($1) AND r.relname = ANY($1) AND c.oid <> r.oid",
    )
    .bind(tables.iter().map(|t| t.to_string()).collect::<Vec<_>>())
    .fetch_all(&mut *src)
    .await?;
    Ok(order_tables(tables, &refs))
}

/// Pure: tables in an order where each table comes after the tables it references (`refs` = (table, referenced)).
pub fn order_tables(tables: &[&'static str], refs: &[(String, String)]) -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    let mut left: Vec<&str> = tables.to_vec();
    while !left.is_empty() {
        let pos = left
            .iter()
            .position(|t| refs.iter().filter(|(a, _)| a == t).all(|(_, b)| out.contains(&b.as_str()) || !left.contains(&b.as_str())))
            .unwrap_or(0); // a cycle: copy in the listed order (the count check still runs)
        out.push(left.remove(pos));
    }
    out
}

/// Columns copied for each table (generated columns are computed again by the target).
async fn copy_columns(src: &mut PgConnection, tables: &[&'static str]) -> Result<HashMap<String, Vec<String>>, sqlx::Error> {
    let mut out = HashMap::new();
    for t in tables {
        let cols: Vec<String> = sqlx::query_scalar(
            "SELECT quote_ident(attname) FROM pg_attribute WHERE attrelid = to_regclass('public.' || quote_ident($1)) \
             AND attnum > 0 AND NOT attisdropped AND attgenerated = '' ORDER BY attnum",
        )
        .bind(t)
        .fetch_all(&mut *src)
        .await?;
        out.insert(t.to_string(), cols);
    }
    Ok(out)
}

async fn copy_table(src: &mut PgConnection, target: &PgPool, table: &str, cols: &[String]) -> Result<u64, Failure> {
    let cols = cols.join(", ");
    let mut conn = target.acquire().await?;
    let mut sink = conn.copy_in_raw(&format!("COPY public.\"{table}\" ({cols}) FROM STDIN")).await?;
    let mut stream = src.copy_out_raw(&format!("COPY public.\"{table}\" ({cols}) TO STDOUT")).await?;
    loop {
        match stream.try_next().await {
            Ok(Some(chunk)) => {
                if let Err(e) = sink.send(chunk).await {
                    drop(stream);
                    let _ = sink.abort("lỗi khi chép").await;
                    return Err(e.into());
                }
            }
            Ok(None) => break,
            Err(e) => {
                drop(stream);
                let _ = sink.abort("lỗi khi đọc bản gốc").await;
                return Err(e.into());
            }
        }
    }
    drop(stream);
    Ok(sink.finish().await?)
}

/// Sequences of the copied tables continue after the largest copied id (new rows never reuse an id).
async fn reset_sequences(target: &PgPool, tables: &[&str]) -> Result<(), sqlx::Error> {
    for t in tables {
        let serials: Vec<(String, String)> = sqlx::query_as(
            "SELECT quote_ident(a.attname), pg_get_serial_sequence('public.' || quote_ident($1), a.attname) FROM pg_attribute a \
             WHERE a.attrelid = to_regclass('public.' || quote_ident($1)) AND a.attnum > 0 AND NOT a.attisdropped \
             AND pg_get_serial_sequence('public.' || quote_ident($1), a.attname) IS NOT NULL",
        )
        .bind(t)
        .fetch_all(target)
        .await?;
        for (col, seq) in serials {
            sqlx::query(&format!("SELECT setval($1, COALESCE((SELECT max({col}) FROM public.\"{t}\"), 0) + 1, false)"))
                .bind(seq)
                .execute(target)
                .await?;
        }
    }
    Ok(())
}

async fn truncate(pool: &PgPool, tables: &[&str]) -> Result<(), sqlx::Error> {
    let list = tables.iter().map(|t| format!("public.\"{t}\"")).collect::<Vec<_>>().join(", ");
    sqlx::query(&format!("TRUNCATE {list}")).execute(pool).await?;
    Ok(())
}

/// The target gets the group's tables with the source's structure (columns, keys, indexes, triggers) and the group's
/// rows of `_nhom_migrations`, in one transaction. Extra database: none of the group's tables may exist. Main database:
/// tables of the group that are there must be empty; they are dropped and made again (they may miss newer updates).
async fn prepare_target(
    main: &PgPool,
    id: Uuid,
    def: &GroupDef,
    src: &mut PgConnection,
    tables: &[&'static str],
    target: &Endpoint,
) -> Result<(), Failure> {
    let counts = row_counts(&target.pool, def).await?;
    let present: Vec<String> = {
        let mut v = Vec::new();
        for t in tables {
            let e: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.' || quote_ident($1))::text").bind(t).fetch_one(&target.pool).await?;
            if e.is_some() {
                v.push(t.to_string());
            }
        }
        v
    };
    const MAIN_NOT_EMPTY: &str = "Database chính vẫn còn dữ liệu của nhóm này. Xóa bản cũ trước rồi chuyển lại.";
    if target.id.is_none() {
        if counts.iter().any(|n| *n > 0) {
            return Err(Failure::Other(MAIN_NOT_EMPTY.to_string()));
        }
    } else if !present.is_empty() {
        return Err(Failure::Other(format!(
            "\"{}\" đã có bảng {} (không phải do app tạo trong lần chuyển này). App không xóa bảng có sẵn: chọn database khác.",
            target.name,
            present.join(", ")
        )));
    }
    let ddl = sendable(schema_sql(src, tables)).await?;
    let done = sendable(group_migrations::records(src, def.code)).await?;
    let mut tx = target.pool.begin().await?;
    if !present.is_empty() {
        // main database only: empty tables of the group (checked again under the lock), made again below
        let list = present.iter().map(|t| format!("public.\"{t}\"")).collect::<Vec<_>>().join(", ");
        sqlx::query(&format!("LOCK TABLE {list} IN ACCESS EXCLUSIVE MODE")).execute(&mut *tx).await?;
        for t in &present {
            let any: bool = sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM public.\"{t}\")")).fetch_one(&mut *tx).await?;
            if any {
                return Err(Failure::Other(MAIN_NOT_EMPTY.to_string()));
            }
        }
        sqlx::query(&format!("DROP TABLE {list}")).execute(&mut *tx).await?;
    }
    for stmt in ddl {
        sqlx::query(&stmt).persistent(false).execute(&mut *tx).await?;
    }
    group_migrations::ensure_table(&mut *tx).await?;
    sqlx::query("DELETE FROM _nhom_migrations WHERE nhom = $1").bind(def.code).execute(&mut *tx).await?;
    for (version, name, checksum, at) in done {
        sqlx::query("INSERT INTO _nhom_migrations (nhom, version, ten, checksum, chay_luc) VALUES ($1, $2, $3, $4, $5)")
            .bind(def.code)
            .bind(version)
            .bind(name)
            .bind(checksum)
            .bind(at)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    sqlx::query("UPDATE data_transfers SET target_ready = TRUE WHERE id = $1").bind(id).execute(main).await?;
    Ok(())
}

/// DDL that rebuilds the group's tables (as they are now on the source) on an empty database, in order: sequences,
/// tables, sequence owners, keys and checks, foreign keys, indexes, trigger functions, triggers.
async fn schema_sql(src: &mut PgConnection, tables: &[&'static str]) -> Result<Vec<String>, sqlx::Error> {
    let mut seqs = Vec::new();
    let mut creates = Vec::new();
    let mut owners = Vec::new();
    let mut keys = Vec::new();
    let mut fkeys = Vec::new();
    let mut indexes = Vec::new();
    let mut funcs: Vec<String> = Vec::new();
    let mut triggers = Vec::new();
    for t in tables {
        let rel = format!("public.\"{t}\"");
        // sequences owned by a serial column (identity columns make their own)
        let owned: Vec<(String, String)> = sqlx::query_as(
            "SELECT quote_ident(s.relname), quote_ident(a.attname) FROM pg_depend d \
             JOIN pg_class s ON s.oid = d.objid AND s.relkind = 'S' \
             JOIN pg_attribute a ON a.attrelid = d.refobjid AND a.attnum = d.refobjsubid \
             WHERE d.refobjid = to_regclass($1) AND d.deptype = 'a'",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        for (seq, col) in owned {
            seqs.push(format!("CREATE SEQUENCE public.{seq}"));
            owners.push(format!("ALTER SEQUENCE public.{seq} OWNED BY {rel}.{col}"));
        }
        // Phần 2: sequences a column default uses without owning them (mã phiếu `SC-YYYY-NNNNNN`): created if missing,
        // set to the source's current value (writes are blocked during the move, so the value is stable)
        let free: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT quote_ident(s.relname) FROM pg_attrdef ad \
             JOIN pg_depend d ON d.classid = 'pg_attrdef'::regclass AND d.objid = ad.oid \
             JOIN pg_class s ON s.oid = d.refobjid AND s.relkind = 'S' \
             WHERE ad.adrelid = to_regclass($1) \
             AND NOT EXISTS (SELECT 1 FROM pg_depend o WHERE o.objid = s.oid AND o.deptype = 'a')",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        for seq in free {
            let (value, called): (i64, bool) =
                sqlx::query_as(&format!("SELECT last_value, is_called FROM public.{seq}")).fetch_one(&mut *src).await?;
            seqs.push(format!("CREATE SEQUENCE IF NOT EXISTS public.{seq}"));
            seqs.push(format!("SELECT setval('public.{seq}', {value}, {called})"));
        }
        // Phần 2: extensions the group's indexes need (`gin_trgm_ops` of pg_trgm on the equipment list)
        let exts: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT quote_ident(e.extname) FROM pg_index i \
             JOIN pg_opclass o ON o.oid = ANY(i.indclass::oid[]) \
             JOIN pg_depend d ON d.classid = 'pg_opclass'::regclass AND d.objid = o.oid AND d.deptype = 'e' \
             JOIN pg_extension e ON e.oid = d.refobjid \
             WHERE i.indrelid = to_regclass($1)",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        for e in exts {
            let stmt = format!("CREATE EXTENSION IF NOT EXISTS {e}");
            if !seqs.contains(&stmt) {
                seqs.insert(0, stmt);
            }
        }
        let cols: Vec<(String, String, bool, Option<String>, String, String)> = sqlx::query_as(
            "SELECT quote_ident(a.attname), format_type(a.atttypid, a.atttypmod), a.attnotnull, pg_get_expr(d.adbin, d.adrelid), \
                    a.attidentity::text, a.attgenerated::text \
             FROM pg_attribute a LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
             WHERE a.attrelid = to_regclass($1) AND a.attnum > 0 AND NOT a.attisdropped ORDER BY a.attnum",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        let defs: Vec<String> = cols
            .into_iter()
            .map(|(name, ty, not_null, default, identity, generated)| {
                let mut s = format!("{name} {ty}");
                if identity == "a" {
                    s.push_str(" GENERATED ALWAYS AS IDENTITY");
                } else if identity == "d" {
                    s.push_str(" GENERATED BY DEFAULT AS IDENTITY");
                } else if generated == "s" {
                    s.push_str(&format!(" GENERATED ALWAYS AS ({}) STORED", default.unwrap_or_default()));
                } else if let Some(d) = default {
                    s.push_str(&format!(" DEFAULT {d}"));
                }
                if not_null {
                    s.push_str(" NOT NULL");
                }
                s
            })
            .collect();
        creates.push(format!("CREATE TABLE {rel} (\n    {}\n)", defs.join(",\n    ")));
        let cons: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT quote_ident(conname), pg_get_constraintdef(oid), contype::text FROM pg_constraint \
             WHERE conrelid = to_regclass($1) AND contype IN ('p', 'u', 'c', 'x', 'f') ORDER BY contype, conname",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        for (name, def, kind) in cons {
            let s = format!("ALTER TABLE {rel} ADD CONSTRAINT {name} {def}");
            if kind == "f" { fkeys.push(s) } else { keys.push(s) }
        }
        let idx: Vec<String> = sqlx::query_scalar(
            "SELECT pg_get_indexdef(i.indexrelid) FROM pg_index i WHERE i.indrelid = to_regclass($1) \
             AND NOT EXISTS (SELECT 1 FROM pg_constraint c WHERE c.conindid = i.indexrelid AND c.conrelid = i.indrelid) \
             ORDER BY i.indexrelid",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        indexes.extend(idx);
        let trg: Vec<(String, String)> = sqlx::query_as(
            "SELECT pg_get_functiondef(t.tgfoid), pg_get_triggerdef(t.oid) FROM pg_trigger t \
             WHERE t.tgrelid = to_regclass($1) AND NOT t.tgisinternal ORDER BY t.tgname",
        )
        .bind(&rel)
        .fetch_all(&mut *src)
        .await?;
        for (f, tg) in trg {
            if !funcs.contains(&f) {
                funcs.push(f);
            }
            triggers.push(tg);
        }
    }
    Ok([seqs, creates, owners, keys, fkeys, indexes, funcs, triggers].concat())
}

/// Removes a copy of the group from `db` (main or extra database): drops the group's tables and deletes the group's
/// rows of `_nhom_migrations` there, in one transaction. Never on the database the group lives on now.
async fn remove_copy(main: &PgPool, def: &GroupDef, db: &Endpoint, allow_old: bool) -> Result<(), String> {
    let loc = location(main, def.code).await?;
    if loc.database_id == db.id {
        return Err("Không xóa: nhóm đang đọc, ghi trên database này.".to_string());
    }
    if loc.old_kept && loc.old_database_id == db.id && !allow_old {
        return Err("Không xóa: đây là bản cũ đang chờ kiểm tra.".to_string());
    }
    let list = def.tables.iter().map(|t| format!("public.\"{t}\"")).collect::<Vec<_>>().join(", ");
    let res: Result<(), sqlx::Error> = async {
        let mut tx = db.pool.begin().await?;
        sqlx::query(&format!("DROP TABLE IF EXISTS {list}")).execute(&mut *tx).await?;
        let has: Option<String> = sqlx::query_scalar("SELECT to_regclass('public._nhom_migrations')::text").fetch_one(&mut *tx).await?;
        if has.is_some() {
            sqlx::query("DELETE FROM _nhom_migrations WHERE nhom = $1").bind(def.code).execute(&mut *tx).await?;
        }
        tx.commit().await
    }
    .await;
    res.map_err(|e| {
        tracing::error!("chuyển dữ liệu: xóa bản chép: {e}");
        format!("Không xóa được dữ liệu trên \"{}\": {}", db.name, probe::error_text(&e))
    })
}

/// Partial copy of a failed move (only if this move made the target ready).
async fn clear_copy(main: &PgPool, def: &GroupDef, t: &TransferRow, target: &Endpoint) -> Result<(), String> {
    if !t.target_ready || t.cleaned {
        return Ok(());
    }
    remove_copy(main, def, target, false).await?;
    sqlx::query("UPDATE data_transfers SET cleaned = TRUE WHERE id = $1").bind(t.id).execute(main).await.map_err(db_err)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn switch(
    main: &PgPool,
    id: Uuid,
    code: &str,
    group_name: &str,
    from: &Endpoint,
    target: &Endpoint,
    actor: Option<Uuid>,
    total: i64,
) -> Result<(), String> {
    sqlx::query("UPDATE data_transfers SET step = 'switch', rows_done = $2 WHERE id = $1").bind(id).bind(total).execute(main).await.map_err(db_err)?;
    let mut tx = main.begin().await.map_err(db_err)?;
    sqlx::query(
        "INSERT INTO data_group_locations (code, database_id, old_kept, old_database_id, transfer_id, moved_at, moved_by) \
         VALUES ($1, $2, TRUE, $3, $4, now(), $5) \
         ON CONFLICT (code) DO UPDATE SET database_id = EXCLUDED.database_id, old_kept = TRUE, \
             old_database_id = EXCLUDED.old_database_id, transfer_id = EXCLUDED.transfer_id, moved_at = now(), moved_by = EXCLUDED.moved_by",
    )
    .bind(code)
    .bind(target.id)
    .bind(from.id)
    .bind(id)
    .bind(actor)
    .execute(&mut *tx)
    .await
    .map_err(db_err)?;
    sqlx::query("UPDATE data_transfers SET status = 'done', step = 'end', rows_done = $2, finished_at = now() WHERE id = $1")
        .bind(id)
        .bind(total)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;
    audit(
        &mut tx,
        actor,
        id,
        "UPDATE",
        format!("Đã chuyển nhóm \"{group_name}\" (mã {code}) sang {} ({total} / {total} dòng); bản cũ giữ ở {}", target.name, from.name),
        Some(serde_json::json!({ "code": code, "database": from.name })),
        Some(serde_json::json!({ "code": code, "database": target.name, "rows": total })),
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    routing::set(code, target.id);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn fail(
    main: &PgPool,
    id: Uuid,
    code: &str,
    group_name: &str,
    def: &GroupDef,
    from: &Endpoint,
    target: &Endpoint,
    actor: Option<Uuid>,
    f: Failure,
) {
    let ecode = error_code(now_vn(), id);
    let text = match &f {
        Failure::Missing(m) => format!("Đã chép lại từ đầu {} lần, lần nào cũng thiếu: {}", m.len(), missing_text(m)),
        Failure::Other(s) => s.clone(),
    };
    // first the partial copy on the target goes (the group still points at its old database), then the move is
    // shown as failed, so "Thử lại" never meets a half copy
    if let Ok(Some(row)) = last_transfer(main, code).await {
        if row.id == id {
            if let Err(e) = clear_copy(main, def, &row, target).await {
                tracing::error!("chuyển dữ liệu {ecode}: chưa xóa được bản chép dở: {e}");
            }
        }
    }
    if let Err(e) = sqlx::query(
        "UPDATE data_transfers SET status = 'failed', finished_at = now(), error_code = $2, error_text = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(&ecode)
    .bind(&text)
    .execute(main)
    .await
    {
        tracing::error!("chuyển dữ liệu: ghi lỗi: {e}");
    }
    let summary = format!(
        "Chuyển dữ liệu nhóm \"{group_name}\" (mã {code}) {} → {} không thành công, nhóm vẫn ở {}. Mã tra cứu {ecode}",
        from.name, target.name, from.name
    );
    let mut ok = false;
    if let Ok(mut tx) = main.begin().await {
        let after = serde_json::json!({ "code": code, "error_code": ecode, "error": text });
        if audit(&mut tx, actor, id, "UPDATE", summary, None, Some(after)).await.is_ok() {
            ok = tx.commit().await.is_ok();
        }
    }
    if !ok {
        tracing::error!("chuyển dữ liệu {ecode}: chưa ghi được nhật ký thay đổi");
    }
}

// ---------------------------------------------------------------- restart

/// Startup, after migrations and before requests: a move still `running` was cut by a restart. It becomes failed
/// (the group was never switched, so it is still on its old database) and its partial copy is removed in the background.
pub async fn recover(main: &PgPool) -> Result<usize, sqlx::Error> {
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM data_transfers WHERE status = 'running'").fetch_all(main).await?;
    for id in &ids {
        let ecode = error_code(now_vn(), *id);
        sqlx::query(
            "UPDATE data_transfers SET status = 'failed', finished_at = now(), error_code = $2, \
             error_text = 'Máy chủ khởi động lại (hoặc tạm ngủ) giữa lúc chuyển nên việc chuyển dừng.' WHERE id = $1",
        )
        .bind(id)
        .bind(&ecode)
        .execute(main)
        .await?;
        sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
             SELECT NULL, 'data_group', id, 'UPDATE', \
                    'Chuyển dữ liệu nhóm mã ' || group_code || ' dừng vì máy chủ khởi động lại; nhóm vẫn ở ' || from_name || '. Mã tra cứu ' || $2 \
             FROM data_transfers WHERE id = $1",
        )
        .bind(id)
        .bind(&ecode)
        .execute(main)
        .await?;
    }
    let n = ids.len();
    if !ids.is_empty() {
        let main = main.clone();
        tokio::spawn(async move {
            for id in ids {
                let row: Option<RawTransfer> =
                    sqlx::query_as(&format!("SELECT {TRANSFER_COLS} FROM data_transfers WHERE id = $1")).bind(id).fetch_optional(&main).await.ok().flatten();
                let Some(row) = row.map(to_row) else { continue };
                let (Some(def), Ok(target)) = (group(&row.group_code), endpoint(&main, row.to_database_id).await) else { continue };
                if let Err(e) = clear_copy(&main, def, &row, &target).await {
                    tracing::error!("chuyển dữ liệu {}: chưa xóa được bản chép dở: {e}", row.error_code);
                }
            }
        });
    }
    Ok(n)
}

// ---------------------------------------------------------------- old copy

/// What "Xóa bản cũ" shows.
#[derive(Clone, Debug)]
pub struct OldCopy {
    pub old_name: String,
    pub old_bytes: i64,
    pub old_rows: i64,
    pub new_name: String,
    pub new_rows: i64,
    pub moved_at: String,
    /// Main/extra database use after removal (`None` when unknown).
    pub used_after: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn old_copy(main: &PgPool, code: &str) -> Result<OldCopy, String> {
    let def = group(code).ok_or_else(|| "Không có nhóm dữ liệu này.".to_string())?;
    let loc = location(main, code).await?;
    if !loc.old_kept {
        return Err("Nhóm này không còn bản cũ.".to_string());
    }
    let old = endpoint(main, loc.old_database_id).await?;
    let new = endpoint(main, loc.database_id).await?;
    let old_bytes = group_bytes(&old.pool, def).await?;
    let old_rows: i64 = row_counts(&old.pool, def).await.map_err(|e| format!("\"{}\": {}", old.name, probe::error_text(&e)))?.iter().sum();
    let new_rows: i64 = row_counts(&new.pool, def).await.map_err(|e| format!("\"{}\": {}", new.name, probe::error_text(&e)))?.iter().sum();
    let moved_at: String = sqlx::query_scalar(
        "SELECT to_char(moved_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') FROM data_group_locations WHERE code = $1",
    )
    .bind(code)
    .fetch_one(main)
    .await
    .map_err(db_err)?;
    let p = probe::probe_pool(&old.pool, probe::timeout(old.timeout_secs)).await.ok();
    Ok(OldCopy {
        old_name: old.name,
        old_bytes,
        old_rows,
        new_name: new.name,
        new_rows,
        moved_at,
        used_after: p.as_ref().map(|p| (p.used_bytes - old_bytes).max(0)),
        limit: p.and_then(|p| p.limit_bytes),
    })
}

/// "Xóa bản cũ" (after the box was ticked). Written to the change log; cannot be undone.
pub async fn delete_old(main: &PgPool, actor: Option<Uuid>, code: &str, checked: bool) -> Result<String, String> {
    if !checked {
        return Err("Tích \"Tôi đã kiểm tra…\" trước khi xóa bản cũ.".to_string());
    }
    let def = group(code).ok_or_else(|| "Không có nhóm dữ liệu này.".to_string())?;
    let loc = location(main, code).await?;
    if !loc.old_kept {
        return Err("Nhóm này không còn bản cũ.".to_string());
    }
    if routing::is_moving(code) {
        return Err("Nhóm này đang chuyển dữ liệu.".to_string());
    }
    let old = endpoint(main, loc.old_database_id).await?;
    let old_rows: i64 = row_counts(&old.pool, def).await.map_err(|e| format!("\"{}\": {}", old.name, probe::error_text(&e)))?.iter().sum();
    remove_copy(main, def, &old, true).await?;
    let names = groups::names(main).await?;
    let group_name = groups::shown_name(code, &names);
    let mut tx = main.begin().await.map_err(db_err)?;
    sqlx::query("UPDATE data_group_locations SET old_kept = FALSE, old_database_id = NULL WHERE code = $1")
        .bind(code)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;
    // back on the main database without an old copy = same as never moved
    sqlx::query("DELETE FROM data_group_locations WHERE code = $1 AND database_id IS NULL AND NOT old_kept")
        .bind(code)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;
    audit(
        &mut tx,
        actor,
        loc.transfer_id.unwrap_or_else(Uuid::nil),
        "DELETE",
        format!("Xóa bản cũ của nhóm \"{group_name}\" (mã {code}) trên {} ({old_rows} dòng)", old.name),
        Some(serde_json::json!({ "code": code, "database": old.name, "rows": old_rows })),
        None,
    )
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    Ok(format!("Đã xóa bản cũ của \"{group_name}\" trên {}.", old.name))
}

/// Section C: a database that holds a group, an old copy, or a move cannot be removed from the list.
pub async fn database_in_use(main: &PgPool, id: Uuid) -> Result<Option<String>, String> {
    let names = groups::names(main).await?;
    let locs = locations(main).await?;
    for (code, l) in &locs {
        let name = groups::shown_name(code, &names);
        if l.database_id == Some(id) {
            return Ok(Some(format!("Database đang giữ nhóm \"{name}\". Chuyển nhóm sang database khác trước.")));
        }
        if l.old_kept && l.old_database_id == Some(id) {
            return Ok(Some(format!("Database đang giữ bản cũ của nhóm \"{name}\". Xóa bản cũ trước.")));
        }
    }
    let running: Option<String> = sqlx::query_scalar(
        "SELECT group_code FROM data_transfers WHERE status = 'running' AND (from_database_id = $1 OR to_database_id = $1) LIMIT 1",
    )
    .bind(id)
    .fetch_optional(main)
    .await
    .map_err(db_err)?;
    if let Some(code) = running {
        return Ok(Some(format!("Đang chuyển nhóm \"{}\" qua database này.", groups::shown_name(&code, &names))));
    }
    Ok(None)
}

/// After a database was removed from the list.
pub fn forget_database(id: Uuid) {
    routing::forget_pool(id);
}

async fn audit(
    tx: &mut Transaction<'_, Postgres>,
    actor: Option<Uuid>,
    entity_id: Uuid,
    action: &str,
    summary: String,
    before: Option<serde_json::Value>,
    after: Option<serde_json::Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'data_group', $2, $3, $4, $5, $6)",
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
    fn error_codes_and_texts() {
        let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap().and_hms_opt(14, 24, 0).unwrap();
        let id = Uuid::parse_str("2c9d0000-0000-4000-8000-000000000000").unwrap();
        assert_eq!(error_code(at, id), "E-20261214-1424-2C9D");
        assert_eq!(missing_text(&[9, 9, 9]), "lần 1 thiếu 9 dòng · lần 2 thiếu 9 dòng · lần 3 thiếu 9 dòng");
        assert_eq!(missing_text(&[-2]), "lần 1 thừa 2 dòng");
    }

    #[test]
    fn referenced_tables_first() {
        let tables = ["events", "event_layouts", "banquet_events", "banquet_event_links", "processed_mails"];
        let refs = vec![("event_layouts".to_string(), "events".to_string()), ("banquet_event_links".to_string(), "events".to_string())];
        let order = order_tables(&tables, &refs);
        assert_eq!(order.len(), 5);
        let pos = |t: &str| order.iter().position(|x| *x == t).unwrap();
        assert!(pos("events") < pos("event_layouts") && pos("events") < pos("banquet_event_links"));
        // listed after its referrer: still copied first
        let order = order_tables(&["b", "a"], &[("b".to_string(), "a".to_string())]);
        assert_eq!(order, vec!["a", "b"]);
    }
}

#[cfg(test)]
#[path = "transfer_tests.rs"]
mod transfer_tests;
