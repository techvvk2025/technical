//! Phần 2 (I1 a): đọc khi các nhóm Bảo trì / Phiếu nằm ở nhiều database phải ra ĐÚNG như khi tất cả nằm ở database
//! chính. Need TEST_DATABASE_URL (main), TEST_TARGET_DATABASE_URL and TEST_EXTRA_DATABASE_URL (two extra databases):
//! ALL THREE are wiped (DROP SCHEMA public): throwaway databases only, run with `--test-threads=1`. Fake data only.

use std::time::Duration;

use chrono::NaiveDate;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::history::HistoryFilter;
use crate::api::repair_history::RepairFilter;
use crate::server::databases::{group_migrations, lookup, routing, store, transfer};

const CODES: [&str; 4] = [lookup::THIET_BI, lookup::BAO_TRI, lookup::SUA_CHUA, lookup::PHIEU];

struct World {
    main: PgPool,
    target: PgPool,
    extra: PgPool,
    target_id: Uuid,
    extra_id: Uuid,
    me: Uuid,
}

async fn wipe(url: &str) -> PgPool {
    let p = PgPoolOptions::new().max_connections(4).connect(url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    p
}

async fn world() -> Option<World> {
    let (Ok(url), Ok(turl), Ok(xurl)) = (
        std::env::var("TEST_DATABASE_URL"),
        std::env::var("TEST_TARGET_DATABASE_URL"),
        std::env::var("TEST_EXTRA_DATABASE_URL"),
    ) else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL / TEST_TARGET_DATABASE_URL / TEST_EXTRA_DATABASE_URL");
        return None;
    };
    std::env::remove_var("CHUYEN_DU_LIEU_GIA_LAP");
    for code in CODES {
        routing::set(code, None);
        routing::unblock(code);
    }
    let main = wipe(&url).await;
    crate::server::db::run_migrations(&main).await.expect("chạy migration");
    // the group updates (gỡ khóa ngoại khác nhóm) as at startup
    assert_eq!(group_migrations::run_all(&main).await, 0, "cập nhật cấu trúc theo nhóm lỗi");
    let target = wipe(&turl).await;
    let extra = wipe(&xurl).await;
    std::env::set_var("DATABASE_URL", &url);
    let me: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Quản trị', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&main)
    .await
    .unwrap();
    store::add(&main, Some(me), "Database đích", &turl).await.expect("thêm database đích");
    store::add(&main, Some(me), "Database phụ", &xurl).await.expect("thêm database phụ");
    let id_of = |name: &'static str| {
        let main = main.clone();
        async move { sqlx::query_scalar::<_, Uuid>("SELECT id FROM data_databases WHERE name = $1").bind(name).fetch_one(&main).await.unwrap() }
    };
    let target_id = id_of("Database đích").await;
    let extra_id = id_of("Database phụ").await;
    Some(World { main, target, extra, target_id, extra_id, me })
}

/// Fake data of the four groups: 3 devices, maintenance rows (one unknown ID), repair rows, two finished tickets.
async fn seed(w: &World) {
    let p = &w.main;
    sqlx::raw_sql(
        "INSERT INTO equipment_groups (name) VALUES ('Điện'), ('Nước'); \
         INSERT INTO equipment (code, name, group_id, type_label, location, frequency_label, frequency_months) VALUES \
           ('A0001', 'Tủ điện', (SELECT id FROM equipment_groups WHERE name = 'Điện'), 'TỦ', 'Tầng 1', '3 tháng', 3), \
           ('A0002', 'Bơm', (SELECT id FROM equipment_groups WHERE name = 'Nước'), 'BƠM', 'Tầng 2', '6 tháng', 6), \
           ('A0003', 'Quạt', (SELECT id FROM equipment_groups WHERE name = 'Điện'), 'QUẠT', 'Tầng 3', '1 tháng', 1); \
         INSERT INTO maintenance_log_entries (equipment_code, performed_on, form, content, performed_by, fingerprint, origin) VALUES \
           ('A0001', '2026-02-10', 'Định kỳ', 'Vệ sinh', 'An', 'm1', 'manual'), \
           ('a0002', '2026-03-15', 'Định kỳ', 'Thay dầu', 'Bình', 'm2', 'file'), \
           ('ZZ999', '2026-04-01', 'Đột xuất', 'Máy lạ', 'Chi', 'm3', 'sheet'), \
           ('A0003', '2026-05-20', 'Định kỳ', 'Kiểm tra', 'An', 'm4', 'manual'); \
         INSERT INTO repair_log_entries (equipment_code, recorded_on, started_on, completed_on, title, location, status, cause, solution, status_after, entered_by, fingerprint) VALUES \
           ('a0001', '2026-03-05', '2026-03-05', '2026-03-05', 'Tủ điện', 'Sảnh', 'Mất nguồn', 'Mòn', 'Thay', 'Tốt', 'An', 'r1'), \
           ('ZZ999', '2026-03-20', '2026-03-20', '2026-03-20', 'Máy lạ', 'Sảnh', 'Hỏng', 'Mòn', 'Thay', 'Tốt', 'An', 'r2'), \
           (NULL, '2026-05-02', '2026-05-02', '2026-05-02', 'Rò nước', 'Sảnh', 'Rò', 'Mòn', 'Thay', 'Tốt', 'An', 'r3');",
    )
    .execute(p)
    .await
    .unwrap();
    for (code, done) in [("A0002", "2026-03-12 03:00:00+00"), ("A0003", "2026-04-02 03:00:00+00")] {
        sqlx::query(
            "INSERT INTO facility_repairs (equipment_id, description, status, reported_by, reported_at, claimed_by, claimed_at, done_by, done_at, resolution, location_detail) \
             VALUES ((SELECT id FROM equipment WHERE code = $1), 'Hỏng thử', 'DONE', $2, $3::timestamptz - interval '2 days', $2, $3::timestamptz - interval '1 day', $2, $3::timestamptz, 'Đã sửa', '')",
        )
        .bind(code)
        .bind(w.me)
        .bind(done)
        .execute(p)
        .await
        .unwrap();
    }
}

/// Everything the four groups show that reads across groups (equipment lookup, user names).
#[derive(Debug, PartialEq)]
struct Reads {
    history: crate::api::history::HistoryRows,
    devices: Vec<crate::server::auto_plan::Device>,
    repairs: crate::api::repair_history::RepairRows,
    repairs_group: crate::api::repair_history::RepairRows,
    options: Vec<(String, String)>,
    equipment_total: i64,
}

async fn reads(main: &PgPool) -> Reads {
    let today = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let hf = HistoryFilter {
        month: 0,
        group: String::new(),
        type_label: String::new(),
        origin: String::new(),
        search: String::new(),
        page: 1,
        page_size: 50,
    };
    let history = crate::server::history::list(main, 2026, &hf, today).await.expect("lịch sử bảo trì");
    let (from, to) = crate::server::auto_plan::year_bounds(2026).unwrap();
    let devices = crate::server::auto_plan::load_devices(main, "", "", from, to).await.expect("kế hoạch");
    let rf = RepairFilter { month: 0, group: String::new(), type_label: String::new(), page: 1, page_size: 50 };
    let repairs = crate::server::repair_history::list(main, 2026, &rf).await.expect("lịch sử sửa chữa");
    let rf = RepairFilter { group: "Điện".into(), ..rf };
    let repairs_group = crate::server::repair_history::list(main, 2026, &rf).await.expect("lịch sử sửa chữa theo nhóm");
    let options = crate::server::history::device_options(main).await.expect("chọn thiết bị").into_iter().map(|d| (d.code, d.name)).collect();
    let filter = crate::api::equipment::EquipmentFilter { page: 1, page_size: 50, ..Default::default() };
    let equipment_total = crate::server::equipment::list(main, &filter).await.expect("danh sách thiết bị").total;
    Reads { history, devices, repairs, repairs_group, options, equipment_total }
}

async fn move_to(w: &World, code: &str, to: Uuid) {
    transfer::start(&w.main, Some(w.me), code, Some(to)).await.unwrap_or_else(|e| panic!("chuyển {code}: {e}"));
    for _ in 0..600 {
        let t = transfer::last_transfer(&w.main, code).await.unwrap().unwrap();
        if t.status != "running" && !routing::is_moving(code) {
            assert_eq!(t.status, "done", "chuyển {code}: {t:?}");
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("chuyển {code} không xong sau 60 giây");
}

async fn lookup_kind(pool: &PgPool) -> Option<String> {
    sqlx::query_scalar("SELECT CASE c.relkind WHEN 'v' THEN 'view' WHEN 'r' THEN 'table' END FROM pg_class c \
                         JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relname = 'equipment_lookup'")
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn lookup_codes(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT code FROM equipment_lookup WHERE deleted_at IS NULL ORDER BY code").fetch_all(pool).await.unwrap()
}

fn reset_routing() {
    for code in CODES {
        routing::set(code, None);
    }
}

/// Bảo trì → database đích, Phiếu → database phụ; Thiết bị + Sửa chữa ở lại database chính (bản sao: view ở chính,
/// bảng ở hai database phụ).
#[tokio::test]
async fn split_maintenance_and_tickets_reads_like_one_database() {
    let Some(w) = world().await else { return };
    seed(&w).await;
    assert_eq!(lookup_kind(&w.main).await.as_deref(), Some("view"), "database mới: bản sao là view");
    let one = reads(&w.main).await;
    assert_eq!(one.history.total, 4);
    assert_eq!(one.repairs.total, 5, "{:?}", one.repairs);
    assert_eq!(one.equipment_total, 3);

    move_to(&w, lookup::BAO_TRI, w.target_id).await;
    move_to(&w, lookup::PHIEU, w.extra_id).await;
    assert_eq!(routing::database_of(lookup::BAO_TRI), Some(w.target_id));
    assert_eq!(routing::database_of(lookup::PHIEU), Some(w.extra_id));
    assert_eq!(lookup_kind(&w.main).await.as_deref(), Some("view"));
    assert_eq!(lookup_kind(&w.target).await.as_deref(), Some("table"));
    assert_eq!(lookup_kind(&w.extra).await.as_deref(), Some("table"));
    // A4 (b): the extra database already holds a group
    assert!(transfer::preview(&w.main, lookup::SUA_CHUA, Some(w.target_id)).await.unwrap_err().contains("một nhóm"));

    let split = reads(&w.main).await;
    assert_eq!(split, one, "đọc ở nhiều database phải giống một database");
    // ticket numbers continue on the new database (sequence used by a default, not owned by a column)
    let seq = |p: PgPool| async move { sqlx::query_scalar::<_, i64>("SELECT last_value FROM facility_repair_code_seq").fetch_one(&p).await.unwrap() };
    assert_eq!(seq(w.extra.clone()).await, seq(w.main.clone()).await);

    // C2 (a): a device added on the main database reaches both copies right after the write
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, type_label, location, frequency_label, frequency_months) \
         VALUES ('A0004', 'Đèn', (SELECT id FROM equipment_groups WHERE name = 'Điện'), 'ĐÈN', 'Tầng 4', '1 tháng', 1)",
    )
    .execute(&w.main)
    .await
    .unwrap();
    lookup::after_equipment_write(&w.main).await;
    let want = vec!["A0001", "A0002", "A0003", "A0004"];
    assert_eq!(lookup_codes(&w.target).await, want);
    assert_eq!(lookup_codes(&w.extra).await, want);
    assert!(lookup::pending_text(lookup::BAO_TRI).is_none());
    reset_routing();
}

/// Thiết bị → database đích, Sửa chữa → database phụ; Bảo trì + Phiếu ở lại database chính (bản sao là bảng ở chính).
#[tokio::test]
async fn split_equipment_and_repairs_reads_like_one_database() {
    let Some(w) = world().await else { return };
    seed(&w).await;
    let one = reads(&w.main).await;

    move_to(&w, lookup::THIET_BI, w.target_id).await;
    move_to(&w, lookup::SUA_CHUA, w.extra_id).await;
    assert_eq!(lookup_kind(&w.main).await.as_deref(), Some("table"), "chính không còn giữ thiết bị: bản sao là bảng");
    assert_eq!(lookup_kind(&w.target).await, None, "database chỉ giữ thiết bị: không cần bản sao");
    assert_eq!(lookup_kind(&w.extra).await.as_deref(), Some("table"));

    let split = reads(&w.main).await;
    assert_eq!(split, one, "đọc ở nhiều database phải giống một database");

    // hiding a device on its database: the copies follow
    sqlx::query("UPDATE equipment SET deleted_at = now() WHERE code = 'A0003'").execute(&w.target).await.unwrap();
    lookup::after_equipment_write(&w.main).await;
    assert_eq!(lookup_codes(&w.main).await, vec!["A0001", "A0002"]);
    assert_eq!(lookup_codes(&w.extra).await, vec!["A0001", "A0002"]);
    reset_routing();
}

/// B1 (a): the group update removes the foreign keys from the three dependent groups to other groups, keeps the ones
/// inside a group (B2 a).
#[tokio::test]
async fn group_updates_drop_only_cross_group_keys() {
    let Some(w) = world().await else { return };
    let keys: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.relname::text, r.relname::text FROM pg_constraint k JOIN pg_class c ON c.oid = k.conrelid \
         JOIN pg_class r ON r.oid = k.confrelid WHERE k.contype = 'f' ORDER BY 1, 2",
    )
    .fetch_all(&w.main)
    .await
    .unwrap();
    let group_of = |t: &str| {
        crate::api::databases::GROUPS.iter().find(|g| g.tables.contains(&t)).map(|g| g.code).unwrap_or("he_thong")
    };
    for (from, to) in &keys {
        let g = group_of(from);
        if [lookup::BAO_TRI, lookup::SUA_CHUA, lookup::PHIEU].contains(&g) {
            assert_eq!(g, group_of(to), "khóa ngoại khác nhóm còn sót: {from} → {to}");
        }
    }
    assert!(keys.contains(&("facility_repair_events".into(), "facility_repairs".into())), "khóa trong nhóm phải giữ");
    assert!(keys.contains(&("plan_months".into(), "maintenance_plans".into())));
    assert!(!keys.iter().any(|(f, t)| f == "facility_repairs" && t == "users"));
}

/// "Thêm lần sửa chữa" (1b 2a 3a 4a) when Lịch sử sửa chữa lives on an extra database: the device list and the check
/// come from the copy there, the row is written there (not on the main database), the log goes to the main database;
/// deleting works there too and Sheet rows stay.
#[tokio::test]
async fn manual_repairs_on_an_extra_database() {
    use crate::server::repair_history::{add_entry, delete_entry, device_options, NewRepair};
    let Some(w) = world().await else { return };
    seed(&w).await;
    move_to(&w, lookup::SUA_CHUA, w.extra_id).await;
    let col: Option<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns WHERE table_name = 'repair_log_entries' AND column_name = 'origin'",
    )
    .fetch_optional(&w.extra)
    .await
    .unwrap();
    assert_eq!(col.as_deref(), Some("origin"), "cột origin đi theo nhóm sang database phụ");

    let devices = device_options(&w.main).await.expect("chọn thiết bị");
    assert_eq!(devices.iter().map(|d| (d.code.as_str(), d.location.as_str())).collect::<Vec<_>>(), [("A0001", "Tầng 1"), ("A0002", "Tầng 2"), ("A0003", "Tầng 3")]);
    let today = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    let entry = NewRepair {
        code: "A0002".into(),
        recorded_on: "20/05/2026".into(),
        status: "Bơm kêu".into(),
        cause: String::new(),
        solution: "Thay vòng bi".into(),
        status_after: "Tốt".into(),
        started_on: "21/05/2026".into(),
        completed_on: String::new(),
    };
    add_entry(&w.main, w.me, "Quản trị", entry, today).await.expect("thêm");
    let on = |p: PgPool| async move {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM repair_log_entries WHERE origin = 'manual'").fetch_one(&p).await.unwrap()
    };
    assert_eq!((on(w.extra.clone()).await, on(w.main.clone()).await), (1, 0), "ghi ở database đang giữ nhóm");
    let logged: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'repair_log' AND action = 'CREATE'")
        .fetch_one(&w.main)
        .await
        .unwrap();
    assert_eq!(logged, 1, "nhật ký ở database chính");

    let rf = RepairFilter { month: 0, group: String::new(), type_label: String::new(), page: 1, page_size: 50 };
    let rows = crate::server::repair_history::list(&w.main, 2026, &rf).await.expect("đọc");
    assert_eq!(rows.total, 6);
    let manual = rows.items.iter().find(|i| i.deletable).expect("dòng tay");
    assert_eq!((manual.code.as_str(), manual.location.as_str(), manual.group_name.as_str()), ("A0002", "Tầng 2", "Nước"));
    assert_eq!(rows.items.iter().filter(|i| i.deletable).count(), 1, "dòng Sheet và phiếu không xóa được");
    let sheet = rows.items.iter().find(|i| i.id.starts_with("log:") && !i.deletable).unwrap();
    assert!(delete_entry(&w.main, w.me, &sheet.id).await.is_err());
    delete_entry(&w.main, w.me, &manual.id).await.expect("xóa");
    assert_eq!(on(w.extra.clone()).await, 0);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM repair_log_entries").fetch_one(&w.extra).await.unwrap();
    assert_eq!(left, 3, "3 dòng Sheet còn nguyên");

    // the group update failed: the group is read-only, writing is refused
    routing::block(lookup::SUA_CHUA, "U-TEST", "thử");
    let again = NewRepair {
        code: "A0001".into(),
        recorded_on: "20/05/2026".into(),
        status: "Hỏng".into(),
        cause: String::new(),
        solution: String::new(),
        status_after: String::new(),
        started_on: String::new(),
        completed_on: String::new(),
    };
    assert!(add_entry(&w.main, w.me, "Quản trị", again, today).await.is_err(), "nhóm chỉ xem thì không ghi");
    routing::unblock(lookup::SUA_CHUA);
    reset_routing();
}
