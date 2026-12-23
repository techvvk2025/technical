//! PG tests of "Chuyển dữ liệu". Need TEST_DATABASE_URL (main) and TEST_TARGET_DATABASE_URL (target): BOTH are
//! wiped (DROP SCHEMA public): throwaway databases only, run with `--test-threads=1`. Fake data only.

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::databases::transfer::*;
use crate::server::databases::{routing, store};
use crate::api::databases::group;

struct World {
    main: PgPool,
    target: PgPool,
    target_id: Uuid,
    me: Uuid,
}

async fn world() -> Option<World> {
    let (Ok(url), Ok(turl)) = (std::env::var("TEST_DATABASE_URL"), std::env::var("TEST_TARGET_DATABASE_URL")) else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL / TEST_TARGET_DATABASE_URL");
        return None;
    };
    std::env::remove_var("CHUYEN_DU_LIEU_GIA_LAP");
    let main = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&main).await.unwrap();
    crate::server::db::run_migrations(&main).await.expect("chạy migration");
    let target = PgPoolOptions::new().max_connections(4).connect(&turl).await.expect("kết nối database đích");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&target).await.unwrap();
    std::env::set_var("DATABASE_URL", &url);
    let me: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Quản trị', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&main)
    .await
    .unwrap();
    store::add(&main, Some(me), "Database đích", &turl).await.expect("thêm database đích");
    let target_id: Uuid = sqlx::query_scalar("SELECT id FROM data_databases").fetch_one(&main).await.unwrap();
    for code in ["tiec", "ho_so"] {
        routing::set(code, None);
        routing::unblock(code);
    }
    Some(World { main, target, target_id, me })
}

/// Fake Lịch tiệc data: 3 events (one with a layout PDF and a link), 2 banquet rows, 2 processed mails.
async fn seed_tiec(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO events (event_key, event_date, slot, event_name, pdf) VALUES \
           ('THU/001', '2026-12-01', 11, 'Tiệc thử 1', '\\x255044460a'), \
           ('THU/002', '2026-12-02', 18, 'Tiệc thử 2', NULL), \
           ('THU/003', '2026-12-03', 8, 'Tiệc thử 3', NULL); \
         DELETE FROM events WHERE event_key = 'THU/002'; \
         INSERT INTO event_layouts (event_id, file_name, pdf, stage_w) SELECT id, 'layout.pdf', '\\x0102', 4.5 FROM events WHERE event_key = 'THU/001'; \
         INSERT INTO banquet_event_links (banquet_key, event_id) SELECT '2026-12-01|11h|Sảnh A|Tiệc thử 1', id FROM events WHERE event_key = 'THU/001'; \
         INSERT INTO banquet_events (event_date, event_name, hall, guests) VALUES ('2026-12-01', 'Tiệc thử 1', 'Sảnh A', '200 khách'), ('2026-12-05', 'Tiệc thử 5', 'Sảnh B', '50'); \
         INSERT INTO processed_mails (uidl) VALUES ('uidl-1'), ('uidl-2');",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn wait_end(main: &PgPool, code: &str) -> TransferRow {
    for _ in 0..600 {
        let t = last_transfer(main, code).await.unwrap().unwrap();
        if t.status != "running" && !routing::is_moving(code) {
            return t;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("chuyển dữ liệu không xong sau 60 giây");
}

async fn ids(pool: &PgPool, sql: &str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

async fn audit_count(main: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'data_group'").fetch_one(main).await.unwrap()
}

#[tokio::test]
async fn move_tiec_there_and_back() {
    let Some(w) = world().await else { return };
    seed_tiec(&w.main).await;
    let def = group("tiec").unwrap();
    let before = row_counts(&w.main, def).await.unwrap();
    assert_eq!(before, vec![2, 1, 2, 1, 2]);
    let ev_ids = ids(&w.main, "SELECT id::text || event_key FROM events ORDER BY id").await;

    // a group that cannot move, a target that is where the group is, a check before start
    assert!(preview(&w.main, crate::api::databases::SYSTEM_GROUP, Some(w.target_id)).await.unwrap_err().contains("Luôn ở database chính"));
    assert!(preview(&w.main, "tiec", None).await.unwrap_err().contains("ở database này"));
    let pv = preview(&w.main, "tiec", Some(w.target_id)).await.unwrap();
    assert!(pv.fits && pv.group_bytes > 0 && pv.to_name == "Database đích" && pv.from_name == MAIN_NAME);

    let id = start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap();
    // a second start while running is refused
    assert!(start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.is_err());
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!((t.id, t.status.as_str(), t.rows_total, t.rows_done), (id, "done", 8, 8), "{t:?}");
    assert!(t.missing.is_empty() && t.error_code.is_empty());

    // same rows, same ids, on the target; the old copy is still on the main database
    assert_eq!(row_counts(&w.target, def).await.unwrap(), before);
    assert_eq!(ids(&w.target, "SELECT id::text || event_key FROM events ORDER BY id").await, ev_ids);
    let pdf: Vec<u8> = sqlx::query_scalar("SELECT pdf FROM event_layouts").fetch_one(&w.target).await.unwrap();
    assert_eq!(pdf, vec![1, 2]);
    assert_eq!(row_counts(&w.main, def).await.unwrap(), before);
    // structure: keys, checks, indexes came along; new ids continue after the copied ones
    let max_id: i64 = sqlx::query_scalar("SELECT max(id) FROM events").fetch_one(&w.target).await.unwrap();
    let new_id: i64 = sqlx::query_scalar("INSERT INTO events (event_key, event_date, slot) VALUES ('THU/009', '2026-12-09', 8) RETURNING id")
        .fetch_one(&w.target)
        .await
        .unwrap();
    assert!(new_id > max_id);
    assert!(sqlx::query("INSERT INTO events (event_key, event_date, slot) VALUES ('THU/010', '2026-12-09', 9)").execute(&w.target).await.is_err());
    assert!(sqlx::query("INSERT INTO banquet_event_links (banquet_key, event_id) VALUES ('x', 999999)").execute(&w.target).await.is_err());
    let idx: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_indexes WHERE indexname IN ('events_date_idx', 'banquet_events_source_idx')")
        .fetch_one(&w.target)
        .await
        .unwrap();
    assert_eq!(idx, 2);

    // the group now reads and writes on the target
    assert_eq!(routing::database_of("tiec"), Some(w.target_id));
    let wr = routing::writer("tiec").unwrap();
    assert!(!wr.on_main);
    let on_target: i64 = sqlx::query_scalar("SELECT count(*) FROM events").fetch_one(&wr.pool).await.unwrap();
    assert_eq!(on_target, 3);
    drop(wr);
    let loc = location(&w.main, "tiec").await.unwrap();
    assert_eq!(loc, Location { database_id: Some(w.target_id), old_kept: true, old_database_id: None, transfer_id: Some(id) });
    // start + done in the change log
    assert_eq!(audit_count(&w.main).await, 2);

    // the database holding the group cannot leave the list; moving again waits for the old copy
    assert!(store::delete(&w.main, Some(w.me), w.target_id).await.unwrap_err().contains("đang giữ nhóm"));
    assert!(start(&w.main, Some(w.me), "tiec", None).await.unwrap_err().contains("bản cũ"));

    // old copy: numbers, refused without the tick, then removed (the main database drops the group's tables too)
    let old = old_copy(&w.main, "tiec").await.unwrap();
    assert_eq!((old.old_name.as_str(), old.old_rows, old.new_rows), (MAIN_NAME, 8, 9));
    assert!(delete_old(&w.main, Some(w.me), "tiec", false).await.is_err());
    delete_old(&w.main, Some(w.me), "tiec", true).await.unwrap();
    assert_eq!(row_counts(&w.main, def).await.unwrap(), vec![0, 0, 0, 0, 0]);
    let gone: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.events')::text").fetch_one(&w.main).await.unwrap();
    assert!(gone.is_none(), "bản cũ trên database chính phải bị xóa bảng");
    // L026: PDF đọc ở database đang giữ nhóm Tiệc (bảng trên database chính đã xóa)
    let ev: i64 = sqlx::query_scalar("SELECT event_id FROM event_layouts").fetch_one(&w.target).await.unwrap();
    let tiec = routing::pool_or("tiec", &w.main);
    let layout = crate::event_visual::http::read_layout_pdf(&tiec, ev).await.unwrap();
    assert_eq!(layout, Some(vec![1, 2]));
    assert!(crate::event_visual::http::read_pdf(&tiec, ev).await.is_ok());
    assert!(crate::event_visual::http::read_layout_pdf(&w.main, ev).await.is_err(), "database chính không còn bảng");
    assert_eq!(row_counts(&w.target, def).await.unwrap(), vec![3, 1, 2, 1, 2]);
    assert!(!location(&w.main, "tiec").await.unwrap().old_kept);
    assert_eq!(audit_count(&w.main).await, 3);
    let deleted: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'data_group' AND action = 'DELETE'")
        .fetch_one(&w.main)
        .await
        .unwrap();
    assert_eq!(deleted, 1);

    // and back to the main database (its tables are made again with the target's structure); then the old copy on the
    // target is dropped
    start(&w.main, Some(w.me), "tiec", None).await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!(t.status, "done", "{t:?}");
    assert_eq!(routing::database_of("tiec"), None);
    assert_eq!(row_counts(&w.main, def).await.unwrap(), vec![3, 1, 2, 1, 2]);
    let next: i64 = sqlx::query_scalar("INSERT INTO events (event_key, event_date, slot) VALUES ('THU/011', '2026-12-11', 8) RETURNING id")
        .fetch_one(&w.main)
        .await
        .unwrap();
    assert!(next > new_id);
    delete_old(&w.main, Some(w.me), "tiec", true).await.unwrap();
    let left: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.events')::text").fetch_one(&w.target).await.unwrap();
    assert!(left.is_none(), "bản cũ trên database phụ phải bị xóa bảng");
    assert!(locations(&w.main).await.unwrap().is_empty());
    // free again: the database can leave the list
    store::delete(&w.main, Some(w.me), w.target_id).await.unwrap();
}

#[tokio::test]
async fn missing_rows_three_times_keeps_the_group() {
    let Some(w) = world().await else { return };
    seed_tiec(&w.main).await;
    std::env::set_var("CHUYEN_DU_LIEU_GIA_LAP", "thieu");
    start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    std::env::remove_var("CHUYEN_DU_LIEU_GIA_LAP");
    assert_eq!((t.status.as_str(), t.attempt, t.missing.clone()), ("failed", 3, vec![9, 9, 9]), "{t:?}");
    assert!(t.error_code.starts_with("E-") && t.error_code.len() == "E-20261214-1424-2C9D".len(), "{}", t.error_code);
    assert!(t.error_text.contains("3 lần") && t.cleaned);
    // still on the main database, data unchanged, partial copy gone, writes allowed
    assert_eq!(routing::database_of("tiec"), None);
    assert!(!routing::is_moving("tiec"));
    assert_eq!(row_counts(&w.main, group("tiec").unwrap()).await.unwrap(), vec![2, 1, 2, 1, 2]);
    let left: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.events')::text").fetch_one(&w.target).await.unwrap();
    assert!(left.is_none());
    assert!(location(&w.main, "tiec").await.unwrap() == Location::default());
    // start + failure in the change log, with the lookup code
    let logged: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'data_group' AND summary LIKE '%' || $1 || '%'")
        .bind(&t.error_code)
        .fetch_one(&w.main)
        .await
        .unwrap();
    assert_eq!(logged, 1);
    // Thử lại: copies again from the start, to the same database
    retry(&w.main, Some(w.me), "tiec").await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!(t.status, "done", "{t:?}");
    assert_eq!(routing::database_of("tiec"), Some(w.target_id));
    routing::set("tiec", None);
}

#[tokio::test]
async fn existing_table_on_target_is_never_dropped() {
    let Some(w) = world().await else { return };
    sqlx::query("INSERT INTO ho_so_log (user_id, username, action, kind, item, file_name, drive_file_id, sheet_row) VALUES ($1, 'boss', 'renew', 'k', 'i', 'f', 'd', 1)")
        .bind(w.me)
        .execute(&w.main)
        .await
        .unwrap();
    sqlx::raw_sql("CREATE TABLE ho_so_log (x int); INSERT INTO ho_so_log VALUES (7);").execute(&w.target).await.unwrap();
    start(&w.main, Some(w.me), "ho_so", Some(w.target_id)).await.unwrap();
    let t = wait_end(&w.main, "ho_so").await;
    assert_eq!(t.status, "failed");
    assert!(t.error_text.contains("đã có bảng ho_so_log"), "{}", t.error_text);
    assert!(!t.target_ready);
    let kept: i32 = sqlx::query_scalar("SELECT x FROM ho_so_log").fetch_one(&w.target).await.unwrap();
    assert_eq!(kept, 7);
    // without the foreign table it moves, and the append-only trigger comes along
    sqlx::raw_sql("DROP TABLE ho_so_log").execute(&w.target).await.unwrap();
    let left: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.ho_so_log')::text").fetch_one(&w.target).await.unwrap();
    assert!(left.is_none());
    let id2 = retry(&w.main, Some(w.me), "ho_so").await.unwrap();
    let t = wait_end(&w.main, "ho_so").await;
    let all: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, status, COALESCE(error_text, '') FROM data_transfers ORDER BY n").fetch_all(&w.main).await.unwrap();
    assert_eq!((t.id, t.status.as_str()), (id2, "done"), "{all:?}");
    assert!(sqlx::query("DELETE FROM ho_so_log").execute(&w.target).await.is_err(), "nhật ký chỉ được thêm");
    routing::set("ho_so", None);
}

#[tokio::test]
async fn restart_turns_a_running_move_into_a_failure() {
    let Some(w) = world().await else { return };
    // a move cut half-way: the target already holds a partial table made by it
    sqlx::raw_sql("CREATE TABLE ho_so_log (id uuid)").execute(&w.target).await.unwrap();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO data_transfers (group_code, to_database_id, from_name, to_name, target_ready) VALUES ('ho_so', $1, 'Database chính', 'Database đích', TRUE) RETURNING id",
    )
    .bind(w.target_id)
    .fetch_one(&w.main)
    .await
    .unwrap();
    assert_eq!(recover(&w.main).await.unwrap(), 1);
    let t = last_transfer(&w.main, "ho_so").await.unwrap().unwrap();
    assert_eq!((t.id, t.status.as_str()), (id, "failed"));
    assert!(t.error_text.contains("khởi động lại") && t.error_code.starts_with("E-"));
    for _ in 0..100 {
        if last_transfer(&w.main, "ho_so").await.unwrap().unwrap().cleaned {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let left: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.ho_so_log')::text").fetch_one(&w.target).await.unwrap();
    assert!(left.is_none(), "bản chép dở phải được xóa");
    assert_eq!(routing::database_of("ho_so"), None);
    assert_eq!(recover(&w.main).await.unwrap(), 0);
}

#[tokio::test]
async fn banquet_sync_writes_to_the_moved_group() {
    use crate::server::sheet_sources::SheetSourceRow;
    use crate::server::sheet_sync::db::SyncError;

    let Some(w) = world().await else { return };
    start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap();
    assert_eq!(wait_end(&w.main, "tiec").await.status, "done");
    let src_id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ('banquet', 'Lịch thử', 'TEST_sheet_0123456789abcdef') RETURNING id")
        .fetch_one(&w.main)
        .await
        .unwrap();
    let src = SheetSourceRow {
        id: src_id,
        kind: "banquet".to_string(),
        label: "Lịch thử".to_string(),
        sheet_id: "TEST_sheet_0123456789abcdef".to_string(),
        sheet_range: "A:Z".to_string(),
        header_row: 1,
        is_active: true,
        last_check_at: None,
        last_check_ok: None,
        last_check_message: None,
    };
    let row = |c: &[&str]| c.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let sheet = vec![
        row(&["", "", "DATE", "TIME", "SỰ KIỆN", "KHÁCH", "SẢNH"]),
        row(&["", "", "01/12/2026", "11:00 - 14:00", "Tiệc A", "100", "Sảnh A"]),
        row(&["", "", "02/12/2026", "18:00 - 21:00", "Tiệc B", "80", "Sảnh B"]),
    ];
    // while the group is moving: refused, nothing written
    let gate = routing::lock_writes("tiec").await;
    let err = crate::event_visual::sync::run_rows(&w.main, w.me, &src, sheet.clone(), true).await.unwrap_err();
    assert!(matches!(&err, SyncError::Blocked(m) if m == routing::READ_ONLY), "{err}");
    drop(gate);
    // the preview reads the moved group; the commit writes there, the change log stays on the main database
    let p = crate::event_visual::sync::run_rows(&w.main, w.me, &src, sheet.clone(), false).await.unwrap();
    assert_eq!(p.new_rows, 2);
    crate::event_visual::sync::run_rows(&w.main, w.me, &src, sheet, true).await.unwrap();
    let on_target: i64 = sqlx::query_scalar("SELECT count(*) FROM banquet_events WHERE source_id = $1").bind(src_id).fetch_one(&w.target).await.unwrap();
    let on_main: i64 = sqlx::query_scalar("SELECT count(*) FROM banquet_events").fetch_one(&w.main).await.unwrap();
    let logged: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source' AND action = 'IMPORT'")
        .fetch_one(&w.main)
        .await
        .unwrap();
    assert_eq!((on_target, on_main, logged), (2, 0, 1));
    routing::set("tiec", None);
}
