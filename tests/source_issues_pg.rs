//! TASK-182: lưu lỗi đồng bộ/kiểm tra của từng nguồn Google Sheet trên PostgreSQL thật (không gọi Google:
//! dữ liệu sheet đưa thẳng vào, Sheet ID giả). Bỏ qua (pass) khi không có TEST_DATABASE_URL.
//! Test TỰ XÓA và tạo lại schema `public`: chỉ trỏ vào database thử. Chạy với `-- --test-threads=1`.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::sheet_sources::SheetSourceRow;
use maintenance_dashboard::server::sheet_sync::db::{run_rows_labeled, RunOpts, SyncError};
use maintenance_dashboard::server::source_issues::{self, RunKind, RunReport};
use maintenance_dashboard::server::sync_lock::{self, SyncTarget};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|s| s.to_string()).collect()
}

fn source_row(id: Uuid, kind: &str) -> SheetSourceRow {
    SheetSourceRow {
        id,
        kind: kind.to_string(),
        label: "Lịch sử bảo trì".to_string(),
        sheet_id: "x".repeat(30),
        sheet_range: "A:Z".to_string(),
        header_row: 1,
        is_active: true,
        last_check_at: None,
        last_check_ok: None,
        last_check_message: None,
    }
}

async fn insert_source(pool: &PgPool, kind: &str, n: u8) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(kind)
        .bind(format!("Nguồn {n}"))
        .bind(format!("{:x>30}", n))
        .fetch_one(pool)
        .await
        .unwrap();
    source_row(id, kind)
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

const MAINT_HEADER: [&str; 12] = [
    "NGÀY BẢO TRÌ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "HÌNH THỨC",
    "NỘI DUNG BẢO TRÌ", "HÌNH ẢNH", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ",
];

fn maint_row(date: &str, code: &str) -> Vec<String> {
    row(&[date, code, "Điện", "Tủ điện", "Tủ 1", "T1", "Định kỳ", "Vệ sinh", "", "An", "", ""])
}

fn good_sheet() -> Vec<Vec<String>> {
    vec![row(&MAINT_HEADER), maint_row("05/01/2025", "A0001"), maint_row("06/01/2025", "A0002")]
}

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    Some(pool)
}

fn commit() -> RunOpts {
    RunOpts { commit: true, ..Default::default() }
}

#[tokio::test]
async fn stores_problems_streak_and_limits() {
    let Some(pool) = fresh_pool().await else { return };
    let actor: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let src = insert_source(&pool, "maintenance_log", 1).await;
    let id = src.id;

    // Sheet whose first column header was shortened to "NGÀY": refused, but the reason is stored.
    let mut bad = good_sheet();
    bad[0][0] = "NGÀY".to_string();
    for n in 1..=3 {
        let r = run_rows_labeled(&pool, actor, &src, &bad, &commit(), true).await;
        assert!(matches!(r, Err(SyncError::Blocked(_))));
        let d = source_issues::detail(&pool, id).await.unwrap();
        assert_eq!(d.fail_streak, n);
        assert_eq!(d.sync.issues.len(), 1, "latest run only");
        assert_eq!(d.sync.issues[0].code, "missing_column");
        assert_eq!(d.sync.issues[0].row_no, 0);
        assert!(d.sync.auto);
        assert!(!d.sync.issues[0].hint.is_empty());
        let h = d.header.expect("header report");
        assert_eq!((h.expected, h.matched), (12, 11));
        assert_eq!(h.missing_required, vec!["NGÀY BẢO TRÌ".to_string()]);
        assert_eq!(h.near, vec![("NGÀY BẢO TRÌ".to_string(), "A".to_string(), "NGÀY".to_string())]);
        assert_eq!(d.header_run, "sync");
        if n == 1 {
            assert!(!d.fail_since.is_empty());
        }
    }
    let first_since: Option<String> = sqlx::query_scalar("SELECT fail_since::text FROM sheet_sources WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    // fail_since keeps the first failure's time through the later failures.
    let again = run_rows_labeled(&pool, actor, &src, &bad, &commit(), true).await;
    assert!(again.is_err());
    let since2: Option<String> = sqlx::query_scalar("SELECT fail_since::text FROM sheet_sources WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!(first_since, since2);
    assert_eq!(source_issues::detail(&pool, id).await.unwrap().fail_streak, 4);

    // A preview does not change the streak, but stores its problems.
    let _ = run_rows_labeled(&pool, actor, &src, &bad, &RunOpts::preview(), false).await;
    let d = source_issues::detail(&pool, id).await.unwrap();
    assert_eq!(d.fail_streak, 4);
    assert!(!d.sync.auto);

    // A good commit resets the streak and the problem list, header fully matched.
    let ok = run_rows_labeled(&pool, actor, &src, &good_sheet(), &commit(), true).await.unwrap();
    assert!(ok.ok);
    let d = source_issues::detail(&pool, id).await.unwrap();
    assert_eq!(d.fail_streak, 0);
    assert_eq!(d.fail_since, "");
    assert!(d.sync.issues.iter().all(|i| i.level != "ERROR"), "{:?}", d.sync.issues);
    let h = d.header.unwrap();
    assert_eq!((h.expected, h.matched), (12, 12));
    assert!(h.missing_required.is_empty());

    // Bad date on sheet line 4 (data row 3): cell, content, code, row.
    let mut rows = good_sheet();
    rows.push(maint_row("31/02/2026", "A0003"));
    rows.push(maint_row("07/01/2025", "A0004"));
    let pv = run_rows_labeled(&pool, actor, &src, &rows, &RunOpts::preview(), false).await.unwrap();
    assert!(pv.ok);
    let d = source_issues::detail(&pool, id).await.unwrap();
    let e = d.sync.issues.iter().find(|i| i.row_no == 4).expect("line 4 problem");
    assert_eq!((e.level.as_str(), e.cell.as_str(), e.content.as_str(), e.code.as_str()), ("ERROR", "A4", "31/02/2026", "bad_date"));
    assert!(!e.hint.is_empty());
    assert_eq!(d.fail_streak, 0, "preview never counts");
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync'").await, d.sync.issues.len() as i64);

    // Exactly 200 bad rows: all stored, nothing was cut, so no marker (RV-3-01).
    let mut exact = vec![row(&MAINT_HEADER)];
    for _ in 0..200 {
        exact.push(maint_row("not a date", "A0001"));
    }
    let _ = run_rows_labeled(&pool, actor, &src, &exact, &RunOpts::preview(), false).await;
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync' AND row_no > 0").await, 200);
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync' AND row_no < 0").await, 0);

    // 250 bad rows: at most 200 row problems stored + one cut marker (row_no -1); a 300-char cell is cut to 200 chars.
    let mut many = vec![row(&MAINT_HEADER)];
    many.push(maint_row(&"9".repeat(300), "A0001"));
    for _ in 0..249 {
        many.push(maint_row("not a date", "A0001"));
    }
    let _ = run_rows_labeled(&pool, actor, &src, &many, &RunOpts::preview(), false).await;
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync' AND row_no > 0").await, 200);
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync' AND row_no < 0").await, 1, "cut marker");
    let sums = source_issues::summaries(&pool).await.unwrap();
    assert_eq!(sums[&id].row_errors + sums[&id].row_warnings, 200, "the marker is not counted as a problem");
    assert!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE char_length(content) = 200").await >= 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE char_length(content) > 200").await, 0);

    // A "check" run is stored separately and does not touch the sync list or the streak.
    let before = count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync'").await;
    let rep = RunReport::refusal("Không đọc được sheet", maintenance_dashboard::server::import::report::IssueCode::Unreadable, None);
    assert!(source_issues::save(&pool, id, "maintenance_log", RunKind::Check, false, None, &rep).await.unwrap());
    let d = source_issues::detail(&pool, id).await.unwrap();
    assert_eq!(d.check.issues.len(), 1);
    assert_eq!(d.check.issues[0].code, "unreadable");
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE run_kind = 'sync'").await, before);
    assert!(d.header.is_none(), "unreadable check leaves no header report");
    assert_eq!(d.header_run, "check");

    // List summary for the sources page.
    let sums = source_issues::summaries(&pool).await.unwrap();
    assert_eq!(sums[&id].issue_count, before + 1);

    // A key problem (BadKey message) is stored with its own code, a sheet problem keeps `unreadable`.
    source_issues::record_unreadable(&pool, &src, false, true, maintenance_dashboard::server::sheets::BAD_KEY_MESSAGE).await;
    let d = source_issues::detail(&pool, id).await.unwrap();
    let whole = d.sync.issues.iter().find(|i| i.row_no == 0).expect("whole-source line");
    assert_eq!(whole.code, "key_error");
    assert!(whole.hint.contains("tab Cài đặt"), "{}", whole.hint);
    assert!(source_issues::summaries(&pool).await.unwrap()[&id].unreadable, "a key problem also means the sheet was not read");
    source_issues::record_unreadable(&pool, &src, false, true, "Không tìm thấy sheet có ID X.").await;
    let d = source_issues::detail(&pool, id).await.unwrap();
    assert_eq!(d.sync.issues.iter().find(|i| i.row_no == 0).unwrap().code, "unreadable");

    // No secrets or credentials in what is stored: only cell text and our own messages.
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues WHERE message ILIKE '%private_key%' OR message ILIKE '%Bearer%' OR message ILIKE '%token%'").await, 0);

    // Deleting the source removes its problems (cascade).
    sqlx::query("DELETE FROM sheet_sources WHERE id = $1").bind(id).execute(&pool).await.unwrap();
    assert_eq!(count(&pool, "SELECT count(*) FROM sheet_source_issues").await, 0);
}

#[tokio::test]
async fn busy_runs_write_nothing() {
    let Some(pool) = fresh_pool().await else { return };
    let actor: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let src = insert_source(&pool, "maintenance_log", 2).await;
    let mut bad = good_sheet();
    bad[0][0] = "NGÀY".to_string();
    let _ = run_rows_labeled(&pool, actor, &src, &bad, &RunOpts::preview(), false).await;
    let stored = count(&pool, "SELECT count(*) FROM sheet_source_issues").await;
    assert_eq!(stored, 1);

    // Another run of the same data kind holds the lock.
    let mut holder = pool.begin().await.unwrap();
    assert!(sync_lock::try_xact(&mut holder, SyncTarget::MaintenanceLog).await.unwrap());
    let r = run_rows_labeled(&pool, actor, &src, &good_sheet(), &commit(), true).await;
    assert!(matches!(r, Err(SyncError::Busy)), "{r:?}");
    // A write attempt (e.g. the refused run's own report) is skipped while the lock is held.
    let rep = RunReport::refusal("x", maintenance_dashboard::server::import::report::IssueCode::Other, None);
    assert!(!source_issues::save(&pool, src.id, "maintenance_log", RunKind::Sync, true, Some(false), &rep).await.unwrap());
    let d = source_issues::detail(&pool, src.id).await.unwrap();
    assert_eq!(d.sync.issues.len(), 1);
    assert_eq!(d.sync.issues[0].code, "missing_column", "older run kept");
    assert_eq!(d.fail_streak, 0);
    holder.rollback().await.unwrap();

    // Lock free again: the same write goes through.
    assert!(source_issues::save(&pool, src.id, "maintenance_log", RunKind::Sync, true, Some(false), &rep).await.unwrap());
    assert_eq!(source_issues::detail(&pool, src.id).await.unwrap().fail_streak, 1);

    // A source id that does not exist (old tests use a nil id) is skipped quietly.
    assert!(!source_issues::save(&pool, Uuid::nil(), "maintenance_log", RunKind::Sync, false, None, &rep).await.unwrap());
}

#[tokio::test]
async fn migration_on_database_with_old_data() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    // Everything except this task's migration = the database as the previous release left it.
    let mut migrator = sqlx::migrate!("./migrations");
    let all = migrator.migrations.clone();
    let this: Vec<_> = all.iter().filter(|m| m.version == 26).collect();
    assert_eq!(this.len(), 1);
    migrator.migrations = all.iter().filter(|m| m.version != 26).cloned().collect::<Vec<_>>().into();
    migrator.run(&pool).await.expect("old migrations");
    let old: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id, last_sync_ok, last_sync_message) VALUES ('equipment', 'Cũ', $1, FALSE, 'lỗi cũ') RETURNING id")
        .bind("o".repeat(30))
        .fetch_one(&pool)
        .await
        .unwrap();

    // Now the real startup path: only the new migration is pending.
    let ahead = maintenance_dashboard::server::db::run_migrations(&pool).await.expect("migrate on top of old data");
    assert!(ahead.is_empty());
    let (streak, since, hm, gid): (i32, Option<String>, Option<serde_json::Value>, Option<i64>) =
        sqlx::query_as("SELECT fail_streak, fail_since::text, header_match, sheet_gid FROM sheet_sources WHERE id = $1").bind(old).fetch_one(&pool).await.unwrap();
    assert_eq!((streak, since, hm, gid), (0, None, None, None));
    let msg: Option<String> = sqlx::query_scalar("SELECT last_sync_message FROM sheet_sources WHERE id = $1").bind(old).fetch_one(&pool).await.unwrap();
    assert_eq!(msg.as_deref(), Some("lỗi cũ"));
    // Second start: nothing pending, no error (checksums unchanged).
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("restart");
    // An old build only knows the old columns and keeps working on the migrated table.
    sqlx::query("UPDATE sheet_sources SET last_sync_at = now(), last_sync_ok = TRUE, last_sync_message = 'ok', last_sync_auto = FALSE WHERE id = $1").bind(old).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ('repair_log', 'Mới', $1)").bind("n".repeat(30)).execute(&pool).await.unwrap();
}

#[tokio::test]
async fn run_without_header_keeps_earlier_report() {
    use maintenance_dashboard::server::import::report::IssueCode;
    use maintenance_dashboard::api::sheet_sources::HeaderReport;
    let Some(pool) = fresh_pool().await else { return };
    let src = insert_source(&pool, "maintenance_log", 3).await;
    let rep = RunReport {
        header: Some(HeaderReport { expected: 12, matched: 11, missing_required: vec!["NGÀY BẢO TRÌ".into()], ..Default::default() }),
        issues: vec![],
        ..Default::default()
    };
    assert!(source_issues::save(&pool, src.id, "maintenance_log", RunKind::Check, false, None, &rep).await.unwrap());
    // A run that read the sheet but has no header report (e.g. Banquet) leaves the report alone...
    let none = RunReport::refusal("Không đọc được dòng nào", IssueCode::Other, None);
    assert!(source_issues::save(&pool, src.id, "maintenance_log", RunKind::Sync, false, None, &none).await.unwrap());
    let d = source_issues::detail(&pool, src.id).await.unwrap();
    assert_eq!(d.header.expect("kept").matched, 11);
    assert_eq!(d.header_run, "check");
    // ...while a sheet that really cannot be read replaces it with the marker.
    let unread = RunReport::refusal("Không đọc được sheet", IssueCode::Unreadable, None);
    assert!(source_issues::save(&pool, src.id, "maintenance_log", RunKind::Sync, false, None, &unread).await.unwrap());
    let d = source_issues::detail(&pool, src.id).await.unwrap();
    assert!(d.header.is_none());
    assert_eq!(d.header_run, "sync");
}

#[tokio::test]
async fn unreadable_marker_clears_when_sheet_reads_again() {
    use maintenance_dashboard::server::import::report::IssueCode;
    let Some(pool) = fresh_pool().await else { return };
    for (kind, n) in [("banquet", 4u8), ("maintenance_log", 5u8)] {
        let src = insert_source(&pool, kind, n).await;
        let unread = RunReport::refusal("403", IssueCode::Unreadable, None);
        assert!(source_issues::save(&pool, src.id, kind, RunKind::Sync, false, None, &unread).await.unwrap());
        assert!(source_issues::summaries(&pool).await.unwrap()[&src.id].unreadable, "{kind}: marker set after a 403");
        // Sheet readable again, run refused for its content (no header report): marker goes away.
        let refused = RunReport::refusal("Không có dòng hợp lệ", IssueCode::Other, None);
        assert!(source_issues::save(&pool, src.id, kind, RunKind::Sync, false, None, &refused).await.unwrap());
        assert!(!source_issues::summaries(&pool).await.unwrap()[&src.id].unreadable, "{kind}: marker cleared");
        // Unreadable again, then a clean successful run (no issues, no header): cleared too.
        assert!(source_issues::save(&pool, src.id, kind, RunKind::Sync, false, None, &unread).await.unwrap());
        assert!(source_issues::save(&pool, src.id, kind, RunKind::Check, false, None, &RunReport::default()).await.unwrap());
        assert!(!source_issues::summaries(&pool).await.unwrap()[&src.id].unreadable, "{kind}: cleared by a successful run");
    }
}
