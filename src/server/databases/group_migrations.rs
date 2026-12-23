//! Mục D, khung 1: structure updates per data group (`migrations_nhom/<group code>/NNNN_name.sql`).
//!
//! - `migrations/` (sqlx) is for the control part only (main database). The tables of a group that has a folder in
//!   `migrations_nhom/` change only through that folder, because the group may live on an extra database.
//! - Every database (main or extra) lists the group updates run on it in `_nhom_migrations` (`TABLE_SQL`; on the main
//!   database made by migration 0034, on an extra database made here when needed).
//! - Update 1 of a group that existed before `migrations_nhom/` (tiec, ho_so: tables made by `migrations/`) is the
//!   structure the group had when this started: its file holds only comments and nothing runs; it is recorded only when
//!   the database holding the group has every table of the group (missing table = error).
//! - Update 1 of a NEW group (kho_cc_dc, so_lieu_nang_luong; user choice 11a) makes the tables: the file runs like any other update
//!   (`is_comment_only` tells the two kinds apart; test `bundled_files_are_well_formed`).
//! - Startup (`run_all`, after `routing::load`): on the database HOLDING each group, the updates not run yet run in
//!   order, each in its own transaction together with its row in `_nhom_migrations`; updates already run must have the
//!   same checksum (sha256 of the file). Any error (checksum, SQL, connection): the app keeps running, the group becomes
//!   read-only (`routing::block`), section D shows the line with the lookup code, the log gets the code and the cause
//!   (never a database address).
//! - "Chuyển dữ liệu" copies the group's rows of `_nhom_migrations` with the tables (`transfer.rs`), so the target
//!   does not run them again; removing a copy removes those rows too.

use sha2::{Digest, Sha256};
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::{probe, routing};
use crate::api::databases::{group, GroupDef};

mod bundled {
    include!(concat!(env!("OUT_DIR"), "/nhom_migrations.rs"));
}

/// Same statement as migrations/0034_nhom_migrations.sql (test `table_sql_matches_migration`).
pub const TABLE_SQL: &str = "CREATE TABLE IF NOT EXISTS _nhom_migrations (
    nhom     TEXT        NOT NULL,
    version  BIGINT      NOT NULL,
    ten      TEXT        NOT NULL,
    checksum TEXT        NOT NULL,
    chay_luc TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (nhom, version)
)";

/// One update file of a group.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupMigration {
    pub version: i64,
    /// File name without the number and `.sql` (`0002_them_cot.sql` → `them_cot`).
    pub name: String,
    pub sql: String,
    /// sha256 of the file text, hex.
    pub checksum: String,
}

impl GroupMigration {
    pub fn new(version: i64, name: &str, sql: &str) -> Self {
        GroupMigration { version, name: name.to_string(), sql: sql.to_string(), checksum: hex::encode(Sha256::digest(sql.as_bytes())) }
    }
}

/// `0002_them_cot.sql` → (2, "them_cot"). Err = sentence.
pub fn parse_file_name(file: &str) -> Result<(i64, String), String> {
    let bad = || format!("Tên file cập nhật nhóm \"{file}\" sai mẫu NNNN_ten.sql (4 chữ số, gạch dưới, chữ thường không dấu).");
    let stem = file.strip_suffix(".sql").ok_or_else(bad)?;
    let (num, name) = stem.split_once('_').ok_or_else(bad)?;
    if num.len() != 4 || !num.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad());
    }
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(bad());
    }
    let version: i64 = num.parse().map_err(|_| bad())?;
    if version == 0 {
        return Err(bad());
    }
    Ok((version, name.to_string()))
}

/// Update files of `code` built into the app, in order. Err = a file name is wrong or a number is used twice.
pub fn bundled_for(code: &str) -> Result<Vec<GroupMigration>, String> {
    let mut out: Vec<GroupMigration> = Vec::new();
    for (c, file, sql) in bundled::FILES.iter().filter(|(c, _, _)| *c == code) {
        let (version, name) = parse_file_name(file)?;
        if out.iter().any(|m| m.version == version) {
            return Err(format!("Nhóm {c}: hai file cập nhật cùng số {version:04}."));
        }
        out.push(GroupMigration::new(version, &name, sql));
    }
    out.sort_by_key(|m| m.version);
    Ok(out)
}

/// Group codes that have a folder in `migrations_nhom/` (with at least one file).
pub fn groups_with_updates() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = bundled::FILES.iter().map(|(c, _, _)| *c).collect();
    v.dedup();
    v
}

/// Ensures `_nhom_migrations` exists on `conn`'s database (no-op on the main database: migration 0034 made it).
pub async fn ensure_table(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass('public._nhom_migrations')::text").fetch_one(&mut *conn).await?;
    if exists.is_none() {
        sqlx::query(TABLE_SQL).execute(&mut *conn).await?;
    }
    Ok(())
}

/// Rows of `_nhom_migrations` for `code` (version, name, checksum, time); none when the table is absent.
pub async fn records(conn: &mut PgConnection, code: &str) -> Result<Vec<(i64, String, String, chrono::DateTime<chrono::Utc>)>, sqlx::Error> {
    let exists: Option<String> = sqlx::query_scalar("SELECT to_regclass('public._nhom_migrations')::text").fetch_one(&mut *conn).await?;
    if exists.is_none() {
        return Ok(Vec::new());
    }
    sqlx::query_as("SELECT version, ten, checksum, chay_luc FROM _nhom_migrations WHERE nhom = $1 ORDER BY version")
        .bind(code)
        .fetch_all(&mut *conn)
        .await
}

/// True when `sql` has only comments and blank lines (update 1 of a group whose tables `migrations/` made).
pub fn is_comment_only(sql: &str) -> bool {
    sql.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with("--"))
}

/// Error of a group update: sentence for section D and the log (no database address).
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateError(pub String);

fn sql_error(e: &sqlx::Error) -> String {
    match e {
        sqlx::Error::Database(d) => format!("máy chủ database báo lỗi: {}", d.message().chars().take(200).collect::<String>()),
        sqlx::Error::PoolTimedOut => "không kết nối được tới database (quá thời gian chờ).".to_string(),
        other => probe::error_text(other),
    }
}

/// Path of an update file as written in the repository (shown in the error, so the reader knows which file to open).
pub fn file_path(code: &str, m: &GroupMigration) -> String {
    format!("migrations_nhom/{code}/{:04}_{}.sql", m.version, m.name)
}

/// Line (from 1) of `sql` where Postgres says the error is, when it says so.
fn error_line(e: &sqlx::Error, sql: &str) -> Option<usize> {
    use sqlx::postgres::{PgDatabaseError, PgErrorPosition};
    let d = e.as_database_error()?.try_downcast_ref::<PgDatabaseError>()?;
    let pos = match d.position()? {
        PgErrorPosition::Original(p) => p,
        PgErrorPosition::Internal { .. } => return None,
    };
    Some(sql.chars().take(pos.saturating_sub(1)).filter(|c| *c == '\n').count() + 1)
}

/// Runs on `pool` (the database holding group `def`) the updates of `list` not run there yet. Ok = number run now.
/// The error says where: file (and line), step, then the cause; the caller adds the database.
pub async fn run_group(pool: &PgPool, def: &GroupDef, list: &[GroupMigration]) -> Result<usize, UpdateError> {
    let conn_err = |e: sqlx::Error| UpdateError(format!("Bước: kết nối database, đọc bản cập nhật đã chạy\nLỗi: {}", sql_error(&e)));
    let mut conn = pool.acquire().await.map_err(conn_err)?;
    ensure_table(&mut conn).await.map_err(conn_err)?;
    let done = records(&mut conn, def.code).await.map_err(conn_err)?;
    drop(conn);
    for m in list {
        if let Some((_, _, sum, _)) = done.iter().find(|(v, _, _, _)| *v == m.version) {
            if *sum != m.checksum {
                return Err(UpdateError(format!(
                    "File: {}\nBước: kiểm file đã chạy\nLỗi: bản cập nhật số {} đã chạy trên database này nhưng file trong code đã bị sửa (checksum khác). Không sửa file đã chạy: trả lại file cũ, thay đổi mới viết thành file số mới.",
                    file_path(def.code, m), m.version
                )));
            }
        }
    }
    let known_max = list.iter().map(|m| m.version).max().unwrap_or(0);
    if let Some((v, name, _, _)) = done.iter().find(|(v, _, _, _)| *v > known_max) {
        // the database ran a newer update than this build (newer code on the same database): same as migrations/
        tracing::warn!("nhóm {}: database đã chạy bản cập nhật số {v} ({name}) mới hơn bản app này; cần deploy code mới nhất.", def.code);
    }
    let mut ran = 0;
    for m in list.iter().filter(|m| !done.iter().any(|(v, _, _, _)| *v == m.version)) {
        let path = file_path(def.code, m);
        let fail_at = |step: &str, e: sqlx::Error| {
            let line = if step == "chạy lệnh trong file" { error_line(&e, &m.sql).map(|l| format!(", dòng {l}")).unwrap_or_default() } else { String::new() };
            UpdateError(format!("File: {path}{line}\nBước: {step}\nLỗi: bản cập nhật số {} chưa chạy: {}", m.version, sql_error(&e)))
        };
        let fail = |e: sqlx::Error| fail_at("ghi nhận bản cập nhật", e);
        let mut tx = pool.begin().await.map_err(conn_err)?;
        if m.version == 1 && is_comment_only(&m.sql) {
            // the starting structure: nothing runs, only checked
            let mut missing = Vec::new();
            for t in def.tables {
                let e: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.' || quote_ident($1))::text").bind(t).fetch_one(&mut *tx).await.map_err(fail)?;
                if e.is_none() {
                    missing.push(*t);
                }
            }
            if !missing.is_empty() {
                return Err(UpdateError(format!(
                    "File: {path}\nBước: kiểm đủ bảng của nhóm\nLỗi: database đang giữ nhóm thiếu bảng: {}. Chưa ghi nhận bản cập nhật số 1.",
                    missing.join(", ")
                )));
            }
        } else {
            sqlx::raw_sql(&m.sql).execute(&mut *tx).await.map_err(|e| fail_at("chạy lệnh trong file", e))?;
        }
        sqlx::query("INSERT INTO _nhom_migrations (nhom, version, ten, checksum) VALUES ($1, $2, $3, $4)")
            .bind(def.code)
            .bind(m.version)
            .bind(&m.name)
            .bind(&m.checksum)
            .execute(&mut *tx)
            .await
            .map_err(fail)?;
        tx.commit().await.map_err(fail)?;
        ran += 1;
    }
    Ok(ran)
}

/// Runs the update files built into the app for group `code` on `pool` (no routing, no read-only flag): for tests
/// that set up a throwaway database. Err = unknown group, bad file list, or the update error.
pub async fn run_bundled_on(pool: &PgPool, code: &str) -> Result<usize, String> {
    let def = group(code).ok_or_else(|| format!("không có nhóm {code}"))?;
    let list = bundled_for(code)?;
    run_group(pool, def, &list).await.map_err(|e| e.0)
}

/// Lookup code `U-YYYYMMDD-HHMM-XXXX`: time (VN) + 4 random hex digits, searchable in the server log.
pub fn lookup_code(at: chrono::NaiveDateTime, id: Uuid) -> String {
    let hex: String = id.simple().to_string().chars().take(4).collect::<String>().to_uppercase();
    format!("U-{}-{hex}", at.format("%Y%m%d-%H%M"))
}

/// Lookup code for now: the 4 hex digits come from the time (nanoseconds) and the group code.
fn fresh_lookup(code: &str) -> String {
    let now = chrono::Utc::now();
    let hash = Sha256::digest(format!("{code}{}", now.timestamp_nanos_opt().unwrap_or_default()).as_bytes());
    let id = Uuid::from_slice(&hash[..16]).unwrap_or_else(|_| Uuid::nil());
    lookup_code((now + chrono::Duration::hours(7)).naive_utc(), id)
}

/// Runs `list` for group `code` on the database holding it now; on error the group becomes read-only and the error
/// is logged with a lookup code. Ok = updates run now; Err = (lookup code, sentence).
pub async fn apply(main: &PgPool, code: &str, list: &[GroupMigration]) -> Result<usize, (String, String)> {
    let Some(def) = group(code) else {
        return Err((String::new(), format!("Thư mục migrations_nhom/{code} không ứng với nhóm dữ liệu nào trong GROUPS.")));
    };
    let pool = routing::pool_or(code, main);
    let place = match routing::database_of(code) {
        None => super::transfer::MAIN_NAME.to_string(),
        Some(id) => sqlx::query_scalar::<_, String>("SELECT name FROM data_databases WHERE id = $1")
            .bind(id)
            .fetch_optional(main)
            .await
            .ok()
            .flatten()
            .map(|n| format!("database phụ \"{n}\""))
            .unwrap_or_else(|| "database phụ".to_string()),
    };
    match run_group(&pool, def, list).await {
        Ok(n) => {
            routing::unblock(code);
            Ok(n)
        }
        Err(UpdateError(cause)) => {
            let lookup = fresh_lookup(code);
            let text = format!("Ở: {place}\n{cause}");
            tracing::error!("cập nhật nhóm dữ liệu {code} lỗi, mã tra cứu {lookup}: {} | Nhóm chỉ xem cho đến khi sửa xong và khởi động lại.", text.replace('\n', " · "));
            routing::block(code, &lookup, &text);
            Err((lookup, text))
        }
    }
}

/// Startup, after `routing::load`: every group with update files. Returns the number of groups with an error.
pub async fn run_all(main: &PgPool) -> usize {
    let mut failed = 0;
    for code in groups_with_updates() {
        let list = match bundled_for(code) {
            Ok(l) => l,
            Err(cause) => {
                let lookup = fresh_lookup(code);
                let text = format!("Ở: thư mục migrations_nhom/{code} trong code\nBước: đọc danh sách file cập nhật\nLỗi: {cause}");
                tracing::error!("cập nhật nhóm dữ liệu {code} lỗi, mã tra cứu {lookup}: {}", text.replace('\n', " · "));
                routing::block(code, &lookup, &text);
                failed += 1;
                continue;
            }
        };
        match apply(main, code, &list).await {
            Ok(n) if n > 0 => tracing::info!("nhóm dữ liệu {code}: đã chạy {n} bản cập nhật."),
            Ok(_) => {}
            Err(_) => failed += 1,
        }
    }
    failed
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::api::databases::GROUPS;

    #[test]
    fn file_names() {
        assert_eq!(parse_file_name("0002_them_cot.sql").unwrap(), (2, "them_cot".to_string()));
        assert_eq!(parse_file_name("0001_cau_truc_ban_dau.sql").unwrap(), (1, "cau_truc_ban_dau".to_string()));
        for bad in ["2_x.sql", "0002.sql", "0002_.sql", "0002_Them.sql", "0002_thêm.sql", "0000_x.sql", "0002_x.txt", "abcd_x.sql"] {
            assert!(parse_file_name(bad).is_err(), "{bad}");
        }
        let a = GroupMigration::new(2, "x", "SELECT 1;");
        assert_eq!(a.checksum.len(), 64);
        assert_ne!(a.checksum, GroupMigration::new(2, "x", "SELECT 2;").checksum);
    }

    /// Every folder is a movable group, numbers run 1, 2, 3… with no gap. Update 1 holds only comments for the groups
    /// whose tables `migrations/` made (tiec, ho_so); for a new group (`NEW_GROUPS`) the update files together create every table of the group.
    const NEW_GROUPS: [&str; 3] = ["kho_cc_dc", "so_lieu_nang_luong", "bang_dung_chung"];

    #[test]
    fn bundled_files_are_well_formed() {
        let codes = groups_with_updates();
        assert!(codes.contains(&"tiec") && codes.contains(&"ho_so") && NEW_GROUPS.iter().all(|g| codes.contains(g)), "{codes:?}");
        for code in codes {
            assert!(group(code).is_some(), "migrations_nhom/{code}: không có nhóm này trong GROUPS");
            let list = bundled_for(code).unwrap();
            let versions: Vec<i64> = list.iter().map(|m| m.version).collect();
            assert_eq!(versions, (1..=list.len() as i64).collect::<Vec<_>>(), "nhóm {code}: số bản cập nhật phải liên tục từ 1");
            let first = &list[0].sql;
            if !NEW_GROUPS.contains(&code) {
                assert!(is_comment_only(first), "nhóm {code}: file 0001 chỉ được có chú thích");
            } else {
                // nhóm mới: các file cập nhật (0001 và các bản sau) cùng nhau tạo đủ mọi bảng của nhóm
                let low = list.iter().map(|m| m.sql.to_lowercase()).collect::<Vec<_>>().join("\n");
                for t in group(code).unwrap().tables {
                    assert!(low.contains(&format!("create table if not exists {t} ")), "nhóm {code}: các file cập nhật phải tạo bảng {t}");
                }
            }
        }
    }

    #[test]
    fn comment_only_files() {
        assert!(is_comment_only("-- chú thích\n\n   -- dòng nữa\n"));
        assert!(!is_comment_only("-- tạo bảng\nCREATE TABLE x (a INT);"));
    }

    #[test]
    fn table_sql_matches_migration() {
        let file = std::fs::read_to_string(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("migrations/0034_nhom_migrations.sql")).unwrap();
        assert!(file.contains(&format!("{TABLE_SQL};")), "0034 phải cùng câu lệnh với TABLE_SQL");
    }

    /// From migration 0034 on, `migrations/` is the control part only: it must not name a table of a group that has a
    /// folder in `migrations_nhom/` (those tables may live on another database; change them in migrations_nhom/).
    #[test]
    fn control_migrations_leave_group_tables_alone() {
        let tables: BTreeSet<&str> =
            GROUPS.iter().filter(|g| groups_with_updates().contains(&g.code)).flat_map(|g| g.tables.iter().copied()).collect();
        assert!(tables.contains("events") && tables.contains("ho_so_log"));
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("migrations");
        let mut checked = 0;
        for f in std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()) {
            let name = f.file_name().unwrap().to_string_lossy().to_string();
            let version: i64 = name.split('_').next().unwrap().parse().unwrap();
            if version < 34 {
                continue;
            }
            checked += 1;
            let sql = std::fs::read_to_string(&f).unwrap().to_lowercase();
            // `'equipment'` alone in quotes is a value (sheet_sources.kind), not the table
            let sql = tables.iter().fold(sql, |s, t| s.replace(&format!("'{t}'"), "''"));
            // `'events.week'` in quotes is a feature key (feature_settings), not the table
            let sql = tables.iter().fold(sql, |s, t| s.replace(&format!("'{t}."), "'"));
            let words: BTreeSet<&str> = sql.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
            let hit: Vec<_> = tables.iter().filter(|t| words.contains(**t)).collect();
            assert!(hit.is_empty(), "{name} nhắc tới bảng của nhóm có migrations_nhom/: {hit:?}. Viết vào migrations_nhom/<mã nhóm>/ thay vì migrations/.");
        }
        assert!(checked >= 1);
    }

    #[test]
    fn lookup_codes() {
        let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 19).unwrap().and_hms_opt(9, 5, 0).unwrap();
        let id = Uuid::parse_str("ab120000-0000-4000-8000-000000000000").unwrap();
        assert_eq!(lookup_code(at, id), "U-20261219-0905-AB12");
    }
}

#[cfg(test)]
#[path = "group_migrations_tests.rs"]
mod group_migrations_tests;
