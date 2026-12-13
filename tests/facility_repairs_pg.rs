//! Sửa chữa cơ sở trên PostgreSQL thật: báo hỏng, Nhận sửa có lưu (một người duy nhất, kể cả bấm cùng lúc), hoàn tất,
//! trả lại, ghi chú, phân quyền theo người nhận, lọc/tìm/phân trang. Chỉ dùng dữ liệu giả.
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. TỰ XÓA và tạo lại schema `public`: chỉ trỏ vào database thử.
#![cfg(feature = "ssr")]

use maintenance_dashboard::api::facility_repairs::*;
use maintenance_dashboard::server::db;
use maintenance_dashboard::server::facility_repairs as fr;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn user(pool: &PgPool, name: &str, role: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id")
        .bind(name)
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn device(pool: &PgPool, group: Uuid, code: &str, name: &str, location: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO equipment (code, name, group_id, location, frequency_label, model_code) VALUES ($1, $2, $3, $4, 'Hàng quý', 'MD-1') RETURNING id")
        .bind(code)
        .bind(name)
        .bind(group)
        .bind(location)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn err<T: std::fmt::Debug>(r: Result<T, fr::RepairError>) -> String {
    r.unwrap_err().to_string()
}

#[tokio::test]
async fn report_claim_complete_flow() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");

    let boss = user(&pool, "boss", "ADMIN").await;
    let a = user(&pool, "ky_thuat_a", "EDITOR").await;
    let b = user(&pool, "ky_thuat_b", "EDITOR").await;
    let g1: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('Lạnh') RETURNING id").fetch_one(&pool).await.unwrap();
    let g2: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('Pha chế') RETURNING id").fetch_one(&pool).await.unwrap();
    let tu = device(&pool, g1, "TD-014", "Tủ đông 2 cánh", "Bếp chính").await;
    let may = device(&pool, g2, "MC-007", "Máy pha cà phê", "Sảnh").await;
    let xay = device(&pool, g2, "MX-002", "Máy xay 100%_x", "Quầy bar").await;
    sqlx::query("INSERT INTO maintenance_log_entries (equipment_code, performed_on, form, fingerprint) VALUES ('mc-007', '2026-11-12', 'Bảo trì định kỳ', 'f1')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO repair_log_entries (equipment_code, recorded_on, title, fingerprint) VALUES ('MC-007', '2026-09-03', 'Thay gioăng', 'f2')").execute(&pool).await.unwrap();

    // Báo hỏng: kiểm tra đầu vào
    let s = |id: Uuid| id.to_string();
    assert!(err(fr::report(&pool, a, &s(tu), "  ", SEVERITY_USABLE).await).contains("Mô tả"));
    assert!(err(fr::report(&pool, a, &s(tu), "Không lạnh", "KHAC").await).contains("mức độ"));
    assert!(err(fr::report(&pool, a, "không-phải-uuid", "x", SEVERITY_USABLE).await).contains("không hợp lệ"));
    assert!(err(fr::report(&pool, a, &s(Uuid::max()), "x", SEVERITY_USABLE).await).contains("Không tìm thấy thiết bị"));
    assert!(err(fr::report(&pool, a, &s(tu), &"a".repeat(1001), SEVERITY_USABLE).await).contains("dài quá"));

    let (_, tu_req) = fr::report(&pool, a, &s(tu), "Không lạnh", SEVERITY_STOPPED).await.unwrap();
    let (_, may_req) = fr::report(&pool, b, &s(may), "Máy không ra hơi", SEVERITY_USABLE).await.unwrap();
    // báo trùng khi đang xử lý bị từ chối
    assert!(err(fr::report(&pool, b, &s(tu), "Báo lại", SEVERITY_USABLE).await).contains("đã có yêu cầu sửa đang xử lý"));

    // Danh sách: Ngưng hoạt động lên trước; lọc, tìm, nhóm
    let rows = fr::list(&pool, &RepairFilter::default()).await.unwrap();
    assert_eq!((rows.total, rows.counts.open, rows.counts.in_progress, rows.counts.done_today), (2, 2, 0, 0));
    assert_eq!(rows.items[0].code, "TD-014", "ngưng hoạt động xếp trước");
    assert_eq!(rows.items[0].reported_by_name, "ky_thuat_a");
    let by_group = fr::list(&pool, &RepairFilter { group: "Pha chế".into(), ..Default::default() }).await.unwrap();
    assert_eq!(by_group.items.len(), 1);
    assert_eq!(by_group.items[0].code, "MC-007");
    let search = fr::list(&pool, &RepairFilter { search: "bếp".into(), ..Default::default() }).await.unwrap();
    assert_eq!(search.items.len(), 1);
    let wild = fr::list(&pool, &RepairFilter { search: "%".into(), ..Default::default() }).await.unwrap();
    assert_eq!(wild.items.len(), 0, "ký tự % phải được xử lý như chữ thường, không khớp mọi dòng");

    // Nhận sửa: chỉ một người nhận được, kể cả bấm cùng lúc
    let (r1, r2) = tokio::join!(fr::claim(&pool, a, &tu_req), fr::claim(&pool, b, &tu_req));
    assert!(r1.is_ok() ^ r2.is_ok(), "đúng một người nhận được: {r1:?} / {r2:?}");
    let (winner, loser, loser_msg) = if r1.is_ok() { (a, b, r2.unwrap_err().to_string()) } else { (b, a, r1.unwrap_err().to_string()) };
    assert!(loser_msg.contains("đã nhận sửa") && loser_msg.contains("trước bạn"), "{loser_msg}");
    let rows = fr::list(&pool, &RepairFilter { status: STATUS_IN_PROGRESS.into(), ..Default::default() }).await.unwrap();
    assert_eq!(rows.items.len(), 1);
    assert_eq!(rows.items[0].claimed_by_id.as_deref(), Some(winner.to_string().as_str()), "người nhận được lưu");
    assert!(rows.items[0].claimed_at.is_some(), "giờ nhận được lưu");
    assert_eq!(rows.counts.open, 1);
    assert_eq!(rows.counts.in_progress, 1);
    assert!(err(fr::claim(&pool, winner, &tu_req).await).contains("rồi"), "tự nhận lần hai");

    // Người không nhận không được trả lại / hoàn tất / ghi chú; Admin thì được
    assert!(err(fr::release(&pool, loser, false, &tu_req, "").await).contains("mới trả lại hàng đợi"));
    assert!(err(fr::complete(&pool, loser, false, &tu_req, "").await).contains("mới hoàn tất"));
    assert!(err(fr::add_note(&pool, loser, false, &tu_req, "chen ngang").await).contains("mới ghi chú"));
    fr::add_note(&pool, winner, false, &tu_req, "Đã kiểm tra block, cần thay gas").await.unwrap();
    assert!(err(fr::add_note(&pool, winner, false, &tu_req, "   ").await).contains("Nhập"));

    // Trả lại hàng đợi: về OPEN, xóa người nhận, người kia nhận được
    fr::release(&pool, winner, false, &tu_req, "Chờ vật tư").await.unwrap();
    let state: (String, Option<Uuid>) = sqlx::query_as("SELECT status, claimed_by FROM facility_repairs WHERE id = $1").bind(Uuid::parse_str(&tu_req).unwrap()).fetch_one(&pool).await.unwrap();
    assert_eq!(state, ("OPEN".to_string(), None));
    assert!(err(fr::release(&pool, winner, false, &tu_req, "").await).contains("đang sửa"));
    fr::claim(&pool, loser, &tu_req).await.unwrap();

    // Admin hoàn tất thay người nhận được
    fr::complete(&pool, boss, true, &tu_req, "Nạp gas, thay rơ-le").await.unwrap();
    assert!(err(fr::complete(&pool, boss, true, &tu_req, "").await).contains("đang sửa"));
    assert!(err(fr::add_note(&pool, boss, true, &tu_req, "x").await).contains("đã xong"));
    assert!(err(fr::claim(&pool, a, &tu_req).await).contains("đã xong"));
    let done = fr::list(&pool, &RepairFilter { status: FILTER_DONE_TODAY.into(), ..Default::default() }).await.unwrap();
    assert_eq!(done.items.len(), 1);
    assert_eq!(done.counts.done_today, 1);

    // Sau khi xong, thiết bị báo hỏng lại được
    let (_, again) = fr::report(&pool, a, &s(tu), "Lại không lạnh", SEVERITY_USABLE).await.unwrap();
    assert_ne!(again, tu_req);

    // Chi tiết: thông số + lịch sử có sẵn + dòng thời gian
    let d = fr::detail(&pool, &may_req).await.unwrap().unwrap();
    assert_eq!((d.code.as_str(), d.model_code.as_deref(), d.group_name.as_str()), ("MC-007", Some("MD-1"), "Pha chế"));
    assert_eq!(d.last_maintenance.as_deref(), Some("12/11/2026 · Bảo trì định kỳ"));
    assert_eq!(d.last_repair.as_deref(), Some("03/09/2026 · Thay gioăng"));
    assert_eq!(d.events.len(), 1);
    assert_eq!(d.events[0].kind, "REPORT");
    let dt = fr::detail(&pool, &tu_req).await.unwrap().unwrap();
    let kinds: Vec<&str> = dt.events.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["REPORT", "CLAIM", "NOTE", "RELEASE", "CLAIM", "DONE"]);
    assert_eq!(dt.resolution.as_deref(), Some("Nạp gas, thay rơ-le"));
    assert!(dt.last_maintenance.is_none() && dt.last_repair.is_none(), "chưa có dữ liệu thì để trống");
    assert!(fr::detail(&pool, "không-phải-uuid").await.unwrap().is_none());

    // Tìm thiết bị khi báo hỏng: tối thiểu 2 ký tự, ký tự đặc biệt không thành mẫu tìm
    assert!(fr::search_devices(&pool, "m").await.unwrap().is_empty());
    let hits = fr::search_devices(&pool, "mx-002").await.unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, xay.to_string());
    assert_eq!(fr::search_devices(&pool, "100%_x").await.unwrap().len(), 1);
    assert_eq!(fr::search_devices(&pool, "%%").await.unwrap().len(), 0);
    assert_eq!(fr::groups(&pool).await.unwrap(), ["Lạnh", "Pha chế"]);

    // Phân trang: 25 thiết bị hỏng, trang 2 còn 5 dòng; trang vượt quá bị kéo về trang cuối
    for i in 0..25 {
        let id = device(&pool, g1, &format!("BULK-{i:02}"), &format!("Thiết bị {i}"), "Kho").await;
        fr::report(&pool, a, &s(id), "Hỏng", SEVERITY_USABLE).await.unwrap();
    }
    let p2 = fr::list(&pool, &RepairFilter { page: 2, page_size: 20, ..Default::default() }).await.unwrap();
    assert_eq!((p2.total, p2.items.len(), p2.page), (27, 7, 2));
    let p9 = fr::list(&pool, &RepairFilter { page: 9, page_size: 20, ..Default::default() }).await.unwrap();
    assert_eq!(p9.page, 2);

    // Thiết bị bị ẩn không còn nằm trong hàng đợi và không báo được
    sqlx::query("UPDATE equipment SET deleted_at = now() WHERE id = $1").bind(may).execute(&pool).await.unwrap();
    assert!(err(fr::report(&pool, a, &s(may), "x", SEVERITY_USABLE).await).contains("Không tìm thấy"));
    let after = fr::list(&pool, &RepairFilter::default()).await.unwrap();
    assert!(after.items.iter().all(|i| i.code != "MC-007"));

    // Nhật ký thay đổi ghi từng thao tác
    let logged: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'facility_repair'").fetch_one(&pool).await.unwrap();
    assert!(logged >= 10, "chỉ ghi {logged} dòng nhật ký");
    // Tài khoản đã có thao tác không xóa được (ràng buộc khóa ngoại)
    assert!(sqlx::query("DELETE FROM users WHERE id = $1").bind(a).execute(&pool).await.is_err());
}
