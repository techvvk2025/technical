//! TASK-105: kiểm thử đồng bộ sheet với PostgreSQL thật (không cần Google: dữ liệu sheet được đưa thẳng vào).
//! Bỏ qua (pass) khi không có biến môi trường TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public`
//! của database đó, nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::sheet_sources::SheetSourceRow;
use maintenance_dashboard::server::sheet_sync::db::{run_rows, run_rows_opts, RunOpts, SyncError};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|s| s.to_string()).collect()
}

fn source(kind: &str, label: &str) -> SheetSourceRow {
    SheetSourceRow {
        id: Uuid::nil(),
        kind: kind.to_string(),
        label: label.to_string(),
        sheet_id: "x".repeat(30),
        sheet_range: "A:Z".to_string(),
        header_row: 1,
        is_active: true,
        last_check_at: None,
        last_check_ok: None,
        last_check_message: None,
    }
}

/// Tạo bản ghi nguồn thật trong database (cần cho khóa ngoại và để ghi column_map).
async fn insert_source(pool: &PgPool, kind: &str, label: &str, sheet_id: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(kind)
    .bind(label)
    .bind(sheet_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut s = source(kind, label);
    s.id = id;
    s.sheet_id = sheet_id.to_string();
    s
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

fn equipment_sheet() -> Vec<Vec<String>> {
    vec![
        row(&[
            "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "MÃ THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL",
            "NCC BẢO TRÌ", "NĂM SẢN XUẤT", "HẠN BẢO HÀNH", "HÌNH THỨC", "TẦN SUẤT BẢO TRÌ", "TÌNH TRẠNG",
        ]),
        row(&["A0001", "Điện", "Tủ điện", "TD .01", "Tủ điện tầng 1", "Tầng 1", "MD-1", "", "", "", "", "6 tháng", ""]),
        row(&["A0002", "điện", "Đèn", "", "Đèn hành lang", "Tầng 2", "", "", "", "", "", "Không áp dụng", ""]),
        row(&["A0003", "Nước", "Bơm", "BM .01", "Bơm nước", "Hầm", "", "", "", "", "", "", ""]),
    ]
}

fn maintenance_sheet() -> Vec<Vec<String>> {
    vec![
        row(&[
            "NGÀY BẢO TRÌ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "HÌNH THỨC",
            "NỘI DUNG BẢO TRÌ", "HÌNH ẢNH", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ",
        ]),
        row(&["05/01/2025", "A0001", "Điện", "Tủ điện", "Tủ điện tầng 1", "Tầng 1", "Định kỳ", "Vệ sinh", "", "An", "", ""]),
        row(&["05/01/2025", "A0001", "Điện", "Tủ điện", "Tủ điện tầng 1", "Tầng 1", "Định kỳ", "Vệ sinh", "", "An", "", ""]),
        row(&["06/01/2025", "ZZ999", "Điện", "Tủ điện", "Thiết bị lạ", "Tầng 1", "Định kỳ", "Kiểm tra", "", "An", "", ""]),
    ]
}

fn repair_sheet(extra_cause: &str) -> Vec<Vec<String>> {
    vec![
        row(&[
            "NGÀY GHI NHẬN", "NGÀY BẮT ĐẦU SỬA CHỮA", "NGÀY HOÀN THÀNH SỬA CHỮA", "ID THIẾT BỊ", "TÊN THIẾT BỊ",
            "VỊ TRÍ", "Tình Trạng/ Mã lỗi", "NGUYÊN NHÂN", "PHƯƠNG ÁN SỬA CHỮA", "TÌNH TRẠNG SAU SỬA CHỮA",
            "NGƯỜI NHẬP", "NGƯỜI HỖ TRỢ", "GHI CHÚ",
        ]),
        row(&["10/01/2025", "", "", "A0001", "Tủ điện tầng 1", "Tầng 1", "Nhảy aptomat", extra_cause, "", "", "Bình", "", ""]),
        // Không có ID: vẫn phải nhập (tiêu đề lấy từ cột E)
        row(&["11/01/2025", "", "", "", "Cửa kính sảnh", "Sảnh", "Nứt kính", "", "", "", "Bình", "", ""]),
    ]
}

#[tokio::test]
async fn sheet_sync_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // ---------------- Thiết bị ----------------
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;

    // Xem trước: không ghi gì
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), false).await.expect("preview");
    assert!(p.ok, "{}", p.message);
    assert!(!p.committed);
    assert_eq!(p.new_rows, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 0, "preview phải hoàn tác");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment_groups").await, 0, "preview không tạo nhóm");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, 0);

    // Đồng bộ thật
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("commit");
    assert!(p.ok && p.committed, "{}", p.message);
    assert_eq!(p.new_rows, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3);
    // "Điện" và "điện" cùng một nhóm
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment_groups").await, 2);
    // Tần suất: 6 tháng / Không áp dụng / Chưa đặt
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("6 tháng", Some(6)));
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0002'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("Không áp dụng", None));
    let (label, months): (String, Option<i32>) =
        sqlx::query_as("SELECT frequency_label, frequency_months FROM equipment WHERE code = 'A0003'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((label.as_str(), months), ("Chưa đặt", None));
    // Cột D -> device_code, G -> model_code
    let (dc, mc): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT device_code, model_code FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((dc.as_deref(), mc.as_deref()), (Some("TD .01"), Some("MD-1")));
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action = 'CREATE'").await, 3);
    let map: serde_json::Value =
        sqlx::query_scalar("SELECT column_map FROM sheet_sources WHERE id = $1").bind(eq.id).fetch_one(&pool).await.unwrap();
    assert!(map.as_object().is_some_and(|m| !m.is_empty()), "column_map phải được lưu khi commit");

    // Đồng bộ lại: không đổi gì, không tạo thêm lịch sử CREATE/UPDATE
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("resync");
    assert_eq!((p.new_rows, p.updated_rows, p.unchanged_rows), (0, 0, 3), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action IN ('CREATE','UPDATE')").await, 3);

    // Sửa trong app: đổi tần suất A0001 sang 3 tháng và A0003 có model riêng; sheet đổi tên A0001, bỏ trống MODEL
    sqlx::query("UPDATE equipment SET frequency_label = '3 tháng', frequency_months = 3 WHERE code = 'A0001'")
        .execute(&pool).await.unwrap();
    let mut changed = equipment_sheet();
    changed[1][4] = "Tủ điện tầng 1 (mới)".to_string();
    changed[1][6] = String::new(); // MODEL trống: không được xóa MODEL trong app
    let p = run_rows(&pool, actor, &eq, &changed, true).await.expect("update");
    assert_eq!(p.updated_rows, 1, "{p:?}");
    let (name, label, mc): (String, String, Option<String>) =
        sqlx::query_as("SELECT name, frequency_label, model_code FROM equipment WHERE code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!(name, "Tủ điện tầng 1 (mới)");
    assert_eq!(label, "3 tháng", "không ghi đè tần suất của thiết bị đã có");
    assert_eq!(mc.as_deref(), Some("MD-1"), "MODEL trống trong sheet không xóa dữ liệu trong app");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE action = 'UPDATE'").await, 1);

    // Thiết bị có trong app nhưng không có trong sheet: giữ nguyên, chỉ liệt kê
    let only_two: Vec<Vec<String>> = equipment_sheet().into_iter().take(3).collect();
    let p = run_rows(&pool, actor, &eq, &only_two, true).await.expect("subset");
    assert_eq!(p.not_in_sheet_total, 1);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE deleted_at IS NULL").await, 3);

    // ---------------- Lịch sử bảo trì ----------------
    let ml = insert_source(&pool, "maintenance_log", "Bảo trì", &"b".repeat(30)).await;
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), false).await.expect("preview ml");
    assert!(p.ok, "{}", p.message);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 0);
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), true).await.expect("commit ml");
    assert_eq!(p.new_rows, 3, "hai dòng giống hệt nhau vẫn là hai bản ghi: {p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 3);
    assert_eq!(p.unknown_total, 1, "ZZ999 là ID lạ: vẫn nhập nhưng được liệt kê");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 3, "không tự tạo thiết bị");
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), true).await.expect("resync ml");
    assert_eq!(p.new_rows, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_log_entries").await, 3);

    // ---------------- Sửa chữa ----------------
    let rp = insert_source(&pool, "repair_log", "Sửa chữa", &"c".repeat(30)).await;
    let p = run_rows(&pool, actor, &rp, &repair_sheet(""), true).await.expect("commit rp");
    assert!(p.ok, "{}", p.message);
    assert_eq!(p.new_rows, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries WHERE equipment_code IS NULL").await, 1);
    // Điền nguyên nhân sau: cập nhật dòng cũ, không tạo dòng mới
    let p = run_rows(&pool, actor, &rp, &repair_sheet("Quá tải"), true).await.expect("progress");
    assert_eq!((p.new_rows, p.updated_rows), (0, 1), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries").await, 2);
    let cause: Option<String> =
        sqlx::query_scalar("SELECT cause FROM repair_log_entries WHERE equipment_code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!(cause.as_deref(), Some("Quá tải"));

    // Thiếu cột bắt buộc: bị chặn, không ghi gì
    let mut bad = equipment_sheet();
    bad[0][4] = "CỘT LẠ".to_string();
    let before = count(&pool, "SELECT count(*) FROM maintenance_history").await;
    match run_rows(&pool, actor, &eq, &bad, true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("TÊN THIẾT BỊ"), "{m}"),
        other => panic!("phải bị chặn vì thiếu cột: {other:?}"),
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, before);

    // ---------------- Banquet (đọc theo vị trí cột C..G) ----------------
    use maintenance_dashboard::event_visual::sync::run_rows as banquet_run;
    let bq = |date: &str, time: &str, name: &str, guests: &str, hall: &str| row(&["", "", date, time, name, guests, hall]);
    let header = row(&["", "", "DATE", "TIME", "SỰ KIỆN", "KHÁCH", "SẢNH"]);
    let bs = insert_source(&pool, "banquet", "Lịch Banquet", &"d".repeat(30)).await;
    let sheet1 = vec![
        header.clone(),
        bq("3/1/2026", "11:00 - 14:00", "Tiệc A", "100", "Sảnh 1"),
        bq("4/1/2026", "18:00 - 22:00", "Tiệc B", "200", "Sảnh 2"),
    ];
    // Xem trước: đếm đúng và KHÔNG ghi gì
    let p = banquet_run(&pool, actor, &bs, sheet1.clone(), false).await.expect("preview banquet");
    assert!(p.ok && !p.committed, "{p:?}");
    assert_eq!((p.total_rows, p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (2, 2, 0, 0), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 0);
    // Đồng bộ thật
    let p = banquet_run(&pool, actor, &bs, sheet1.clone(), true).await.expect("commit banquet");
    assert!(p.committed && p.message.contains("2 dòng"), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source' AND summary LIKE 'Đồng bộ Banquet%'").await, 1);
    // Sheet đổi: bỏ Tiệc B, thêm Tiệc C. Xem trước: 1 mới, 1 không đổi, 1 sẽ bị xóa; bảng chưa đổi
    let sheet2 = vec![
        header.clone(),
        bq("3/1/2026", "11:00 - 14:00", "Tiệc A", "100", "Sảnh 1"),
        bq("5/1/2026", "11:00 - 14:00", "Tiệc C", "50", "Sảnh 3"),
    ];
    let p = banquet_run(&pool, actor, &bs, sheet2.clone(), false).await.expect("preview 2");
    assert_eq!((p.new_rows, p.unchanged_rows, p.not_in_sheet_total), (1, 1, 1), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc B'").await, 1);
    banquet_run(&pool, actor, &bs, sheet2, true).await.expect("commit 2");
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc B'").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events WHERE event_name = 'Tiệc C'").await, 1);
    // Sheet không có dòng ngày hợp lệ: bị chặn, giữ nguyên dữ liệu cũ
    match banquet_run(&pool, actor, &bs, vec![header], true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("giữ nguyên"), "{m}"),
        other => panic!("phải bị chặn khi không có dòng hợp lệ: {other:?}"),
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM banquet_events").await, 2);
}

async fn fresh_pool() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('tester', 'Tester', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    Some((pool, actor))
}

/// TASK-112: hidden equipment is never re-created; bad codes are rejected like the form does.
#[tokio::test]
async fn sync_hidden_and_bad_codes() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("commit");
    assert_eq!(p.new_rows, 3, "{p:?}");

    // TC-06: hide A0002, sync again -> not re-created
    sqlx::query("UPDATE equipment SET deleted_at = now() WHERE code = 'A0002'").execute(&pool).await.unwrap();
    for commit in [false, true] {
        let p = run_rows(&pool, actor, &eq, &equipment_sheet(), commit).await.expect("hidden sync");
        assert_eq!(p.new_rows, 0, "{p:?}");
        assert!(p.message.contains("bỏ qua 1 thiết bị đang ẩn"), "{}", p.message);
        assert!(p.issues.iter().any(|i| i.message.contains("đang ẩn") && i.message.contains("bỏ qua")), "{p:?}");
        assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE upper(code) = 'A0002'").await, 1);
    }
    // Legacy duplicate (hidden + active): the active one is updated, nothing added
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, frequency_label) \
         SELECT 'A0002', 'Tên cũ', group_id, 'Chưa đặt' FROM equipment WHERE code = 'A0001'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("dup sync");
    assert_eq!((p.new_rows, p.updated_rows), (0, 1), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE upper(code) = 'A0002'").await, 2);
    assert_eq!(
        count(&pool, "SELECT count(*) FROM equipment WHERE code = 'A0002' AND deleted_at IS NULL AND name = 'Đèn hành lang'").await,
        1
    );

    // TC-07 + AC-05: bad codes are skipped with an error, lower-case code is stored upper-case
    let mut sheet = equipment_sheet();
    sheet.push(row(&["A/0104", "Điện", "Đèn", "", "Đèn x", "", "", "", "", "", "", "", ""]));
    sheet.push(row(&["A 0103", "Điện", "Đèn", "", "Đèn y", "", "", "", "", "", "", "", ""]));
    sheet.push(row(&["a0200", "Điện", "Đèn", "", "Đèn z", "", "", "", "", "", "", "", ""]));
    let p = run_rows(&pool, actor, &eq, &sheet, true).await.expect("bad codes");
    assert_eq!((p.new_rows, p.error_rows), (1, 2), "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE code IN ('A/0104', 'A 0103')").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment WHERE code = 'A0200'").await, 1);
}

/// TASK-112 TC-08/09: a held lock makes preview and commit return Busy at once, writing nothing; other kinds are not blocked.
#[tokio::test]
async fn sync_lock_busy() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;
    let ml = insert_source(&pool, "maintenance_log", "Bảo trì", &"b".repeat(30)).await;

    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(7310222, 1)").execute(&mut *holder).await.unwrap();
    for commit in [false, true] {
        let r = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            run_rows(&pool, actor, &eq, &equipment_sheet(), commit),
        )
        .await
        .expect("must not wait for the lock");
        assert!(matches!(r, Err(SyncError::Busy)), "{r:?}");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, 0);
    // TC-09: another kind is unaffected
    let p = run_rows(&pool, actor, &ml, &maintenance_sheet(), true).await.expect("other kind");
    assert!(p.ok, "{}", p.message);
    // Released -> works again
    holder.rollback().await.unwrap();
    let p = run_rows(&pool, actor, &eq, &equipment_sheet(), true).await.expect("after release");
    assert_eq!(p.new_rows, 3, "{p:?}");
}

/// TASK-112 TC-05: several repair rows change progress in one statement; NULL dates are handled.
#[tokio::test]
async fn sync_repair_progress_batch() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    let rp = insert_source(&pool, "repair_log", "Sửa chữa", &"c".repeat(30)).await;
    let p = run_rows(&pool, actor, &rp, &repair_sheet(""), true).await.expect("commit rp");
    assert_eq!(p.new_rows, 2, "{p:?}");
    let mut s = repair_sheet("Quá tải");
    s[1][1] = "12/01/2025".into(); // started
    s[2][7] = "Vỡ do va chạm".into(); // cause of the row without ID
    s[2][8] = "Thay kính".into();
    s[2][2] = "15/01/2025".into(); // completed
    let p = run_rows(&pool, actor, &rp, &s, true).await.expect("batch");
    assert_eq!((p.new_rows, p.updated_rows), (0, 2), "{p:?}");
    assert_eq!(p.changes.len(), 2, "{p:?}");
    let (cause, started, completed): (Option<String>, Option<chrono::NaiveDate>, Option<chrono::NaiveDate>) =
        sqlx::query_as("SELECT cause, started_on, completed_on FROM repair_log_entries WHERE equipment_code = 'A0001'")
            .fetch_one(&pool).await.unwrap();
    assert_eq!(cause.as_deref(), Some("Quá tải"));
    assert_eq!(started, chrono::NaiveDate::from_ymd_opt(2025, 1, 12));
    assert_eq!(completed, None);
    let (cause, solution, completed): (Option<String>, Option<String>, Option<chrono::NaiveDate>) =
        sqlx::query_as("SELECT cause, solution, completed_on FROM repair_log_entries WHERE equipment_code IS NULL")
            .fetch_one(&pool).await.unwrap();
    assert_eq!((cause.as_deref(), solution.as_deref()), (Some("Vỡ do va chạm"), Some("Thay kính")));
    assert_eq!(completed, chrono::NaiveDate::from_ymd_opt(2025, 1, 15));
}

/// "Thêm lần sửa chữa" (2a): a row added by hand (origin 'manual', fingerprint 'manual:<id>') is never deleted or
/// overwritten by a sync, even when the sheet has a row with the same date, device and condition.
#[tokio::test]
async fn sync_leaves_manual_repairs_alone() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    maintenance_dashboard::server::databases::group_migrations::run_bundled_on(&pool, "lich_su_sua_chua").await.expect("cập nhật nhóm");
    sqlx::query(
        "INSERT INTO repair_log_entries (equipment_code, recorded_on, title, location, status, cause, entered_by, fingerprint, origin) \
         VALUES ('A0001', '2025-01-10', 'Tủ điện tầng 1', 'Tầng 1', 'Nhảy aptomat', 'Ghi tay', 'Người thử', 'manual:thu-1', 'manual')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let rp = insert_source(&pool, "repair_log", "Sửa chữa", &"c".repeat(30)).await;
    run_rows(&pool, actor, &rp, &repair_sheet(""), true).await.expect("commit rp");
    run_rows(&pool, actor, &rp, &repair_sheet("Quá tải"), true).await.expect("progress");
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries").await, 3, "2 dòng Sheet + 1 dòng tay");
    let (cause, origin): (Option<String>, String) =
        sqlx::query_as("SELECT cause, origin FROM repair_log_entries WHERE fingerprint = 'manual:thu-1'").fetch_one(&pool).await.unwrap();
    assert_eq!((cause.as_deref(), origin.as_str()), (Some("Ghi tay"), "manual"), "dòng tay giữ nguyên");
    assert_eq!(count(&pool, "SELECT count(*) FROM repair_log_entries WHERE origin = 'sheet'").await, 2);
}

fn big_equipment_sheet(n: usize, name_suffix: &str) -> Vec<Vec<String>> {
    let mut v = vec![row(&[
        "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "MÃ THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL",
        "NCC BẢO TRÌ", "NĂM SẢN XUẤT", "HẠN BẢO HÀNH", "HÌNH THỨC", "TẦN SUẤT BẢO TRÌ", "TÌNH TRẠNG",
    ])];
    for i in 1..=n {
        let code = format!("B{i:04}");
        let name = format!("Thiết bị {i}{name_suffix}");
        v.push(row(&[&code, "Điện", "Đèn", "", &name, "Tầng 1", "", "", "", "", "", "6 tháng", ""]));
    }
    v
}

/// TASK-113 TC-05/06: too few valid rows, or a sheet of the wrong type, is refused before anything is written.
#[tokio::test]
async fn sync_refuses_wrong_sheet() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;

    let mut sheet = big_equipment_sheet(10, "");
    for r in sheet.iter_mut().skip(5) {
        r[0] = r[0].replace('B', "B/"); // 5 bad codes... make it 6 below
    }
    let p = run_rows(&pool, actor, &eq, &sheet, true).await.expect("ok result");
    assert!(!p.ok && p.message.contains("Chỉ 4/10"), "{}", p.message);
    assert_eq!(p.issues.iter().filter(|i| i.severity == "ERROR").count(), 6, "{p:?}");
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 0);

    // all rows invalid: the 50 % message wins over "nothing to sync"
    let mut all_bad = big_equipment_sheet(3, "");
    for r in all_bad.iter_mut().skip(1) {
        r[0] = "X/1".into();
    }
    let p = run_rows(&pool, actor, &eq, &all_bad, false).await.expect("ok result");
    assert!(!p.ok && p.message.contains("Chỉ 0/3"), "{}", p.message);

    // maintenance-log sheet in an equipment source
    match run_rows(&pool, actor, &eq, &maintenance_sheet(), true).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("không phải Danh sách thiết bị"), "{m}"),
        other => panic!("phải bị chặn: {other:?}"),
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM equipment").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history").await, 0);
}

/// TASK-113 TC-07..10: large changes need a confirmation tied to the previewed data hash.
#[tokio::test]
async fn sync_mass_change_needs_confirmation() {
    let Some((pool, actor)) = fresh_pool().await else { return };
    let eq = insert_source(&pool, "equipment", "Thiết bị", &"a".repeat(30)).await;
    let base = big_equipment_sheet(12, "");
    let p = run_rows(&pool, actor, &eq, &base, true).await.expect("seed");
    assert_eq!(p.new_rows, 12, "{p:?}");

    // rename 7 of 12
    let mut changed = base.clone();
    for r in changed.iter_mut().skip(1).take(7) {
        r[4].push_str(" (mới)");
    }
    let preview = run_rows_opts(&pool, actor, &eq, &changed, &RunOpts::preview()).await.expect("preview");
    assert!(preview.ok && !preview.confirm_reason.is_empty(), "{preview:?}");
    assert!(!preview.data_hash.is_empty());
    let renamed = "SELECT count(*) FROM equipment WHERE name LIKE '%(mới)'";
    let hist = "SELECT count(*) FROM maintenance_history WHERE action = 'UPDATE'";
    let hist_before = count(&pool, hist).await;

    // not confirmed / confirmed without a hash / the scheduler: all refused, nothing written
    for opts in [
        RunOpts { commit: true, confirmed: false, expected_hash: Some(preview.data_hash.clone()) },
        RunOpts { commit: true, confirmed: true, expected_hash: None },
        RunOpts::auto(),
    ] {
        let p = run_rows_opts(&pool, actor, &eq, &changed, &opts).await.expect("refused");
        assert!(!p.ok && !p.committed && !p.confirm_reason.is_empty(), "{p:?}");
        assert!(p.message.contains("Cần người xác nhận"), "{}", p.message);
        assert_eq!(count(&pool, renamed).await, 0);
        assert_eq!(count(&pool, hist).await, hist_before);
    }

    // sheet changed after the preview: refused even when confirmed
    let mut later = changed.clone();
    later[8][4].push_str(" x");
    let opts = RunOpts { commit: true, confirmed: true, expected_hash: Some(preview.data_hash.clone()) };
    match run_rows_opts(&pool, actor, &eq, &later, &opts).await {
        Err(SyncError::Blocked(m)) => assert!(m.contains("đã thay đổi"), "{m}"),
        other => panic!("phải bị từ chối: {other:?}"),
    }
    assert_eq!(count(&pool, renamed).await, 0);

    // confirmed + same hash: committed
    let p = run_rows_opts(&pool, actor, &eq, &changed, &opts).await.expect("commit");
    assert!(p.ok && p.committed, "{p:?}");
    assert_eq!(count(&pool, renamed).await, 7);

    // small change with a matching hash needs no confirmation
    let mut small = changed.clone();
    small[12][4].push_str(" nhỏ");
    let pv = run_rows_opts(&pool, actor, &eq, &small, &RunOpts::preview()).await.expect("preview small");
    assert!(pv.confirm_reason.is_empty(), "{pv:?}");
    let opts = RunOpts { commit: true, confirmed: false, expected_hash: Some(pv.data_hash.clone()) };
    let p = run_rows_opts(&pool, actor, &eq, &small, &opts).await.expect("commit small");
    assert!(p.ok && p.committed && p.updated_rows == 1, "{p:?}");
}
