//! TASK-148: several Banquet sources must not wipe each other's rows (real PostgreSQL, no Google needed).
//! Skipped (passes) when TEST_DATABASE_URL is not set. This test DROPS and recreates schema `public` of that
//! database, so only ever point it at a throw-away database, never a real one. Fake data only.
#![cfg(feature = "ssr")]

use maintenance_dashboard::event_visual::sync::run_rows;
use maintenance_dashboard::server::sheet_sources::SheetSourceRow;
use maintenance_dashboard::server::sheet_sync::db::SyncError;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|s| s.to_string()).collect()
}

/// Banquet sheet layout: columns C..G = date, time, event, guests, hall.
fn bq(date: &str, name: &str, hall: &str) -> Vec<String> {
    row(&["", "", date, "11:00 - 14:00", name, "100", hall])
}

fn header() -> Vec<String> {
    row(&["", "", "DATE", "TIME", "SỰ KIỆN", "KHÁCH", "SẢNH"])
}

async fn insert_source(pool: &PgPool, kind: &str, label: &str, sheet_id: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(kind)
        .bind(label)
        .bind(sheet_id)
        .fetch_one(pool)
        .await
        .unwrap();
    SheetSourceRow {
        id,
        kind: kind.to_string(),
        label: label.to_string(),
        sheet_id: sheet_id.to_string(),
        sheet_range: "A:Z".to_string(),
        header_row: 1,
        is_active: true,
        last_check_at: None,
        last_check_ok: None,
        last_check_message: None,
    }
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn total(pool: &PgPool) -> i64 {
    count(pool, "SELECT count(*) FROM banquet_events").await
}

async fn rows_of(pool: &PgPool, src: &SheetSourceRow) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM banquet_events WHERE source_id = $1")
        .bind(src.id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn nulls(pool: &PgPool) -> i64 {
    count(pool, "SELECT count(*) FROM banquet_events WHERE source_id IS NULL").await
}

async fn history(pool: &PgPool) -> i64 {
    count(pool, "SELECT count(*) FROM maintenance_history").await
}

async fn named(pool: &PgPool, name: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM banquet_events WHERE event_name = $1")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn banquet_sources_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("connect test database");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("run migrations");
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // TC-13: migration shape
    let (dt, nullable, def): (String, String, Option<String>) = sqlx::query_as(
        "SELECT data_type, is_nullable, column_default FROM information_schema.columns \
         WHERE table_name = 'banquet_events' AND column_name = 'source_id'",
    )
    .fetch_one(&pool)
    .await
    .expect("source_id column exists");
    assert_eq!((dt.as_str(), nullable.as_str(), def), ("uuid", "YES", None));
    assert_eq!(count(&pool, "SELECT count(*) FROM pg_indexes WHERE indexname = 'banquet_events_source_idx'").await, 1);

    let a = insert_source(&pool, "banquet", "Nguon A", &"a".repeat(30)).await;
    let b = insert_source(&pool, "banquet", "Nguon B", &"b".repeat(30)).await;
    let sheet_a = vec![header(), bq("3/1/2026", "Tiec A1", "Sanh 1"), bq("4/1/2026", "Tiec A2", "Sanh 1")];
    let sheet_b = vec![header(), bq("5/1/2026", "Tiec B1", "Sanh 2")];

    // TC-01: A then B
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A");
    let p = run_rows(&pool, actor, &b, sheet_b.clone(), true).await.expect("commit B");
    assert_eq!(p.not_in_sheet_total, 0, "{p:?}");
    assert_eq!((total(&pool).await, rows_of(&pool, &a).await, rows_of(&pool, &b).await, nulls(&pool).await), (3, 2, 1, 0));

    // TC-02: reverse order on an empty table
    sqlx::query("DELETE FROM banquet_events").execute(&pool).await.unwrap();
    run_rows(&pool, actor, &b, sheet_b.clone(), true).await.expect("commit B first");
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A second");
    assert_eq!((total(&pool).await, rows_of(&pool, &a).await, rows_of(&pool, &b).await), (3, 2, 1));

    // TC-03: A drops A2; B1 keeps the same id
    let b1_id: i64 = sqlx::query_scalar("SELECT id FROM banquet_events WHERE event_name = 'Tiec B1'").fetch_one(&pool).await.unwrap();
    let sheet_a1 = vec![header(), bq("3/1/2026", "Tiec A1", "Sanh 1")];
    let p = run_rows(&pool, actor, &a, sheet_a1.clone(), true).await.expect("commit A again");
    assert_eq!(p.not_in_sheet_total, 1, "{p:?}");
    assert_eq!((total(&pool).await, named(&pool, "Tiec A2").await), (2, 0));
    let b1_after: i64 = sqlx::query_scalar("SELECT id FROM banquet_events WHERE event_name = 'Tiec B1'").fetch_one(&pool).await.unwrap();
    assert_eq!(b1_id, b1_after, "B rows must not be deleted and reinserted");
    // restore A2 for later cases
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.unwrap();
    assert_eq!((total(&pool).await, rows_of(&pool, &a).await, rows_of(&pool, &b).await), (3, 2, 1));

    // TC-04: preview B stays within B's scope
    let sheet_b2 = vec![header(), bq("5/1/2026", "Tiec B1", "Sanh 2"), bq("6/1/2026", "Tiec B2", "Sanh 2")];
    let (h0, t0) = (history(&pool).await, total(&pool).await);
    let p = run_rows(&pool, actor, &b, sheet_b2, false).await.expect("preview B");
    assert!(p.ok && !p.committed, "{p:?}");
    assert_eq!((p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (1, 1, 0), "{p:?}");
    assert!(!p.not_in_sheet.iter().any(|s| s.contains("Tiec A")), "{p:?}");
    assert!(p.issues.is_empty(), "{p:?}");
    assert_eq!((history(&pool).await, total(&pool).await), (h0, t0));

    // TC-06: inactive source keeps its rows
    sqlx::query("UPDATE sheet_sources SET is_active = false WHERE id = $1").bind(b.id).execute(&pool).await.unwrap();
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A while B inactive");
    assert_eq!((rows_of(&pool, &b).await, total(&pool).await), (1, 3));
    sqlx::query("UPDATE sheet_sources SET is_active = true WHERE id = $1").bind(b.id).execute(&pool).await.unwrap();

    // TC-07: deleted source -> rows stay until the next sync, with a warning
    let c = insert_source(&pool, "banquet", "Nguon C", &"c".repeat(30)).await;
    run_rows(&pool, actor, &c, vec![header(), bq("7/1/2026", "Tiec C1", "Sanh 3")], true).await.expect("commit C");
    assert_eq!(total(&pool).await, 4);
    sqlx::query("DELETE FROM sheet_sources WHERE id = $1").bind(c.id).execute(&pool).await.unwrap();
    assert_eq!(named(&pool, "Tiec C1").await, 1, "rows of a deleted source stay right after deletion");
    let p = run_rows(&pool, actor, &a, sheet_a.clone(), false).await.expect("preview A");
    assert_eq!(p.issues.len(), 1, "{p:?}");
    assert_eq!((p.issues[0].severity.as_str(), p.issues[0].line), ("WARNING", 0));
    assert!(p.issues[0].message.contains("1 dòng lịch cũ"), "{p:?}");
    assert!(p.not_in_sheet.iter().any(|s| s.contains("Tiec C1")), "{p:?}");
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A after C deleted");
    assert_eq!((named(&pool, "Tiec C1").await, rows_of(&pool, &b).await, total(&pool).await), (0, 1, 3));

    // TC-08: kind change behaves like deletion
    let d = insert_source(&pool, "banquet", "Nguon D", &"d".repeat(30)).await;
    run_rows(&pool, actor, &d, vec![header(), bq("8/1/2026", "Tiec D1", "Sanh 3")], true).await.expect("commit D");
    assert_eq!(named(&pool, "Tiec D1").await, 1);
    sqlx::query("UPDATE sheet_sources SET kind = 'equipment' WHERE id = $1").bind(d.id).execute(&pool).await.unwrap();
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A after D changed kind");
    assert_eq!((named(&pool, "Tiec D1").await, rows_of(&pool, &b).await), (0, 1));

    // TC-05: legacy rows without source (old-version INSERT has no source_id column)
    sqlx::query("DELETE FROM banquet_events").execute(&pool).await.unwrap();
    for (d, n) in [("2026-01-03", "Tiec A1"), ("2026-01-09", "Tiec X9")] {
        sqlx::query(
            "INSERT INTO banquet_events (event_date, time_text, start_minutes, event_name, hall, guests) \
             VALUES ($1::date, '11:00 - 14:00', 660, $2, 'Sanh 1', '100')",
        )
        .bind(d)
        .bind(n)
        .execute(&pool)
        .await
        .expect("old-style insert works");
    }
    assert_eq!(nulls(&pool).await, 2);
    let p = run_rows(&pool, actor, &a, sheet_a.clone(), false).await.expect("preview A legacy");
    assert_eq!((p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (1, 1, 1), "{p:?}");
    assert!(p.not_in_sheet.iter().any(|s| s.contains("Tiec X9")), "{p:?}");
    assert_eq!(p.issues.len(), 1, "{p:?}");
    assert!(p.issues[0].message.contains("2 dòng lịch cũ"), "{p:?}");
    assert_eq!((nulls(&pool).await, total(&pool).await), (2, 2));
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A legacy");
    assert_eq!((nulls(&pool).await, rows_of(&pool, &a).await, named(&pool, "Tiec X9").await), (0, 2, 0));
    let replaced: Option<String> = sqlx::query_scalar(
        "SELECT after_data->>'unknown_replaced' FROM maintenance_history ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(replaced.as_deref(), Some("2"));
    run_rows(&pool, actor, &b, sheet_b.clone(), true).await.expect("commit B");
    assert_eq!((total(&pool).await, rows_of(&pool, &b).await), (3, 1));

    // TC-09: shared lock 5 held by another session -> Busy for preview and commit, nothing written
    let (h0, t0) = (history(&pool).await, total(&pool).await);
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(7310222, 5)").execute(&mut *holder).await.unwrap();
    for commit in [false, true] {
        match run_rows(&pool, actor, &a, sheet_a.clone(), commit).await {
            Err(SyncError::Busy) => {}
            other => panic!("expected Busy (commit={commit}), got {other:?}"),
        }
    }
    assert_eq!((history(&pool).await, total(&pool).await), (h0, t0));
    holder.rollback().await.unwrap();
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("commit A after lock released");

    // TC-10: lock 1 (equipment) does not block Banquet
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(7310222, 1)").execute(&mut *holder).await.unwrap();
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.expect("Banquet not blocked by equipment lock");
    holder.rollback().await.unwrap();

    // TC-11: BEO pin survives other sources' syncs; text key (date/time/hall/name) unchanged
    let event_id: i64 = sqlx::query_scalar(
        "INSERT INTO events (event_key, event_date, slot) VALUES ('k-event-test', '2026-01-03', 11) RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO banquet_event_links (banquet_key, event_id) VALUES ('k-test', $1)")
        .bind(event_id)
        .execute(&pool)
        .await
        .unwrap();
    let snap = "SELECT event_date::text || '|' || start_minutes || '|' || hall || '|' || event_name FROM banquet_events WHERE event_name = 'Tiec A1'";
    let before: String = sqlx::query_scalar(snap).fetch_one(&pool).await.unwrap();
    run_rows(&pool, actor, &b, sheet_b.clone(), true).await.unwrap();
    run_rows(&pool, actor, &a, sheet_a.clone(), true).await.unwrap();
    let after: String = sqlx::query_scalar(snap).fetch_one(&pool).await.unwrap();
    assert_eq!(before, after);
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_event_links WHERE banquet_key = 'k-test'").await, 1);

    // TC-12: sheet without valid date rows is blocked, nothing touched
    let (ra, rb, t0) = (rows_of(&pool, &a).await, rows_of(&pool, &b).await, total(&pool).await);
    match run_rows(&pool, actor, &b, vec![header()], true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("giữ nguyên"), "{m}"),
        other => panic!("expected Blocked, got {other:?}"),
    }
    assert_eq!((rows_of(&pool, &a).await, rows_of(&pool, &b).await, total(&pool).await), (ra, rb, t0));
}
