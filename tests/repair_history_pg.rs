//! Lịch sử sửa chữa với PostgreSQL thật: gộp dòng sheet + phiếu MAINTENANCE REQUIRED đã xong, lọc, phân trang.
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public` của database đó,
//! nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use maintenance_dashboard::api::repair_history::RepairFilter;
use maintenance_dashboard::server::repair_history;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

fn filter(month: i32, group: &str, type_label: &str, page: i64, page_size: i64) -> RepairFilter {
    RepairFilter { month, group: group.into(), type_label: type_label.into(), page, page_size }
}

async fn log_row(pool: &PgPool, code: Option<&str>, on: &str, title: &str, status: &str, fp: &str) {
    sqlx::query(
        "INSERT INTO repair_log_entries (equipment_code, recorded_on, started_on, completed_on, title, location, status, cause, solution, status_after, entered_by, fingerprint) \
         VALUES ($1, $2::date, $2::date, $2::date, $3, 'Sảnh', $4, 'Mòn', 'Thay', 'Tốt', 'An', $5)",
    )
    .bind(code)
    .bind(on)
    .bind(title)
    .bind(status)
    .bind(fp)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn repair_history_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    let user: sqlx::types::Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('rep', 'Người ghi', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for g in ["Điện", "Nước"] {
        sqlx::query("INSERT INTO equipment_groups (name) VALUES ($1)").bind(g).execute(&pool).await.unwrap();
    }
    for (code, name, group, kind) in [("A0001", "Tủ điện", "Điện", "TỦ"), ("A0002", "Bơm", "Nước", "BƠM"), ("A0003", "Quạt", "Điện", "QUẠT")] {
        sqlx::query(
            "INSERT INTO equipment (code, name, group_id, type_label, location, frequency_label, frequency_months) \
             VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = $3), $4, 'Tầng 1', '6 tháng', 6)",
        )
        .bind(code)
        .bind(name)
        .bind(group)
        .bind(kind)
        .execute(&pool)
        .await
        .unwrap();
    }
    let a1: sqlx::types::Uuid = sqlx::query_scalar("SELECT id FROM equipment WHERE code = 'A0001'").fetch_one(&pool).await.unwrap();
    let a2: sqlx::types::Uuid = sqlx::query_scalar("SELECT id FROM equipment WHERE code = 'A0002'").fetch_one(&pool).await.unwrap();
    let a3: sqlx::types::Uuid = sqlx::query_scalar("SELECT id FROM equipment WHERE code = 'A0003'").fetch_one(&pool).await.unwrap();

    // Three sheet rows (one with an unknown ID, one without any ID)
    log_row(&pool, Some("a0001"), "2026-03-05", "Tủ điện", "Mất nguồn", "f1").await;
    log_row(&pool, Some("ZZ999"), "2026-03-20", "Máy lạ", "Hỏng", "f2").await;
    log_row(&pool, None, "2026-05-02", "Rò nước hành lang", "Rò", "f3").await;
    // Finished ticket with a device (report 2026-03-10 +07, done 2026-03-12)
    sqlx::query(
        "INSERT INTO facility_repairs (equipment_id, description, status, reported_by, reported_at, claimed_by, claimed_at, done_by, done_at, resolution, location_detail) \
         VALUES ($1, 'Bơm kêu to', 'DONE', $2, '2026-03-09 18:00:00+00', $2, '2026-03-10 02:00:00+00', $2, '2026-03-12 03:00:00+00', 'Thay vòng bi', '')",
    )
    .bind(a2)
    .bind(user)
    .execute(&pool)
    .await
    .unwrap();
    // Ticket without a device (DONE) and ticket not finished: neither may show
    sqlx::query(
        "INSERT INTO facility_repairs (equipment_id, description, status, reported_by, reported_at, done_by, done_at) \
         VALUES (NULL, 'Cửa kẹt', 'DONE', $1, '2026-03-11 01:00:00+00', $1, '2026-03-13 01:00:00+00')",
    )
    .bind(user)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO facility_repairs (equipment_id, description, status, reported_by, reported_at, claimed_by, claimed_at) \
         VALUES ($1, 'Quạt chậm', 'IN_PROGRESS', $2, '2026-03-11 01:00:00+00', $2, '2026-03-11 02:00:00+00')",
    )
    .bind(a3)
    .bind(user)
    .execute(&pool)
    .await
    .unwrap();
    let _ = a1;

    // ---- Merge + order (newest recorded first): 2026-05-02 (no ID), 03-20 (unknown), 03-10 (ticket), 03-05 (sheet) ----
    let all = repair_history::list(&pool, 2026, &filter(0, "", "", 1, 30)).await.unwrap();
    assert_eq!(all.total, 4);
    let names: Vec<&str> = all.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["Rò nước hành lang", "Máy lạ", "Bơm", "Tủ điện"]);
    let (no_id, unknown, ticket, sheet) = (&all.items[0], &all.items[1], &all.items[2], &all.items[3]);
    assert!(no_id.code.is_empty() && !no_id.known && no_id.group_name.is_empty());
    assert!(!unknown.known && unknown.type_label.is_empty() && unknown.group_name.is_empty());
    assert!(ticket.id.starts_with("mr:") && ticket.known);
    assert_eq!(ticket.recorded_on, "10/03/2026", "ngày báo giờ Việt Nam (UTC 18:00 ngày 9 = ngày 10)");
    assert_eq!((ticket.started_on.as_str(), ticket.completed_on.as_str()), ("10/03/2026", "12/03/2026"));
    assert_eq!(ticket.status, "Bơm kêu to");
    assert_eq!(ticket.solution, "Thay vòng bi");
    assert_eq!(ticket.status_after, "Hoạt động bình thường");
    assert_eq!(ticket.entered_by, "Người ghi");
    assert_eq!((ticket.group_name.as_str(), ticket.type_label.as_str(), ticket.location.as_str()), ("Nước", "BƠM", "Tầng 1"));
    assert!(ticket.ticket.starts_with("SC-"));
    assert!(sheet.id.starts_with("log:") && sheet.known && sheet.code == "a0001");
    assert_eq!((sheet.name.as_str(), sheet.group_name.as_str(), sheet.type_label.as_str()), ("Tủ điện", "Điện", "TỦ"));
    assert_eq!(sheet.location, "Sảnh", "vị trí ghi trong dòng được ưu tiên");

    // ---- Filters ----
    let march = repair_history::list(&pool, 2026, &filter(3, "", "", 1, 30)).await.unwrap();
    assert_eq!(march.total, 3);
    let may = repair_history::list(&pool, 2026, &filter(5, "", "", 1, 30)).await.unwrap();
    assert_eq!(may.total, 1);
    let other_year = repair_history::list(&pool, 2025, &filter(0, "", "", 1, 30)).await.unwrap();
    assert_eq!((other_year.total, other_year.items.len()), (0, 0));
    let water = repair_history::list(&pool, 2026, &filter(0, "Nước", "", 1, 30)).await.unwrap();
    assert_eq!(water.items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["Bơm"], "lọc nhóm áp cho cả phiếu MR");
    let kind = repair_history::list(&pool, 2026, &filter(0, "", "TỦ", 1, 30)).await.unwrap();
    assert_eq!(kind.total, 1);
    let both = repair_history::list(&pool, 2026, &filter(3, "Điện", "BƠM", 1, 30)).await.unwrap();
    assert_eq!(both.total, 0);

    // ---- Paging (page size is clamped to 10..=100, so add rows) ----
    for i in 0..25 {
        log_row(&pool, Some("A0003"), "2026-06-01", &format!("Quạt {i}"), "Hỏng", &format!("p{i}")).await;
    }
    let p1 = repair_history::list(&pool, 2026, &filter(0, "", "", 1, 10)).await.unwrap();
    assert_eq!((p1.total, p1.items.len(), p1.page, p1.total_pages()), (29, 10, 1, 3));
    let p3 = repair_history::list(&pool, 2026, &filter(0, "", "", 3, 10)).await.unwrap();
    assert_eq!((p3.items.len(), p3.page), (9, 3));
    let past = repair_history::list(&pool, 2026, &filter(0, "", "", 99, 10)).await.unwrap();
    assert_eq!((past.page, past.items.len()), (3, 9), "trang vượt quá bị kẹp về trang cuối");
    let ids: std::collections::HashSet<String> = [&p1, &p3].iter().flat_map(|p| p.items.iter().map(|i| i.id.clone())).collect();
    assert_eq!(ids.len(), 19, "không trùng dòng giữa các trang");

    // A hidden device keeps its ticket (listed by equipment_id) but a hidden device is "unknown" for sheet rows
    sqlx::query("UPDATE equipment SET deleted_at = now() WHERE code = 'A0002'").execute(&pool).await.unwrap();
    let after = repair_history::list(&pool, 2026, &filter(3, "", "", 1, 30)).await.unwrap();
    let t = after.items.iter().find(|i| i.id.starts_with("mr:")).expect("phiếu vẫn hiện");
    assert!(!t.known, "thiết bị đã ẩn: ID không còn link");
    assert_eq!(t.group_name, "Nước");
}
