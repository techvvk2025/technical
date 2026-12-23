//! PG tests of the group updates (`migrations_nhom/`, khung 1). Need TEST_DATABASE_URL (main) and
//! TEST_TARGET_DATABASE_URL (extra): BOTH are wiped (DROP SCHEMA public): throwaway databases only, run with
//! `--test-threads=1`. Fake data and fake update files only (passed as a list, nothing written to migrations_nhom/).

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::*;
use crate::server::databases::{store, transfer};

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
    crate::server::db::init_pool(PgPoolOptions::new().max_connections(4).connect_lazy(&url).unwrap());
    let me: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Quản trị', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&main)
    .await
    .unwrap();
    store::add(&main, Some(me), "Database đích", &turl).await.expect("thêm database đích");
    let target_id: Uuid = sqlx::query_scalar("SELECT id FROM data_databases").fetch_one(&main).await.unwrap();
    for code in ["tiec", "ho_so", "kho_cc_dc", "so_lieu_nang_luong", "bang_dung_chung"] {
        routing::set(code, None);
        routing::unblock(code);
    }
    Some(World { main, target, target_id, me })
}

async fn versions(pool: &PgPool, code: &str) -> Vec<i64> {
    let has: Option<String> = sqlx::query_scalar("SELECT to_regclass('public._nhom_migrations')::text").fetch_one(pool).await.unwrap();
    if has.is_none() {
        return Vec::new();
    }
    sqlx::query_scalar("SELECT version FROM _nhom_migrations WHERE nhom = $1 ORDER BY version").bind(code).fetch_all(pool).await.unwrap()
}

async fn has_table(pool: &PgPool, t: &str) -> bool {
    let e: Option<String> = sqlx::query_scalar("SELECT to_regclass('public.' || quote_ident($1))::text").bind(t).fetch_one(pool).await.unwrap();
    e.is_some()
}

async fn has_column(pool: &PgPool, t: &str, c: &str) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1 AND column_name = $2)")
        .bind(t)
        .bind(c)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn wait_end(main: &PgPool, code: &str) -> transfer::TransferRow {
    for _ in 0..600 {
        let t = transfer::last_transfer(main, code).await.unwrap().unwrap();
        if t.status != "running" && !routing::is_moving(code) {
            return t;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("chuyển dữ liệu không xong sau 60 giây");
}

/// Versions of the updates built into the app for `code` (1, 2, … n).
fn base(code: &str) -> Vec<i64> {
    (1..=bundled_for(code).unwrap().len() as i64).collect()
}

/// `base(code)` plus the fake update added by `tiec_list_with`.
fn plus_one(code: &str) -> Vec<i64> {
    (1..=bundled_for(code).unwrap().len() as i64 + 1).collect()
}

/// File path of the fake update added by `tiec_list_with`.
fn fake_file() -> String {
    format!("migrations_nhom/tiec/{:04}_thu_them_cot.sql", bundled_for("tiec").unwrap().len() + 1)
}

fn tiec_list_with(extra: &str) -> Vec<GroupMigration> {
    let mut list = bundled_for("tiec").unwrap();
    list.push(GroupMigration::new(list.len() as i64 + 1, "thu_them_cot", extra));
    list
}

const ADD_COLUMN: &str = "ALTER TABLE events ADD COLUMN ghi_chu_thu TEXT;";

#[tokio::test]
async fn version_one_is_recorded_once() {
    let Some(w) = world().await else { return };
    assert_eq!(run_all(&w.main).await, 0);
    for code in ["tiec", "ho_so", "kho_cc_dc", "so_lieu_nang_luong", "bang_dung_chung"] {
        assert_eq!(versions(&w.main, code).await, base(code), "{code}");
        let sum: String =
            sqlx::query_scalar("SELECT checksum FROM _nhom_migrations WHERE nhom = $1 AND version = 1").bind(code).fetch_one(&w.main).await.unwrap();
        assert_eq!(sum, bundled_for(code).unwrap()[0].checksum);
    }
    // a second start runs nothing
    assert_eq!(apply(&w.main, "tiec", &bundled_for("tiec").unwrap()).await.unwrap(), 0);
    assert!(routing::blocked("tiec").is_none() && routing::writer("tiec").is_ok());
    // a group whose database misses a table: error, not recorded, read-only
    let def = group("ho_so").unwrap();
    assert!(run_group(&w.target, def, &bundled_for("ho_so").unwrap()).await.unwrap_err().0.contains("thiếu bảng: ho_so_log"));
    assert!(versions(&w.target, "ho_so").await.is_empty());
    let _ = w.me;
}

#[tokio::test]
async fn update_runs_on_the_extra_database_holding_the_group() {
    let Some(w) = world().await else { return };
    run_all(&w.main).await;
    sqlx::raw_sql("INSERT INTO events (event_key, event_date, slot, event_name) VALUES ('THU/001', '2026-12-01', 11, 'Tiệc thử 1')")
        .execute(&w.main)
        .await
        .unwrap();
    transfer::start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap();
    assert_eq!(wait_end(&w.main, "tiec").await.status, "done");
    // the move copied the records of the updates: the target does not run them again
    assert_eq!(versions(&w.target, "tiec").await, base("tiec"));
    assert!(versions(&w.target, "ho_so").await.is_empty());

    // a (fake) update 2 runs on the extra database only; the old copy on the main database is left alone
    let list = tiec_list_with(ADD_COLUMN);
    assert_eq!(apply(&w.main, "tiec", &list).await.unwrap(), 1);
    assert!(has_column(&w.target, "events", "ghi_chu_thu").await);
    assert!(!has_column(&w.main, "events", "ghi_chu_thu").await);
    assert_eq!(versions(&w.target, "tiec").await, plus_one("tiec"));
    assert_eq!(versions(&w.main, "tiec").await, base("tiec"));
    assert_eq!(apply(&w.main, "tiec", &list).await.unwrap(), 0);

    // "Xóa bản cũ" on the main database drops the tables and the group's update records there
    transfer::delete_old(&w.main, Some(w.me), "tiec", true).await.unwrap();
    for t in group("tiec").unwrap().tables {
        assert!(!has_table(&w.main, t).await, "bảng {t} phải bị xóa ở database chính");
    }
    assert!(versions(&w.main, "tiec").await.is_empty());
    assert_eq!(versions(&w.main, "ho_so").await, vec![1]);
    // section D still reads the sizes (a dropped table counts 0)
    assert_eq!(transfer::group_bytes(&w.main, group("tiec").unwrap()).await.unwrap(), 0);

    // back to the main database after its tables were dropped: made again with the newer structure and records
    sqlx::raw_sql("UPDATE events SET ghi_chu_thu = 'giữ lại'").execute(&w.target).await.unwrap();
    transfer::start(&w.main, Some(w.me), "tiec", None).await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!(t.status, "done", "{t:?}");
    assert_eq!(routing::database_of("tiec"), None);
    let note: String = sqlx::query_scalar("SELECT ghi_chu_thu FROM events WHERE event_key = 'THU/001'").fetch_one(&w.main).await.unwrap();
    assert_eq!(note, "giữ lại");
    assert_eq!(versions(&w.main, "tiec").await, plus_one("tiec"));
    assert_eq!(apply(&w.main, "tiec", &list).await.unwrap(), 0);
    // the old copy on the extra database: tables and records removed
    transfer::delete_old(&w.main, Some(w.me), "tiec", true).await.unwrap();
    assert!(!has_table(&w.target, "events").await);
    assert!(versions(&w.target, "tiec").await.is_empty());
}

#[tokio::test]
async fn failed_update_makes_the_group_read_only() {
    let Some(w) = world().await else { return };
    run_all(&w.main).await;
    // SQL error: nothing of the update stays (one transaction), the group is read-only with a lookup code
    let bad = tiec_list_with("ALTER TABLE events ADD COLUMN cot_thu TEXT;\n-- dòng 2\nSELECT * FROM bang_khong_co;");
    let (lookup, text) = apply(&w.main, "tiec", &bad).await.unwrap_err();
    assert!(lookup.starts_with("U-") && lookup.len() == "U-20261219-0905-AB12".len(), "{lookup}");
    // the error says where: database, file and line, step, cause
    assert!(text.starts_with("Ở: Database chính\n"), "{text}");
    assert!(text.contains(&format!("File: {}, dòng 3\n", fake_file())), "{text}");
    assert!(text.contains("Bước: chạy lệnh trong file\n") && text.contains("bang_khong_co"), "{text}");
    assert!(!has_column(&w.main, "events", "cot_thu").await);
    assert_eq!(versions(&w.main, "tiec").await, base("tiec"));
    let err = routing::writer("tiec").err().unwrap();
    assert!(err.contains(&lookup) && err.contains("chỉ xem"), "{err}");
    assert!(routing::writer("ho_so").is_ok(), "nhóm khác vẫn ghi được");
    assert!(transfer::start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap_err().contains(&lookup));
    // fixed and started again: writes allowed
    assert_eq!(apply(&w.main, "tiec", &tiec_list_with(ADD_COLUMN)).await.unwrap(), 1);
    assert!(routing::writer("tiec").is_ok());

    // an update already run whose file was changed afterwards: checksum error
    let changed = tiec_list_with("ALTER TABLE events ADD COLUMN ghi_chu_thu TEXT; -- sửa sau khi đã chạy");
    let (_, text) = apply(&w.main, "tiec", &changed).await.unwrap_err();
    assert!(text.contains("checksum") && text.contains(&format!("File: {}\nBước: kiểm file đã chạy", fake_file())), "{text}");
    assert!(routing::writer("tiec").is_err());
    routing::unblock("tiec");

    // the database holding the group does not answer: read-only, the message holds no address
    let dead = Uuid::from_u128(0x6b31_0000_0000_4000_8000_0000_0000_0d0d);
    routing::extra_pool(dead, "postgres://nguoi_thu:mat_khau_thu@127.0.0.1:1/khong_co", 5).unwrap();
    routing::set("ho_so", Some(dead));
    let (lookup, text) = apply(&w.main, "ho_so", &bundled_for("ho_so").unwrap()).await.unwrap_err();
    assert!(!text.contains("127.0.0.1") && !text.contains("mat_khau_thu") && text.starts_with("Ở: database phụ\nBước: kết nối database"), "{text}");
    assert!(routing::writer("ho_so").err().unwrap().contains(&lookup));
    routing::set("ho_so", None);
    routing::unblock("ho_so");
}

#[tokio::test]
async fn empty_tables_on_main_are_made_again_with_the_new_structure() {
    let Some(w) = world().await else { return };
    run_all(&w.main).await;
    transfer::start(&w.main, Some(w.me), "tiec", Some(w.target_id)).await.unwrap();
    assert_eq!(wait_end(&w.main, "tiec").await.status, "done");
    apply(&w.main, "tiec", &tiec_list_with(ADD_COLUMN)).await.unwrap();
    // an old copy emptied by an earlier build (TRUNCATE): empty tables of the older structure stay on the main database
    sqlx::raw_sql("UPDATE data_group_locations SET old_kept = FALSE, old_database_id = NULL").execute(&w.main).await.unwrap();
    sqlx::raw_sql("INSERT INTO processed_mails (uidl) VALUES ('con-sot')").execute(&w.main).await.unwrap();
    // not empty: refused, nothing dropped
    transfer::start(&w.main, Some(w.me), "tiec", None).await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!(t.status, "failed");
    assert!(t.error_text.contains("vẫn còn dữ liệu"), "{}", t.error_text);
    assert!(has_table(&w.main, "processed_mails").await);
    assert_eq!(routing::database_of("tiec"), Some(w.target_id));
    // empty: dropped and made again like the source (new column), records copied
    sqlx::raw_sql("DELETE FROM processed_mails").execute(&w.main).await.unwrap();
    sqlx::raw_sql("INSERT INTO events (event_key, event_date, slot, ghi_chu_thu) VALUES ('THU/002', '2026-12-02', 18, 'mới')").execute(&w.target).await.unwrap();
    transfer::retry(&w.main, Some(w.me), "tiec").await.unwrap();
    let t = wait_end(&w.main, "tiec").await;
    assert_eq!(t.status, "done", "{t:?}");
    assert!(has_column(&w.main, "events", "ghi_chu_thu").await);
    assert_eq!(versions(&w.main, "tiec").await, plus_one("tiec"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM events WHERE ghi_chu_thu = 'mới'").fetch_one(&w.main).await.unwrap();
    assert_eq!(n, 1);
    routing::set("tiec", None);
}

/// 11a: update 1 of the new group kho_cc_dc makes its tables (and the 4 stage rows) on the database holding it; the
/// group moves like tiec / ho_so and the target does not run update 1 again.
#[tokio::test]
async fn new_group_creates_its_tables_and_moves() {
    let Some(w) = world().await else { return };
    let def = group("kho_cc_dc").unwrap();
    for t in def.tables {
        assert!(!has_table(&w.main, t).await, "{t} chưa được có trước khi chạy cập nhật nhóm");
    }
    assert_eq!(run_all(&w.main).await, 0);
    for t in def.tables {
        assert!(has_table(&w.main, t).await, "{t}");
    }
    assert_eq!(versions(&w.main, "kho_cc_dc").await, base("kho_cc_dc"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM ccdc_thiet_bi WHERE nguon_so <> 'tieu_chuan'").fetch_one(&w.main).await.unwrap();
    assert_eq!(n, 4);
    assert_eq!(apply(&w.main, "kho_cc_dc", &bundled_for("kho_cc_dc").unwrap()).await.unwrap(), 0);
    sqlx::raw_sql(
        "INSERT INTO ccdc_thiet_bi (ma, ten, bo_phan, co_trong_kho) VALUES ('KT-CH-LF-00001', 'Loa full', 'KT', 8);
         INSERT INTO ccdc_tieu_chuan (bo_phan, loai_su_kien, so_line, khach_tu, khach_den) VALUES ('KT', 'Tiệc cưới', 2, 200, 400);
         INSERT INTO ccdc_tieu_chuan_so_luong SELECT t.an_id, b.an_id, 4 FROM ccdc_tieu_chuan t, ccdc_thiet_bi b WHERE b.ma = 'KT-CH-LF-00001';
         INSERT INTO ccdc_sanh (ten, so_line) VALUES ('Sảnh Thử', 2);",
    )
    .execute(&w.main)
    .await
    .unwrap();
    transfer::start(&w.main, Some(w.me), "kho_cc_dc", Some(w.target_id)).await.unwrap();
    let t = wait_end(&w.main, "kho_cc_dc").await;
    assert_eq!(t.status, "done", "{t:?}");
    assert_eq!(versions(&w.target, "kho_cc_dc").await, base("kho_cc_dc"));
    let q: i32 = sqlx::query_scalar("SELECT so_luong FROM ccdc_tieu_chuan_so_luong").fetch_one(&w.target).await.unwrap();
    assert_eq!(q, 4);
    assert_eq!(apply(&w.main, "kho_cc_dc", &bundled_for("kho_cc_dc").unwrap()).await.unwrap(), 0);
    // the foreign key inside the group still holds on the target
    assert!(sqlx::raw_sql("DELETE FROM ccdc_thiet_bi WHERE ma = 'KT-CH-LF-00001'").execute(&w.target).await.is_err());
    transfer::start(&w.main, Some(w.me), "kho_cc_dc", None).await.ok();
    wait_end(&w.main, "kho_cc_dc").await;
    routing::set("kho_cc_dc", None);
}
