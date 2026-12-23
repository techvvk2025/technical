//! Lịch sử bảo trì với PostgreSQL thật: danh sách, thêm tay, xóa, nhập file CSV (dự phòng), dùng chung dấu vân tay với sheet.
//! Bỏ qua (pass) khi không có biến môi trường TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public`
//! của database đó, nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use chrono::{Duration, NaiveDate};
use maintenance_dashboard::api::history::HistoryFilter;
use maintenance_dashboard::server::auto_plan as plan;
use maintenance_dashboard::server::history::{self, HistoryError, NewEntry};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn entry(code: &str, date: &str, content: &str) -> NewEntry {
    NewEntry {
        code: code.into(),
        date: date.into(),
        form: "Định kỳ".into(),
        content: content.into(),
        performed_by: "An".into(),
        helper: String::new(),
        note: String::new(),
    }
}

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('hist', 'Người thử', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn history_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    let actor = admin(&pool).await;
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện')").execute(&pool).await.unwrap();
    for (code, name, months) in [("A0001", "Tủ điện", 6), ("A0002", "Máy phát", 1)] {
        sqlx::query(
            "INSERT INTO equipment (code, name, group_id, frequency_label, frequency_months) \
             VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = 'Điện'), $3, $4)",
        )
        .bind(code)
        .bind(name)
        .bind(format!("{months} tháng"))
        .bind(months)
        .execute(&pool)
        .await
        .unwrap();
    }
    let today = plan::today(&pool).await.unwrap();
    let year = chrono::Datelike::year(&today);
    let day = |back: i64| (today - Duration::days(back)).format("%d/%m/%Y").to_string();

    // ---- Thêm tay ----
    let msg = history::add_entry(&pool, actor, entry("a0001", &day(30), "Vệ sinh tủ"), today).await.unwrap();
    assert!(msg.contains("A0001"), "ID được chuẩn hóa theo danh sách thiết bị: {msg}");
    let dup = history::add_entry(&pool, actor, entry("A0001", &day(30), "Vệ sinh tủ"), today).await;
    assert!(matches!(dup, Err(HistoryError::Invalid(m)) if m.contains("giống hệt")));
    let future = (today + Duration::days(1)).format("%d/%m/%Y").to_string();
    assert!(matches!(
        history::add_entry(&pool, actor, entry("A0001", &future, "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("sau hôm nay")
    ));
    assert!(matches!(
        history::add_entry(&pool, actor, entry("KHONGCO", &day(1), "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("Không tìm thấy thiết bị")
    ));
    assert!(matches!(
        history::add_entry(&pool, actor, entry("A0001", "31/02/2026", "x"), today).await,
        Err(HistoryError::Invalid(m)) if m.contains("không đọc được")
    ));

    // Dòng nhập từ file CSV trước đây (đã bỏ chức năng nhập) vẫn giữ và hiện như cũ
    for (code, back, content, fp) in [("A0002", 10, "Chạy thử tải", "csv-1"), ("A0002", 10, "Chạy thử tải", "csv-2"), ("A0099", 5, "Kiểm tra kho", "csv-3")] {
        sqlx::query("INSERT INTO maintenance_log_entries (equipment_code, performed_on, content, fingerprint, origin, created_by) VALUES ($1, $2, $3, $4, 'file', $5)")
            .bind(code)
            .bind(today - Duration::days(back))
            .bind(content)
            .bind(fp)
            .bind(actor)
            .execute(&pool)
            .await
            .unwrap();
    }

    // Cùng một lần bảo trì từ Google Sheet (cùng dấu vân tay) không bị nhân đôi
    let fp = format!(
        "{}#1",
        maintenance_dashboard::server::sheet_sync::parse::fingerprint(&[
            &(today - Duration::days(30)).format("%Y-%m-%d").to_string(),
            "A0001",
            "Định kỳ",
            "Vệ sinh tủ",
        ])
    );
    let same: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_log_entries WHERE fingerprint = $1")
        .bind(&fp)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(same, 1, "dòng thêm tay dùng chung dấu vân tay với sheet");

    // ---- Danh sách ----
    let all = history::list(&pool, year, &HistoryFilter::default(), today).await.unwrap();
    assert_eq!(all.stats.entries, 4);
    assert_eq!((all.stats.manual, all.stats.file, all.stats.sheet), (1, 3, 0));
    assert_eq!(all.stats.unknown_devices, 1);
    let a2: Vec<_> = all.items.iter().filter(|i| i.code == "A0002").collect();
    assert_eq!(a2.len(), 2);
    // "Kỳ kế tiếp" chỉ ở MỘT dòng gần nhất của thiết bị có tần suất
    assert_eq!(a2.iter().filter(|i| !i.next_due.is_empty()).count(), 1);
    let unknown = all.items.iter().find(|i| i.code == "A0099").unwrap();
    assert!(!unknown.known && unknown.next_due.is_empty());
    let manual = all.items.iter().find(|i| i.origin == "manual").unwrap();
    assert!(manual.known);
    // Tìm kiếm / nguồn
    let only_file = history::list(&pool, year, &HistoryFilter { origin: "file".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(only_file.total, 3);
    let found = history::list(&pool, year, &HistoryFilter { search: "vệ sinh".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(found.total, 1);
    let grp = history::list(&pool, year, &HistoryFilter { group: "Điện".into(), ..Default::default() }, today).await.unwrap();
    assert_eq!(grp.total, 3, "ID lạ không thuộc nhóm nào");

    // Ô lọc có điều kiện: nhóm "Điện" chỉ còn tháng có dòng của nhóm; nhóm không có dữ liệu thì không còn tháng nào
    let mut months: Vec<u32> = grp.items.iter().map(|i| i.date[3..5].parse().unwrap()).collect();
    months.sort();
    months.dedup();
    let f = history::facets(&pool, year, &HistoryFilter { group: "Điện".into(), ..Default::default() }).await.unwrap();
    assert_eq!((f.groups, f.months), (vec!["Điện".to_string()], months));
    let none = history::facets(&pool, year, &HistoryFilter { group: "Nước".into(), ..Default::default() }).await.unwrap();
    assert!(none.months.is_empty());

    // Kế hoạch tự tính dùng được ngay dữ liệu từ file/nhập tay
    let (from, to) = plan::year_bounds(year).unwrap();
    let devices = plan::load_devices(&pool, "", "", from - Duration::days(400), to).await.unwrap();
    let a1 = devices.iter().find(|x| x.code == "A0001").unwrap();
    assert_eq!(a1.last, Some(today - Duration::days(30)));

    // ---- Xóa ----
    let id = manual.id.clone();
    assert!(history::delete_entry(&pool, actor, &id).await.unwrap().contains("Đã xóa"));
    assert!(matches!(history::delete_entry(&pool, actor, &id).await, Err(HistoryError::Invalid(m)) if m.contains("Không tìm thấy")));
    // B6: dòng từ Google Sheet cũng xóa được; chưa khai nguồn Sheet nào thì không có gì chờ duyệt
    let sheet_id: Uuid = sqlx::query_scalar(
        "INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint) VALUES ('A0001', $1, 'fp-sheet') RETURNING id",
    )
    .bind(d(2020, 1, 1))
    .fetch_one(&pool)
    .await
    .unwrap();
    let m = history::delete_entry(&pool, actor, &sheet_id.to_string()).await.unwrap();
    assert!(m.contains("Đã xóa") && !m.contains("chờ Admin"), "{m}");
    let cho: i64 = sqlx::query_scalar("SELECT count(*) FROM sheet_cho_ghi").fetch_one(&pool).await.unwrap();
    assert_eq!(cho, 0);
    assert!(matches!(history::delete_entry(&pool, actor, "không-phải-uuid").await, Err(HistoryError::Invalid(_))));
    let audit: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'maintenance_log'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit, 3, "một dòng thêm tay + hai dòng xóa");

    // ---- Kỳ kế tiếp: quá hạn = hạn <= hôm nay (N-1) ----
    let a2_last = today - Duration::days(10);
    let due = plan::next_due(a2_last, 1).unwrap();
    let overdue_on = |t: NaiveDate| {
        let pool = pool.clone();
        async move {
            let rows = history::list(&pool, year, &HistoryFilter::default(), t).await.unwrap();
            let it = rows.items.iter().find(|i| i.code == "A0002" && !i.next_due.is_empty()).expect("kỳ kế tiếp của A0002").clone();
            it.next_overdue
        }
    };
    assert!(overdue_on(due).await, "hạn đúng hôm nay = quá hạn");
    assert!(overdue_on(due + Duration::days(3)).await);
    assert!(!overdue_on(due - Duration::days(1)).await, "hạn ngày mai = chưa quá hạn");
    let a99 = history::list(&pool, year, &HistoryFilter::default(), due).await.unwrap();
    assert!(a99.items.iter().find(|i| i.code == "A0099").unwrap().next_due.is_empty(), "ID lạ không có kỳ kế tiếp");

    // ---- Lọc Loại ----
    sqlx::query("UPDATE equipment SET type_label = 'LOA FULL' WHERE code = 'A0001'").execute(&pool).await.unwrap();
    sqlx::query("UPDATE equipment SET type_label = 'AMPLY' WHERE code = 'A0002'").execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO maintenance_log_entries (equipment_code, performed_on, sheet_type, sheet_group, fingerprint, origin) \
         VALUES ('Z0001', $1, 'MIC', 'Ngoài', 'fp-z1', 'sheet')",
    )
    .bind(today - Duration::days(2))
    .execute(&pool)
    .await
    .unwrap();
    let by_type = |t: &str| HistoryFilter { type_label: t.into(), ..Default::default() };
    let amply = history::list(&pool, year, &by_type("AMPLY"), today).await.unwrap();
    assert_eq!(amply.total, 2);
    assert!(amply.items.iter().all(|i| i.code == "A0002" && i.type_label == "AMPLY"));
    let mic = history::list(&pool, year, &by_type("MIC"), today).await.unwrap();
    assert_eq!(mic.total, 1, "ID chưa có trong danh sách dùng LOẠI ghi trên Sheet");
    assert_eq!((mic.items[0].type_label.as_str(), mic.items[0].group_name.as_str()), ("MIC", "Ngoài"));
    let none_type = history::list(&pool, year, &by_type("KHONG-CO"), today).await.unwrap();
    assert_eq!(none_type.total, 0);
    let no_type_row = history::list(&pool, year, &HistoryFilter::default(), today).await.unwrap();
    assert!(no_type_row.items.iter().any(|i| i.code == "A0099" && i.type_label.is_empty()), "dòng không có Loại hiện '' khi không lọc");
    let both = HistoryFilter { type_label: "LOA FULL".into(), group: "Điện".into(), month: chrono::Datelike::month(&(today - Duration::days(30))) as i32, ..Default::default() };
    let both = history::list(&pool, year, &both, today).await.unwrap();
    assert!(both.items.iter().all(|i| i.code == "A0001" && i.type_label == "LOA FULL"));
}
