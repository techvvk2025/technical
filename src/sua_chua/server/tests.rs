//! Sửa chữa trên PostgreSQL thật + máy Google giả: báo sửa và quy tắc vị trí, xem theo bộ phận, quy trình xác nhận/nhận/kết quả,
//! duyệt hủy, đồng bộ Sheet (tiêu đề, nhập dòng cũ, ghi đè đúng dòng, giữ cột riêng, chạy lặp không nhân đôi), ảnh lên Drive,
//! lịch chạy nền. Chỉ dùng dữ liệu giả. Bỏ qua (pass) khi không có TEST_DATABASE_URL.
//! TỰ XÓA và tạo lại schema `public`: chỉ trỏ vào database thử, chạy với `--test-threads=1`.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::google::Google;
use super::repo::{self, Actor};
use super::{fake, store, sync};
use crate::sua_chua::api::*;

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    crate::server::db::run_migrations(&pool).await.expect("chạy migration");
    // Cập nhật cấu trúc của nhóm Phiếu yêu cầu (`migrations_nhom/phieu_yeu_cau/`), như lúc app khởi động
    crate::server::databases::group_migrations::run_bundled_on(&pool, "phieu_yeu_cau").await.expect("cập nhật nhóm Phiếu yêu cầu");
    std::env::remove_var("GOOGLE_SA_KEY_JSON");
    std::env::remove_var("GOOGLE_SA_KEY_FILE");
    crate::server::google_keys::clear_for_test();
    Some(pool)
}

struct World {
    pool: PgPool,
    boss: Actor,
    tech_a: Actor,
    tech_b: Actor,
    bep: Actor,
    bar: Actor,
    dept_bep: Uuid,
    cat_equipment: Uuid,
    cat_building: Uuid,
    tu_dong: Uuid,
    may_xay: Uuid,
}

async fn mk_user(pool: &PgPool, name: &str, role: &str, dept: Option<Uuid>) -> Actor {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role, department_id) VALUES ($1, $2, 'x', $3, $4) RETURNING id")
        .bind(name)
        .bind(format!("Tên {name}"))
        .bind(role)
        .bind(dept)
        .fetch_one(pool)
        .await
        .unwrap();
    Actor { id, full_name: format!("Tên {name}"), department_id: dept, is_admin: role == "ADMIN", is_head: false, is_tech: role != "VIEWER", can_handle: role != "VIEWER", can_report: true, tech_editor: role != "VIEWER", outcomes: crate::sua_chua::logic::OUTCOMES.iter().map(|o| o.0).collect(), can_detail: true }
}

async fn world() -> Option<World> {
    let pool = fresh_pool().await?;
    let dept_bep: Uuid = sqlx::query_scalar("INSERT INTO departments (name, code) VALUES ('Bếp', 'BEP') RETURNING id").fetch_one(&pool).await.unwrap();
    let dept_bar: Uuid = sqlx::query_scalar("INSERT INTO departments (name, code) VALUES ('Bar', 'BAR') RETURNING id").fetch_one(&pool).await.unwrap();
    let boss = mk_user(&pool, "boss", "ADMIN", None).await;
    let tech_a = mk_user(&pool, "ky_thuat_a", "EDITOR", None).await;
    let tech_b = mk_user(&pool, "ky_thuat_b", "EDITOR", None).await;
    let bep = mk_user(&pool, "nv_bep", "VIEWER", Some(dept_bep)).await;
    let bar = mk_user(&pool, "nv_bar", "VIEWER", Some(dept_bar)).await;
    let g: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('Lạnh') RETURNING id").fetch_one(&pool).await.unwrap();
    let dev = |code: &'static str, name: &'static str, loc: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, Uuid>("INSERT INTO equipment (code, name, group_id, location, frequency_label) VALUES ($1, $2, $3, $4, 'Hàng quý') RETURNING id")
                .bind(code)
                .bind(name)
                .bind(g)
                .bind(loc)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let tu_dong = dev("TD-014", "Tủ đông 2 cánh", "Bếp chính").await;
    let may_xay = dev("MX-002", "Máy xay 100%_x", "Quầy bar").await;
    let cat = |name: &'static str| {
        let pool = pool.clone();
        async move { sqlx::query_scalar::<_, Uuid>("SELECT id FROM repair_categories WHERE name = $1").bind(name).fetch_one(&pool).await.unwrap() }
    };
    let cat_equipment = cat("Thiết bị điện").await;
    let cat_building = cat("Cơ sở vật chất").await;
    Some(World { pool, boss, tech_a, tech_b, bep, bar, dept_bep, cat_equipment, cat_building, tu_dong, may_xay })
}

fn input(cat: Uuid, equipment: Option<Uuid>, target: &str, detail: &str, priority: &str) -> ReportInput {
    ReportInput {
        category_id: cat.to_string(),
        equipment_id: equipment.map(|e| e.to_string()).unwrap_or_default(),
        target: target.into(),
        detail: detail.into(),
        description: "Hư hỏng, cần kiểm tra".into(),
        quantity: 1,
        unit: "cái".into(),
        priority: priority.into(),
    }
}

fn err<T: std::fmt::Debug>(r: Result<T, repo::RepairError>) -> String {
    r.unwrap_err().to_string()
}

fn result(outcome: &str, reason: &str) -> ResultInput {
    ResultInput { outcome: outcome.into(), reason: reason.into(), ..Default::default() }
}

async fn status_of(pool: &PgPool, id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM facility_repairs WHERE id = $1").bind(Uuid::parse_str(id).unwrap()).fetch_one(pool).await.unwrap()
}

fn tab_filter(tab: &str) -> RepairFilter {
    RepairFilter { tab: tab.into(), ..Default::default() }
}

#[tokio::test]
async fn report_rules_and_visibility() {
    let Some(w) = world().await else { return };
    let p = &w.pool;

    // Cửa (hạng mục "Bắt buộc vị trí"): bắt buộc ô Vị trí, kể cả khi chọn thiết bị (S3, S4: đã bỏ ô Khu vực)
    assert!(err(repo::report(p, &w.bep, &input(w.cat_building, None, "Cửa", "", "URGENT")).await).contains("Nhập vị trí"));
    assert!(err(repo::report(p, &w.bep, &input(w.cat_building, None, "Cửa", " ", "URGENT")).await).contains("Nhập vị trí"));
    assert!(err(repo::report(p, &w.bep, &input(w.cat_building, Some(w.may_xay), "Cửa", "", "URGENT")).await).contains("Nhập vị trí"));
    assert!(err(repo::report(p, &w.bep, &input(w.cat_building, None, "", "cửa kho", "URGENT")).await).contains("tên hạng mục"));
    assert!(err(repo::report(p, &w.bep, &input(w.cat_building, None, "Cửa", "cửa kho", "KHAC")).await).contains("mức độ"));
    assert!(err(repo::report(p, &w.bep, &ReportInput { category_id: String::new(), ..input(w.cat_building, None, "Cửa", "b", "URGENT") }).await).contains("hạng mục"));
    assert!(err(repo::report(p, &w.bep, &ReportInput { description: "  ".into(), ..input(w.cat_building, None, "Cửa", "b", "URGENT") }).await).contains("mô tả"));
    assert!(err(repo::report(p, &w.bep, &ReportInput { quantity: 0, ..input(w.cat_building, None, "Cửa", "b", "URGENT") }).await).contains("Số lượng"));
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repairs").fetch_one(p).await.unwrap(), 0, "báo sai thì không lưu gì");

    let (_, door) = repo::report(p, &w.bep, &input(w.cat_building, None, "Cửa", "cửa kho lạnh", "WEEKLY")).await.unwrap();
    // thiết bị điện, có chọn thiết bị: không bắt nhập vị trí (lấy từ thiết bị)
    let (_, fridge) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    // báo trùng khi thiết bị còn yêu cầu đang xử lý
    assert!(err(repo::report(p, &w.bar, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await).contains("đã có yêu cầu sửa đang xử lý"));
    // người khác bộ phận báo cái của riêng mình
    let (_, bar_req) = repo::report(p, &w.bar, &input(w.cat_equipment, Some(w.may_xay), "", "", "MONTHLY")).await.unwrap();

    // Mã yêu cầu theo năm và tăng dần; dữ liệu người báo/bộ phận tự điền
    let d = repo::detail(p, &w.tech_a, &door).await.unwrap().unwrap();
    assert!(d.item.code.starts_with("SC-") && d.item.code.len() == "SC-2026-000001".len(), "{}", d.item.code);
    assert_eq!(d.item.department, "Bếp");
    assert_eq!(d.item.requester, "Tên nv_bep");
    assert_eq!(d.item.location, "cửa kho lạnh");
    assert_eq!((d.area.as_str(), d.location_detail.as_str()), ("", "cửa kho lạnh"), "cột KHU VỰC để trống");
    let f = repo::detail(p, &w.tech_a, &fridge).await.unwrap().unwrap();
    assert_eq!(f.item.target, "Tủ đông 2 cánh");
    assert_eq!(f.item.location, "Bếp chính", "vị trí lấy từ thiết bị");
    assert_eq!((f.area.as_str(), f.location_detail.as_str()), ("", "Bếp chính"));
    assert_eq!(f.item.equipment_code.as_deref(), Some("TD-014"));

    // Kỹ thuật thấy tất cả; Cấp thiết lên trước
    let all = repo::list(p, &w.tech_a, &tab_filter("OPEN")).await.unwrap();
    assert_eq!(all.total, 3);
    assert_eq!(all.items[0].priority, "URGENT");
    assert_eq!(all.items[2].priority, "MONTHLY");
    assert_eq!(all.counts.open, 3);
    // Người xem thường chỉ thấy của bộ phận mình
    let mine = repo::list(p, &w.bep, &tab_filter("OPEN")).await.unwrap();
    assert_eq!(mine.total, 2);
    assert_eq!(mine.counts.open, 2);
    assert_eq!(repo::list(p, &w.bar, &tab_filter("OPEN")).await.unwrap().total, 1);
    assert!(repo::detail(p, &w.bar, &door).await.unwrap().is_none(), "bộ phận khác không xem được chi tiết");
    assert!(err(repo::supplement(p, &w.bar, &door, &input(w.cat_building, None, "Cửa", "x", "URGENT")).await).contains("Không tìm thấy"));
    assert!(repo::photo_get(p, &w.bar, &Uuid::max().to_string()).await.unwrap().is_none());
    // Tìm kiếm và lọc hạng mục
    // Trang vượt trang cuối (L043: đọc trang cùng lúc với đếm) thì lùi về trang cuối, vẫn đủ phiếu
    let first = repo::list(p, &w.tech_a, &tab_filter("OPEN")).await.unwrap();
    let far = repo::list(p, &w.tech_a, &RepairFilter { page: 99, ..tab_filter("OPEN") }).await.unwrap();
    assert!(!first.items.is_empty());
    assert_eq!((far.page, far.total, far.items.len()), (1, first.total, first.items.len()));
    let s = repo::list(p, &w.tech_a, &RepairFilter { search: "kho lạnh".into(), ..tab_filter("OPEN") }).await.unwrap();
    assert_eq!(s.total, 1);
    let c = repo::list(p, &w.tech_a, &RepairFilter { category_id: w.cat_building.to_string(), ..tab_filter("OPEN") }).await.unwrap();
    assert_eq!(c.total, 1);
    let h = repo::list(p, &w.tech_a, &RepairFilter { equipment_id: w.tu_dong.to_string(), ..tab_filter("ALL") }).await.unwrap();
    assert_eq!(h.total, 1, "lịch sử sửa chữa của một thiết bị");
    // Ký tự đặc biệt trong tìm kiếm không phải ký tự đại diện
    assert_eq!(repo::list(p, &w.tech_a, &RepairFilter { search: "1%0".into(), ..tab_filter("OPEN") }).await.unwrap().total, 0);

    // Tìm thiết bị khi báo (có % và _ trong tên); kèm yêu cầu đang xử lý
    let hits = repo::search_devices(p, &w.tech_a, "td-0").await.unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].active_code.is_some());
    assert_eq!(repo::search_devices(p, &w.tech_a, "100%").await.unwrap().len(), 1);
    assert_eq!(repo::search_devices(p, &w.tech_a, "x").await.unwrap().len(), 0, "dưới 2 ký tự không tìm");
    let _ = bar_req;

    // Kỳ lọc Tháng/Quý + Năm chỉ áp cho tab Đã đóng (người dùng chốt 22/12/2026): phiếu còn mở luôn hiện, dù báo từ năm trước
    let door_id = Uuid::parse_str(&door).unwrap();
    sqlx::query("UPDATE facility_repairs SET reported_at = TIMESTAMPTZ '2025-02-10 23:30:00+07' WHERE id = $1").bind(door_id).execute(p).await.unwrap();
    let feb = |tab: &str, ky: &str| RepairFilter { ky: Some(ky.into()), nam: Some(2025), ..tab_filter(tab) };
    for f in [tab_filter("OPEN"), feb("OPEN", "t2"), feb("OPEN", "t3")] {
        let l = repo::list(p, &w.tech_a, &f).await.unwrap();
        assert_eq!((l.total, l.counts.open), (3, 3), "tab đang mở không lọc theo kỳ");
    }
    sqlx::query("UPDATE facility_repairs SET status = 'DONE', done_by = $2, done_at = now() WHERE id = $1").bind(door_id).bind(w.tech_a.id).execute(p).await.unwrap();
    let closed = |l: RepairRows| (l.total, l.counts.closed, l.counts.open);
    assert_eq!(closed(repo::list(p, &w.tech_a, &tab_filter("CLOSED")).await.unwrap()), (0, 0, 2), "báo tháng 2/2025, không thuộc tháng này");
    assert_eq!(closed(repo::list(p, &w.tech_a, &feb("CLOSED", "t2")).await.unwrap()), (1, 1, 2));
    assert_eq!(repo::list(p, &w.tech_a, &feb("CLOSED", "q1")).await.unwrap().total, 1, "quý 1");
    assert_eq!(repo::list(p, &w.tech_a, &feb("CLOSED", "t3")).await.unwrap().total, 0, "23:30 ngày 10/02 giờ VN vẫn là tháng 2");
    let hist = repo::list(p, &w.tech_a, &RepairFilter { equipment_id: w.tu_dong.to_string(), ky: Some("t2".into()), nam: Some(2025), ..tab_filter("ALL") }).await.unwrap();
    assert_eq!(hist.total, 1, "lịch sử một thiết bị không lọc theo kỳ");
}

#[tokio::test]
async fn workflow_claim_result_scrap() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();

    // Người xem thường không nhận/ghi kết quả
    assert!(err(repo::claim(p, &w.bep, &id).await).contains("không có quyền"));

    // Nhận sửa: chỉ một người, kể cả bấm cùng lúc
    let (r1, r2) = tokio::join!(repo::claim(p, &w.tech_a, &id), repo::claim(p, &w.tech_b, &id));
    assert_eq!(r1.is_ok() as u8 + r2.is_ok() as u8, 1, "đúng một người nhận được");
    let (winner, loser) = if r1.is_ok() { (&w.tech_a, &w.tech_b) } else { (&w.tech_b, &w.tech_a) };
    assert!(err(if r1.is_ok() { r2 } else { r1 }).contains("trước bạn"));
    assert_eq!(status_of(p, &id).await, "IN_PROGRESS");
    let d = repo::detail(p, &w.tech_a, &id).await.unwrap().unwrap();
    assert_eq!(d.item.confirm_status, None, "đã bỏ bước Xác nhận thông tin");
    assert!(d.item.claimer.is_some() && d.item.claimed_at.is_some());

    // Người không nhận không ghi kết quả/trả lại; Admin được
    assert!(err(repo::record_result(p, loser, &id, &result("DONE", "Đã sửa")).await).contains("hoặc Admin"));
    assert!(err(repo::release(p, loser, &id, "").await).contains("hoặc Admin"));

    // Thiếu vật tư: bắt buộc danh sách vật tư
    assert!(err(repo::record_result(p, winner, &id, &result("WAITING_PARTS", "")).await).contains("vật tư"));
    let parts = ResultInput {
        outcome: "WAITING_PARTS".into(),
        reason: "Đã báo mua".into(),
        parts: vec![PartInput { kind: "VAT_TU".into(), name: "Block máy nén".into(), quantity: 1, have: false }, PartInput { kind: "THIET_BI".into(), name: "  ".into(), quantity: 5, have: false }],
        eta: "2026-12-20".into(),
        follow_until: String::new(),
    };
    repo::record_result(p, winner, &id, &parts).await.unwrap();
    let d = repo::detail(p, &w.tech_a, &id).await.unwrap().unwrap();
    assert_eq!(d.item.status, "WAITING_PARTS");
    assert_eq!(d.parts.len(), 1, "dòng trống bị bỏ");
    assert_eq!(d.parts_eta.as_deref(), Some("20/12/2026"));
    assert_eq!(repo::list(p, &w.tech_a, &tab_filter("WAITING")).await.unwrap().total, 1);
    assert!(err(repo::record_result(p, winner, &id, &ResultInput { eta: "20/12".into(), ..parts.clone() }).await).contains("Ngày"));
    // Đã bỏ "Tiếp tục sửa" (F9)
    assert!(err(repo::record_result(p, winner, &id, &result("IN_PROGRESS", "")).await).contains("Chọn kết quả"));
    repo::record_result(p, winner, &id, &result("WAITING_VENDOR", "Nhà thầu lạnh Bình An hẹn thứ 6")).await.unwrap();
    assert_eq!(status_of(p, &id).await, "WAITING_VENDOR");

    // Không nhận phiếu này / đề xuất hủy bắt buộc lý do
    assert!(err(repo::record_result(p, winner, &id, &result("NOT_DONE", "")).await).contains("lý do"));
    assert!(err(repo::record_result(p, winner, &id, &result("PROPOSE_SCRAP", " ")).await).contains("lý do"));
    assert!(err(repo::record_result(p, winner, &id, &result("LUNG_TUNG", "x")).await).contains("Chọn kết quả"));
    repo::record_result(p, winner, &id, &result("PROPOSE_SCRAP", "Máy nén cháy, chi phí sửa hơn giá mới")).await.unwrap();
    assert_eq!(status_of(p, &id).await, "PROPOSE_SCRAP");
    // Đang chờ duyệt: người nhận không ghi kết quả khác; Editor không duyệt; thiết bị chưa bị ngưng
    assert!(err(repo::record_result(p, winner, &id, &result("DONE", "Đã sửa")).await).contains("đang sửa hoặc đang chờ"));
    assert!(err(repo::decide_scrap(p, winner, &id, true, "").await).contains("Admin"));
    let off: bool = sqlx::query_scalar("SELECT out_of_service_at IS NOT NULL FROM equipment WHERE id = $1").bind(w.tu_dong).fetch_one(p).await.unwrap();
    assert!(!off);
    // Admin từ chối: cần lý do, quay lại đang sửa
    assert!(err(repo::decide_scrap(p, &w.boss, &id, false, "").await).contains("Nhập"));
    repo::decide_scrap(p, &w.boss, &id, false, "Thử sửa thêm bằng block thay thế").await.unwrap();
    assert_eq!(status_of(p, &id).await, "IN_PROGRESS");
    repo::record_result(p, winner, &id, &result("PROPOSE_SCRAP", "Không có block thay thế")).await.unwrap();
    // Admin duyệt: thiết bị chuyển Ngưng sử dụng (không xóa)
    repo::decide_scrap(p, &w.boss, &id, true, "").await.unwrap();
    assert_eq!(status_of(p, &id).await, "SCRAPPED");
    let (off, reason): (bool, Option<String>) = sqlx::query_as("SELECT out_of_service_at IS NOT NULL, out_of_service_reason FROM equipment WHERE id = $1 AND deleted_at IS NULL").bind(w.tu_dong).fetch_one(p).await.unwrap();
    assert!(off && reason.unwrap().contains("block"));
    let badges = repo::badges(p, &w.tech_a, &[w.tu_dong.to_string()]).await.unwrap();
    assert!(badges.iter().any(|b| b.out_of_service && b.label == "Ngưng sử dụng"));
    assert!(err(repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await).contains("ngưng sử dụng"));
    assert!(repo::search_devices(p, &w.tech_a, "TD-014").await.unwrap()[0].out_of_service);
    let closed = repo::list(p, &w.tech_a, &tab_filter("CLOSED")).await.unwrap();
    assert_eq!(closed.total, 1);
    assert!(closed.items[0].closed_at.is_some());
    // Đã đóng: không nhận / ghi kết quả thêm
    assert!(err(repo::record_result(p, &w.boss, &id, &result("DONE", "x")).await).contains("đang sửa hoặc đang chờ"));
    assert!(err(repo::claim(p, &w.tech_a, &id).await).contains("đã đóng"));

    // Hoạt động bình thường + trả lại hàng đợi + từ chối
    let (_, id2) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.may_xay), "", "", "WEEKLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id2).await.unwrap();
    repo::release(p, &w.boss, &id2, "Chuyển ca").await.unwrap();
    assert_eq!(status_of(p, &id2).await, "OPEN");
    repo::claim(p, &w.tech_b, &id2).await.unwrap();
    repo::record_result(p, &w.tech_b, &id2, &result("DONE", "Thay dao xay")).await.unwrap();
    let d = repo::detail(p, &w.bep, &id2).await.unwrap().unwrap();
    assert_eq!(d.item.status, "DONE");
    assert_eq!(d.reason.as_deref(), Some("Thay dao xay"));
    // Cần bổ sung thông tin (thay bước Xác nhận thông tin): phiếu về Chờ xử lý, chưa nhận được; chỉ người báo bổ sung
    let (_, id3) = repo::report(p, &w.bar, &input(w.cat_building, None, "Bàn", "bàn số 3", "MONTHLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id3).await.unwrap();
    assert!(err(repo::record_result(p, &w.tech_a, &id3, &result("NEED_INFO", " ")).await).contains("cần bổ sung"));
    repo::record_result(p, &w.tech_a, &id3, &result("NEED_INFO", "Bàn ở sảnh nào?")).await.unwrap();
    let d = repo::detail(p, &w.bar, &id3).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.confirm_status.as_deref(), d.confirm_note.as_deref()), ("OPEN", Some("NEED_INFO"), Some("Bàn ở sảnh nào?")));
    assert!(d.item.claimer.is_none() && d.allowed.supplement && !d.allowed.claim);
    assert_eq!(crate::sua_chua::logic::status_label(&d.item.status, d.item.confirm_status.as_deref()), "Cần bổ sung");
    let rows = repo::list(p, &w.bar, &tab_filter("OPEN")).await.unwrap();
    assert_eq!(rows.total, 1, "nằm ở tab Chờ xử lý");
    assert!(rows.items[0].allowed.supplement && !rows.items[0].allowed.claim, "thẻ phiếu: người báo thấy nút Bổ sung thông tin");
    assert!(!repo::list(p, &w.tech_b, &tab_filter("OPEN")).await.unwrap().items.iter().any(|i| i.id == id3 && (i.allowed.claim || i.allowed.supplement)));
    assert!(err(repo::claim(p, &w.tech_b, &id3).await).contains("bổ sung"));
    assert!(err(repo::supplement(p, &w.tech_a, &id3, &input(w.cat_building, None, "Bàn", "x", "MONTHLY")).await).contains("người báo"));
    assert!(err(repo::supplement(p, &w.bar, &id3, &input(w.cat_building, None, "Bàn", " ", "MONTHLY")).await).contains("vị trí"));
    repo::supplement(p, &w.bar, &id3, &ReportInput { description: "Bàn số 3 sảnh Ruby, gãy chân".into(), ..input(w.cat_building, None, "Bàn", "sảnh Ruby", "URGENT") }).await.unwrap();
    let d = repo::detail(p, &w.tech_b, &id3).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.confirm_status.as_deref(), d.item.priority.as_str()), ("OPEN", None, "URGENT"));
    assert_eq!((d.item.description.as_str(), d.location_detail.as_str()), ("Bàn số 3 sảnh Ruby, gãy chân", "sảnh Ruby"));
    assert!(d.events.iter().any(|e| e.kind == "NEED_INFO") && d.events.iter().any(|e| e.kind == "SUPPLEMENT"));
    assert!(err(repo::supplement(p, &w.bar, &id3, &input(w.cat_building, None, "Bàn", "x", "MONTHLY")).await).contains("không còn chờ"));
    repo::claim(p, &w.tech_b, &id3).await.unwrap();
    // Hoạt động bình thường: cách xử lý bắt buộc, ảnh không bắt buộc (S7), với yêu cầu không gắn thiết bị
    let (_, id4) = repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa", "cửa chính", "URGENT")).await.unwrap();
    repo::claim(p, &w.tech_a, &id4).await.unwrap();
    assert!(err(repo::record_result(p, &w.tech_a, &id4, &result("DONE", " ")).await).contains("cách xử lý"));
    repo::record_result(p, &w.tech_a, &id4, &result("DONE", "Siết lại bản lề")).await.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(status_of(p, &id4).await, "DONE");
    // Không nhận phiếu này: phiếu về Chờ xử lý (không đóng), bỏ người nhận, lý do vào dòng thời gian; người khác nhận được
    let (_, id5) = repo::report(p, &w.bar, &input(w.cat_building, None, "Đèn", "hành lang", "WEEKLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id5).await.unwrap();
    let m = repo::record_result(p, &w.tech_a, &id5, &result("NOT_DONE", "Ngoài chuyên môn của tôi")).await.unwrap().0;
    // L038: form đóng ngay, ảnh gửi sau khi phiếu đã rời tay: người vừa ghi vẫn gửi được, người khác và quá 30 phút thì không
    repo::photo_target(p, &w.tech_a, &id5, "RESULT").await.unwrap();
    assert!(err(repo::photo_target(p, &w.tech_b, &id5, "RESULT").await).contains("không thêm được"));
    let id5u = Uuid::parse_str(&id5).unwrap();
    sqlx::query("UPDATE facility_repair_events SET created_at = created_at - interval '1 hour' WHERE repair_id = $1").bind(id5u).execute(p).await.unwrap();
    assert!(err(repo::photo_target(p, &w.tech_a, &id5, "RESULT").await).contains("không thêm được"));
    sqlx::query("UPDATE facility_repair_events SET created_at = created_at + interval '1 hour' WHERE repair_id = $1").bind(id5u).execute(p).await.unwrap();
    assert!(m.contains("Chờ xử lý"), "{m}");
    let d = repo::detail(p, &w.tech_b, &id5).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.claimer.is_none(), d.item.closed_at.is_none()), ("OPEN", true, true));
    assert!(d.events.iter().any(|e| e.kind == "NOT_DONE" && e.note.as_deref() == Some("Ngoài chuyên môn của tôi")));
    assert_eq!(event_label("NOT_DONE"), "Không nhận phiếu này");
    repo::claim(p, &w.tech_b, &id5).await.unwrap();
    // Đang theo dõi: bắt buộc thời hạn (không trước hôm nay); chỉ kỹ thuật thấy; vẫn là phiếu đang xử lý của thiết bị;
    // qua hết ngày hạn thì tự chuyển Hoàn thành (người hoàn thành = người theo dõi), không báo lại
    let (_, id6) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.may_xay), "", "", "WEEKLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id6).await.unwrap();
    let today = crate::server::auto_plan::today_vn();
    let mon = |d: chrono::NaiveDate| ResultInput { outcome: "MONITORING".into(), reason: "Đã vệ sinh, theo dõi tiếng kêu".into(), follow_until: d.format("%Y-%m-%d").to_string(), ..Default::default() };
    assert!(err(repo::record_result(p, &w.tech_a, &id6, &result("MONITORING", "")).await).contains("thời hạn theo dõi"));
    assert!(err(repo::record_result(p, &w.tech_a, &id6, &mon(today - chrono::Days::new(1))).await).contains("trước hôm nay"));
    let m = repo::record_result(p, &w.tech_a, &id6, &mon(today + chrono::Days::new(7))).await.unwrap().0;
    assert!(m.contains("đang theo dõi đến"), "{m}");
    let d = repo::detail(p, &w.tech_a, &id6).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.follow_until.clone()), ("MONITORING", Some((today + chrono::Days::new(7)).format("%d/%m/%Y").to_string())));
    assert!(d.allowed.result && !d.allowed.release && !d.allowed.claim);
    let card = repo::list(p, &w.tech_a, &RepairFilter { search: d.item.code.clone(), ..tab_filter("WAITING") }).await.unwrap().items.remove(0);
    assert_eq!(card.allowed, d.allowed, "thẻ phiếu và Chi tiết cùng quyền");
    // Người báo (ngoài kỹ thuật) thấy phiếu là "Đang sửa", không thấy thời hạn và ghi chú theo dõi; bộ phận khác không thấy phiếu
    let o = repo::detail(p, &w.bep, &id6).await.unwrap().unwrap();
    assert_eq!((o.item.status.as_str(), &o.follow_until, &o.reason, o.item.reply.is_none()), ("IN_PROGRESS", &None, &None, true));
    let text = serde_json::to_string(&o).unwrap();
    assert!(!text.contains("MONITOR") && !text.contains("heo dõi"), "{text}");
    assert!(repo::detail(p, &w.bar, &id6).await.unwrap().is_none());
    for (tab, n) in [("OPEN", 0), ("IN_PROGRESS", 1), ("WAITING", 0), ("CLOSED", 0)] {
        let r = repo::list(p, &w.bep, &RepairFilter { search: d.item.code.clone(), ..tab_filter(tab) }).await.unwrap();
        assert_eq!((r.total, r.items.len()), (n, n as usize), "{tab}");
        assert!(r.items.iter().all(|i| i.status == "IN_PROGRESS"));
        assert_eq!(repo::list(p, &w.bar, &RepairFilter { search: d.item.code.clone(), ..tab_filter(tab) }).await.unwrap().total, 0, "bộ phận khác: {tab}");
    }
    let (all, sum) = (repo::list(p, &w.bep, &tab_filter("IN_PROGRESS")).await.unwrap(), repo::summary(p, &w.bep).await.unwrap());
    assert_eq!((all.counts.in_progress, sum.in_progress), (all.total, all.total), "số trên tab, trang chủ khớp danh sách");
    assert_eq!(repo::list(p, &w.tech_b, &RepairFilter { search: d.item.code.clone(), ..tab_filter("WAITING") }).await.unwrap().total, 1, "tab Đang chờ");
    assert_eq!(repo::expire_monitoring(p).await.unwrap(), 0, "chưa tới hạn");
    sqlx::query("UPDATE facility_repairs SET follow_until = $2 WHERE id = $1::uuid").bind(&id6).bind(today - chrono::Days::new(1)).execute(p).await.unwrap();
    assert_eq!(repo::expire_monitoring(p).await.unwrap(), 1);
    let d = repo::detail(p, &w.bep, &id6).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.reason.as_deref(), d.follow_until.as_deref()), ("DONE", Some("Đã vệ sinh, theo dõi tiếng kêu"), None));
    let done_by: Option<Uuid> = sqlx::query_scalar("SELECT done_by FROM facility_repairs WHERE id = $1::uuid").bind(&id6).fetch_one(p).await.unwrap();
    assert_eq!(done_by, Some(w.tech_a.id));
    assert!(d.events.iter().any(|e| e.kind == "FINISHED" && e.user == "Hệ thống" && e.note.is_none()));
    let d = repo::detail(p, &w.tech_b, &id6).await.unwrap().unwrap();
    assert!(d.events.iter().any(|e| e.kind == "AUTO_DONE") && d.events.iter().any(|e| e.kind == "MONITOR"));
    assert_eq!(repo::expire_monitoring(p).await.unwrap(), 0);
    // Nhật ký thay đổi đầy đủ
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'facility_repair'").fetch_one(p).await.unwrap();
    assert!(n >= 15, "{n}");
}

#[tokio::test]
async fn photos_rules() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    // Người báo thêm ảnh lúc báo, tối đa 4; không thêm ảnh kết quả; bộ phận khác không thêm được
    for _ in 0..4 {
        let t = repo::photo_target(p, &w.bep, &id, "REQUEST").await.unwrap();
        repo::photo_insert(p, &w.bep, &t, "REQUEST", "a.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 1]).await.unwrap();
    }
    assert!(err(repo::photo_target(p, &w.bep, &id, "REQUEST").await).contains("tối đa 4"));
    assert!(err(repo::photo_target(p, &w.bep, &id, "RESULT").await).contains("không thêm được"));
    assert!(err(repo::photo_target(p, &w.bar, &id, "REQUEST").await).contains("Không tìm thấy"));
    assert!(err(repo::photo_target(p, &w.tech_a, &id, "RESULT").await).contains("không thêm được"), "chưa nhận thì chưa có ảnh kết quả");
    repo::claim(p, &w.tech_a, &id).await.unwrap();
    let t = repo::photo_target(p, &w.tech_a, &id, "RESULT").await.unwrap();
    assert!(t.event_id.is_none());
    repo::photo_insert(p, &w.tech_a, &t, "RESULT", "b.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 2]).await.unwrap();
    assert!(err(repo::photo_target(p, &w.tech_b, &id, "RESULT").await).contains("không thêm được"));
    let d = repo::detail(p, &w.bep, &id).await.unwrap().unwrap();
    assert_eq!(d.photos.len(), 5);
    assert!(d.photos.iter().all(|x| x.pending));
    // Xem ảnh: người cùng bộ phận được, bộ phận khác không
    let pid = &d.photos[0].id;
    assert!(repo::photo_get(p, &w.bep, pid).await.unwrap().unwrap().data.is_some());
    assert!(repo::photo_get(p, &w.bar, pid).await.unwrap().is_none());
}

fn hang_muc(id: &str, name: &str, requires_location: bool, is_active: bool) -> Category {
    Category { id: id.into(), name: name.into(), requires_location, is_active, source: String::new(), exact_name: false }
}

/// Việc 9 (D5): hạng mục có Nguồn dữ liệu + Đúng tên; tên gõ tự do vào `target`; máy chủ chặn hạng mục Đúng tên khi không chọn thiết bị.
#[tokio::test]
async fn hang_muc_nguon_va_dung_ten() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let find = |v: Vec<Category>, n: &str| v.into_iter().find(|c| c.name == n).unwrap();
    let old = find(repo::categories(p, true).await.unwrap(), "Thiết bị điện");
    assert_eq!((old.source.as_str(), old.exact_name), (SOURCE_EQUIPMENT, false), "hạng mục cũ giữ gợi ý thiết bị");
    // Không có nguồn thì không đặt Đúng tên được; nguồn lạ bị chặn
    repo::save_category(p, &w.boss, &Category { exact_name: true, ..hang_muc("", "Âm thanh", false, true) }).await.unwrap();
    let am = find(repo::categories(p, false).await.unwrap(), "Âm thanh");
    assert!(am.source.is_empty() && !am.exact_name);
    assert!(err(repo::save_category(p, &w.boss, &Category { source: "KHAC".into(), ..am.clone() }).await).contains("Nguồn dữ liệu"));
    // Gõ tự do: tên lưu vào đối tượng của phiếu
    let am_id = Uuid::parse_str(&am.id).unwrap();
    let (_, id) = repo::report(p, &w.bep, &input(am_id, None, " Loa kéo ", "Sảnh A", "WEEKLY")).await.unwrap();
    let d = repo::detail(p, &w.bep, &id).await.unwrap().unwrap();
    assert!(d.item.target == "Loa kéo" && d.device.is_none());
    // Đúng tên: bắt buộc chọn thiết bị, cả lúc báo lẫn lúc bổ sung thông tin
    repo::save_category(p, &w.boss, &Category { source: SOURCE_EQUIPMENT.into(), exact_name: true, name: "Âm thanh (tên mới)".into(), ..am }).await.unwrap();
    assert!(err(repo::report(p, &w.bep, &input(am_id, None, "Tủ đông 2 cánh", "Bếp", "WEEKLY")).await).contains("đúng tên"));
    repo::claim(p, &w.tech_a, &id).await.unwrap();
    repo::record_result(p, &w.tech_a, &id, &result("NEED_INFO", "Loa nào?")).await.unwrap();
    assert!(err(repo::supplement(p, &w.bep, &id, &input(am_id, None, "Loa kéo", "Sảnh A", "WEEKLY")).await).contains("đúng tên"));
    repo::supplement(p, &w.bep, &id, &input(am_id, Some(w.tu_dong), "", "", "WEEKLY")).await.unwrap();
    let d = repo::detail(p, &w.bep, &id).await.unwrap().unwrap();
    assert_eq!((d.item.target.as_str(), d.item.equipment_code.as_deref()), ("Tủ đông 2 cánh", Some("TD-014")));
}

/// Quyền đọc từ database như app (`load_actor`), có thể đặt trưởng bộ phận.
async fn mk_real(pool: &PgPool, name: &str, role: &str, dept: Uuid, head: bool) -> Actor {
    let u = mk_user(pool, name, role, Some(dept)).await;
    sqlx::query("UPDATE users SET is_department_head = $2 WHERE id = $1").bind(u.id).bind(head).execute(pool).await.unwrap();
    reload(pool, &u, role).await
}

async fn reload(pool: &PgPool, u: &Actor, role: &str) -> Actor {
    repo::load_actor(pool, u.id, &u.full_name, u.department_id, role == "ADMIN", role != "VIEWER").await.unwrap()
}

async fn tech_dept(w: &World) -> Uuid {
    let id: Uuid = sqlx::query_scalar("INSERT INTO departments (name, code) VALUES ('Kỹ thuật', 'KT') RETURNING id").fetch_one(&w.pool).await.unwrap();
    repo::save_tech_department(&w.pool, &w.boss, &id.to_string()).await.unwrap();
    id
}

const JPG: [u8; 4] = [0xFF, 0xD8, 0xFF, 1];

/// Việc 2, 3, 4: Thiếu vật tư / Chờ nhà thầu. Bộ phận khác không đọc được gì; người cùng bộ phận chỉ xem; người tạo,
/// trưởng bộ phận, người nhận sửa, Admin cập nhật được.
#[tokio::test]
async fn vat_tu_nha_thau_dung_nguoi() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let kt = tech_dept(&w).await;
    let bar_dept = w.bar.department_id.unwrap();
    let tech = mk_real(p, "kt_editor", "EDITOR", kt, false).await;
    let tech2 = mk_real(p, "kt_editor2", "EDITOR", kt, false).await;
    let head = mk_real(p, "truong_bep", "EDITOR", w.dept_bep, true).await;
    let mate = mk_real(p, "bep_khac", "VIEWER", w.dept_bep, false).await;
    let bep_editor = mk_real(p, "bep_editor", "EDITOR", w.dept_bep, false).await;
    let bar_head = mk_real(p, "truong_bar", "EDITOR", bar_dept, true).await;
    let bep = reload(p, &w.bep, "VIEWER").await;

    let (_, id) = repo::report(p, &bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    let t = repo::photo_target(p, &bep, &id, "REQUEST").await.unwrap();
    let photo = repo::photo_insert(p, &bep, &t, "REQUEST", "a.jpg", "image/jpeg", &JPG).await.unwrap().to_string();
    repo::claim(p, &tech, &id).await.unwrap();
    let part = |n: &str, q, have| PartInput { kind: "VAT_TU".into(), name: n.into(), quantity: q, have };
    let missing = ResultInput { outcome: "WAITING_PARTS".into(), reason: "Cháy dây".into(), parts: vec![part("Dây điện", 2, false)], eta: "2026-12-30".into(), ..Default::default() };
    repo::record_result(p, &tech, &id, &missing).await.unwrap();

    // Bộ phận khác, kể cả Người quản trị/trưởng bộ phận khác: không danh sách, chi tiết, ảnh, mã phiếu, cập nhật
    for other in [&w.bar, &bar_head] {
        for tab in ["OPEN", "IN_PROGRESS", "WAITING", "CLOSED", "ALL"] {
            let l = repo::list(p, other, &tab_filter(tab)).await.unwrap();
            assert_eq!((l.total, l.counts.waiting), (0, 0), "{tab}");
        }
        assert!(repo::detail(p, other, &id).await.unwrap().is_none());
        assert!(repo::photo_get(p, other, &photo).await.unwrap().is_none());
        assert!(err(repo::photo_target(p, other, &id, "UPDATE").await).contains("Không tìm thấy"));
        assert!(err(repo::parts_ready(p, other, &id, &PartsInput::default()).await).contains("Không tìm thấy"));
        let hit = repo::search_devices(p, other, "TD-014").await.unwrap().remove(0);
        assert!(hit.active_code.is_none() && hit.blocked.as_deref() == Some("Đang có yêu cầu đang xử lý"), "không lộ mã phiếu");
        assert_eq!(repo::badges(p, other, &[w.tu_dong.to_string()]).await.unwrap()[0].repair_id, "");
    }
    // Cùng bộ phận, kỹ thuật khác: xem được, không cập nhật được
    for viewer in [&mate, &bep_editor, &tech2] {
        let d = repo::detail(p, viewer, &id).await.unwrap().unwrap();
        assert!(!d.allowed.parts && !d.allowed.result && !d.allowed.claim);
        assert!(repo::photo_get(p, viewer, &photo).await.unwrap().is_some());
        assert!(err(repo::parts_ready(p, viewer, &id, &PartsInput::default()).await).contains("trưởng bộ phận"));
        assert!(err(repo::photo_target(p, viewer, &id, "UPDATE").await).contains("không thêm được"));
    }
    for ok in [&bep, &head, &tech, &w.boss] {
        assert!(repo::detail(p, ok, &id).await.unwrap().unwrap().allowed.parts, "{}", ok.full_name);
    }
    let card = repo::list(p, &bep, &tab_filter("WAITING")).await.unwrap().items.remove(0);
    let reply = card.reply.unwrap();
    assert!(reply.head.starts_with("Kỹ thuật · Tên kt_editor · "), "{}", reply.head);
    assert!(reply.text.contains("đề nghị bổ sung vật tư") && reply.text.contains("Cần: Dây điện × 2 · Dự kiến có: 30/12/2026") && reply.text.contains("Cháy dây"), "{}", reply.text);

    // Trưởng bộ phận cập nhật; không cần tick hết "Đã có"; ảnh nằm trong dòng thời gian; phiếu về Đang sửa, giữ người nhận
    let ready = PartsInput { parts: vec![part("Dây điện", 2, true), part(" ", 1, false), part("Cầu dao", 1, false)], eta: "2027-01-05".into(), note: "Mua ở kho tổng".into() };
    assert!(err(repo::parts_ready(p, &head, &id, &PartsInput { eta: "mai".into(), ..ready.clone() }).await).contains("Ngày dự kiến"));
    repo::parts_ready(p, &head, &id, &ready).await.unwrap();
    let d = repo::detail(p, &head, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.claimer.as_deref()), ("IN_PROGRESS", Some("Tên kt_editor")));
    assert_eq!(d.parts.iter().map(|x| (x.name.as_str(), x.have)).collect::<Vec<_>>(), [("Dây điện", true), ("Cầu dao", false)]);
    for _ in 0..4 {
        let t = repo::photo_target(p, &head, &id, "UPDATE").await.unwrap();
        repo::photo_insert(p, &head, &t, "UPDATE", "u.jpg", "image/jpeg", &JPG).await.unwrap();
    }
    assert!(err(repo::photo_target(p, &head, &id, "UPDATE").await).contains("tối đa 4"));
    let d = repo::detail(p, &mate, &id).await.unwrap().unwrap();
    let e = d.events.iter().find(|e| e.kind == "PARTS_OK").unwrap();
    assert_eq!((e.photos.len(), d.photos.len()), (4, 1), "ảnh cập nhật nằm ở dòng thời gian, không lẫn ảnh lúc báo");
    assert!(repo::photo_get(p, &w.bar, &e.photos[0].id).await.unwrap().is_none());
    assert!(err(repo::parts_ready(p, &head, &id, &ready).await).contains("không còn thiếu"));

    // Chờ nhà thầu: người tạo cập nhật, phản hồi bắt buộc, ngày hẹn không bắt buộc
    repo::record_result(p, &tech, &id, &result("WAITING_VENDOR", "Hỏi hãng")).await.unwrap();
    assert!(err(repo::vendor_ready(p, &mate, &id, "x", "").await).contains("trưởng bộ phận"));
    assert!(err(repo::vendor_ready(p, &bep, &id, "  ", "").await).contains("phản hồi"));
    repo::vendor_ready(p, &bep, &id, "Thợ đến kiểm tra", "2026-12-28").await.unwrap();
    let d = repo::detail(p, &bep, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.vendor_reply.as_deref(), d.vendor_date.as_deref()), ("IN_PROGRESS", Some("Thợ đến kiểm tra"), Some("28/12/2026")));
}

/// Việc 5: chưa chọn bộ phận kỹ thuật thì giữ cách cũ; đã chọn thì chỉ người của bộ phận đó (và Admin) thấy mọi phiếu, nhận sửa.
#[tokio::test]
async fn chon_bo_phan_ky_thuat() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let editor = mk_real(p, "bar_editor", "EDITOR", w.bar.department_id.unwrap(), false).await;
    assert!(editor.is_tech && editor.can_handle && editor.can_report, "chưa chọn: Người quản trị là kỹ thuật như cũ");
    assert!(repo::tech_department_view(p).await.unwrap().id.is_empty());
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_building, None, "Cửa", "kho", "URGENT")).await.unwrap();
    assert!(repo::detail(p, &editor, &id).await.unwrap().is_some());
    assert!(err(repo::save_tech_department(p, &editor, "").await).contains("Chỉ Admin"));

    let kt = tech_dept(&w).await;
    assert_eq!(repo::tech_department_view(p).await.unwrap().id, kt.to_string());
    let editor = reload(p, &editor, "EDITOR").await;
    assert!(!editor.is_tech && !editor.can_handle, "Người quản trị bộ phận khác không còn là kỹ thuật");
    assert!(repo::detail(p, &editor, &id).await.unwrap().is_none());
    assert!(repo::claim(p, &editor, &id).await.is_err());
    let viewer = mk_real(p, "kt_viewer", "VIEWER", kt, false).await;
    assert!(viewer.is_tech && !viewer.can_handle);
    assert!(repo::detail(p, &viewer, &id).await.unwrap().is_some(), "người theo dõi của kỹ thuật xem mọi phiếu");
    assert!(repo::options(p, &viewer).await.unwrap().no_report);
    assert!(err(repo::report(p, &viewer, &input(w.cat_building, None, "Cửa", "x", "URGENT")).await).contains("không tạo yêu cầu"));
    let boss = reload(p, &w.boss, "ADMIN").await;
    assert!(boss.is_tech && boss.can_handle && boss.can_report);
    // Người hỗ trợ (form Bảo trì thiết bị): mặc định người của bộ phận kỹ thuật; chọn bộ phận khác thì theo bộ phận đó
    let ho_tro = || async { crate::sua_chua::server::store::support_people(p).await.unwrap().unwrap_or_default() };
    let ten_kt: Vec<String> = sqlx::query_scalar("SELECT full_name FROM users WHERE department_id = $1 AND is_active AND deleted_at IS NULL ORDER BY full_name").bind(kt).fetch_all(p).await.unwrap();
    assert!(!ten_kt.is_empty());
    assert_eq!(ho_tro().await, ten_kt);
    assert!(err(repo::save_support_department(p, &editor, "").await).contains("Chỉ Admin"));
    let bar = w.bar.department_id.unwrap();
    repo::save_support_department(p, &boss, &bar.to_string()).await.unwrap();
    assert_eq!(repo::support_department_view(p).await.unwrap().id, bar.to_string());
    assert!(ho_tro().await.contains(&editor.full_name) && ho_tro().await != ten_kt);
    repo::save_support_department(p, &boss, "").await.unwrap();
    assert_eq!(ho_tro().await, ten_kt);
    // Bỏ chọn: về cách cũ
    repo::save_tech_department(p, &boss, "").await.unwrap();
    assert!(reload(p, &editor, "EDITOR").await.can_handle);
}

/// Việc 8: giao cho người theo dõi, kết quả chờ duyệt, trả lại, duyệt.
#[tokio::test]
async fn giao_phieu_va_duyet_ket_qua() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    assert!(!repo::assignees(p, &w.tech_a).await.unwrap().configured, "chưa chọn bộ phận kỹ thuật");
    let kt = tech_dept(&w).await;
    let tech = mk_real(p, "kt_editor", "EDITOR", kt, false).await;
    let worker = mk_real(p, "kt_viewer", "VIEWER", kt, false).await;
    let worker2 = mk_real(p, "kt_viewer2", "VIEWER", kt, false).await;
    let bep = reload(p, &w.bep, "VIEWER").await;
    let a = repo::assignees(p, &tech).await.unwrap();
    assert_eq!(a.people.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["Tên kt_viewer", "Tên kt_viewer2"]);
    assert!(repo::assignees(p, &bep).await.is_err());

    let (_, id) = repo::report(p, &bep, &input(w.cat_equipment, Some(w.may_xay), "", "", "URGENT")).await.unwrap();
    assert!(repo::claim(p, &worker, &id).await.is_err(), "người theo dõi không tự nhận");
    assert!(err(repo::assign(p, &tech, &id, &w.bep.id.to_string()).await).contains("bộ phận kỹ thuật"), "không giao cho người ngoài kỹ thuật");
    assert!(repo::assign(p, &worker, &id, &worker2.id.to_string()).await.is_err());
    repo::assign(p, &tech, &id, &worker.id.to_string()).await.unwrap();
    let d = repo::detail(p, &worker, &id).await.unwrap().unwrap();
    assert_eq!((d.item.claimer.as_deref(), d.item.assigner.as_deref()), (Some("Tên kt_viewer"), Some("Tên kt_editor")));
    assert!(d.allowed.result);
    assert!(repo::record_result(p, &worker2, &id, &result("DONE", "x")).await.is_err());

    // Kết quả của người được giao: chờ duyệt, chưa đóng phiếu
    repo::record_result(p, &worker, &id, &result("DONE", "Thay dao")).await.unwrap();
    let t = repo::photo_target(p, &worker, &id, "RESULT").await.unwrap();
    repo::photo_insert(p, &worker, &t, "RESULT", "r.jpg", "image/jpeg", &JPG).await.unwrap();
    let d = repo::detail(p, &tech, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.pending.as_deref(), d.allowed.approve, d.item.closed_at.is_none()), ("PENDING_APPROVAL", Some("DONE"), true, true));
    assert_eq!(repo::list(p, &tech, &tab_filter("WAITING")).await.unwrap().total, 1);
    assert!(err(repo::report(p, &bep, &input(w.cat_equipment, Some(w.may_xay), "", "", "URGENT")).await).contains("đang xử lý"));
    for no in [&worker, &bep] {
        assert!(repo::decide_result(p, no, &id, true, "").await.is_err());
    }
    // Trả lại: bắt buộc lý do, phiếu về Đang sửa cho người được giao
    assert!(err(repo::decide_result(p, &tech, &id, false, " ").await).contains("lý do trả lại"));
    repo::decide_result(p, &tech, &id, false, "Chưa có ảnh").await.unwrap();
    let d = repo::detail(p, &worker, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.item.claimer.as_deref(), d.item.pending.as_deref()), ("IN_PROGRESS", Some("Tên kt_viewer"), None));
    assert!(d.item.reply.unwrap().text.contains("Chưa có ảnh"));
    // Thiếu vật tư: duyệt thì vật tư có hiệu lực
    let missing = ResultInput { outcome: "WAITING_PARTS".into(), parts: vec![PartInput { kind: "VAT_TU".into(), name: "Dao xay".into(), quantity: 1, have: false }], ..Default::default() };
    repo::record_result(p, &worker, &id, &missing).await.unwrap();
    assert!(repo::detail(p, &tech, &id).await.unwrap().unwrap().parts.is_empty(), "chưa duyệt thì chưa ghi vật tư");
    repo::decide_result(p, &w.boss, &id, true, "").await.unwrap();
    let d = repo::detail(p, &bep, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.parts.len(), d.allowed.parts), ("WAITING_PARTS", 1, true));
    repo::parts_ready(p, &bep, &id, &PartsInput::default()).await.unwrap();
    // Đang theo dõi còn chờ duyệt: người ngoài kỹ thuật không thấy kết quả đó
    let until = (crate::server::auto_plan::today_vn() + chrono::Days::new(7)).format("%Y-%m-%d").to_string();
    repo::record_result(p, &worker, &id, &ResultInput { follow_until: until, ..result("MONITORING", "Theo dõi tiếng kêu") }).await.unwrap();
    let d = repo::detail(p, &bep, &id).await.unwrap().unwrap();
    assert!(d.item.pending.is_none() && d.item.reply.is_none(), "{:?}", d.item.reply);
    assert!(!d.events.iter().any(|e| e.note.as_deref().unwrap_or("").contains("tiếng kêu")));
    assert_eq!(repo::detail(p, &tech, &id).await.unwrap().unwrap().item.pending.as_deref(), Some("MONITORING"));
    repo::decide_result(p, &tech, &id, true, "").await.unwrap();
    assert_eq!(status_of(p, &id).await, "MONITORING");
    // Người quản trị không có quyền "Kết quả: Đang theo dõi" thì không ghi thay được (có quyền: test `quyen_tung_ket_qua`);
    // Admin ghi có hiệu lực ngay
    let no_mon = tech.clone().limit(&["suachua.claim".to_string(), "suachua.result_done".to_string()]);
    assert!(repo::record_result(p, &no_mon, &id, &result("DONE", "x")).await.is_err());
    repo::record_result(p, &w.boss, &id, &result("DONE", "Ổn")).await.unwrap();
    assert_eq!(status_of(p, &id).await, "DONE");
}

/// Việc 6, 7: người ngoài kỹ thuật thấy "Đang sửa"; lỗi mới khi đang theo dõi đưa phiếu cũ về Đang sửa, không có phiếu thứ hai.
#[tokio::test]
async fn loi_moi_khi_dang_theo_doi() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let until = (crate::server::auto_plan::today_vn() + chrono::Days::new(7)).format("%Y-%m-%d").to_string();
    let monitor = ResultInput { follow_until: until, ..result("MONITORING", "Theo dõi") };
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "WEEKLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id).await.unwrap();
    repo::record_result(p, &w.tech_a, &id, &monitor).await.unwrap();
    let ids = [w.tu_dong.to_string()];
    let b = repo::badges(p, &w.tech_b, &ids).await.unwrap();
    assert_eq!((b[0].label.as_str(), b[0].repair_id.as_str()), ("Đang theo dõi", id.as_str()));
    for outsider in [&w.bep, &w.bar] {
        let b = repo::badges(p, outsider, &ids).await.unwrap();
        let own = outsider.id == w.bep.id;
        assert_eq!((b[0].label.as_str(), b[0].repair_id.as_str()), ("Đang sửa", if own { id.as_str() } else { "" }));
        let h = repo::search_devices(p, outsider, "TD-014").await.unwrap().remove(0);
        assert_eq!((h.blocked, h.active_code.is_some(), h.active_label.as_deref()), (None, own, Some("Đang sửa")), "vẫn báo được");
    }
    let count = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repairs").fetch_one(p).await.unwrap() };

    // Cùng bộ phận: thấy lại phiếu, ảnh vào dòng thời gian
    let again = ReportInput { description: "Lại không lạnh".into(), ..input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT") };
    let ((msg, rid), reopened) = repo::report_or_reopen(p, &w.bep, &again).await.unwrap();
    assert!(reopened && rid == id && msg.contains("Đang sửa"), "{msg}");
    let t = repo::photo_target(p, &w.bep, &id, "UPDATE").await.unwrap();
    repo::photo_insert(p, &w.bep, &t, "UPDATE", "n.jpg", "image/jpeg", &JPG).await.unwrap();
    let d = repo::detail(p, &w.bep, &id).await.unwrap().unwrap();
    assert_eq!((d.item.status.as_str(), d.follow_until.clone(), d.item.claimer.as_deref(), d.item.description.as_str()), ("IN_PROGRESS", None, Some("Tên ky_thuat_a"), "Hư hỏng, cần kiểm tra"));
    let e = d.events.iter().find(|e| e.kind == "REOPEN").unwrap();
    assert!(e.note.as_deref().unwrap().contains("Lại không lạnh") && e.photos.len() == 1);
    assert_eq!(count().await, 1, "không có phiếu thứ hai");
    let until_db: Option<chrono::NaiveDate> = sqlx::query_scalar("SELECT follow_until FROM facility_repairs").fetch_one(p).await.unwrap();
    assert!(until_db.is_none(), "xóa hạn theo dõi");

    // Bộ phận khác: ghi nhận lỗi, không lộ mã, không xem và không gửi ảnh vào phiếu được
    repo::record_result(p, &w.tech_a, &id, &monitor).await.unwrap();
    let ((msg, rid), reopened) = repo::report_or_reopen(p, &w.bar, &ReportInput { description: "Chảy nước".into(), ..again.clone() }).await.unwrap();
    assert!(reopened && rid.is_empty() && !msg.contains("SC-"), "{msg}");
    assert_eq!((status_of(p, &id).await.as_str(), count().await), ("IN_PROGRESS", 1));
    assert!(repo::detail(p, &w.bar, &id).await.unwrap().is_none());
    assert!(err(repo::photo_target(p, &w.bar, &id, "UPDATE").await).contains("Không tìm thấy"));
    let d = repo::detail(p, &w.tech_b, &id).await.unwrap().unwrap();
    assert!(d.item.reply.unwrap().text.contains("Chảy nước"));

    // Đã qua hạn theo dõi: phiếu cũ tự Hoàn thành, lỗi mới là phiếu mới
    repo::record_result(p, &w.tech_a, &id, &monitor).await.unwrap();
    sqlx::query("UPDATE facility_repairs SET follow_until = follow_until - 8").execute(p).await.unwrap();
    let ((_, new_id), reopened) = repo::report_or_reopen(p, &w.bep, &again).await.unwrap();
    assert!(!reopened && new_id != id);
    assert_eq!((status_of(p, &id).await.as_str(), status_of(p, &new_id).await.as_str()), ("DONE", "OPEN"));
}

fn user_header() -> Vec<String> {
    ["Timestamp", "BỘ PHẬN YÊU CẦU", "NGƯỜI YÊU CẦU", "HẠNG MỤC SỬA CHỮA YÊU CẦU - VỊ TRÍ", "MÔ TẢ CHI TIẾT TÌNH TRẠNG TTB/CCDC", "SỐ LƯỢNG CẦN BẢO TRÌ", "MỨC ĐỘ YÊU CẦU", "HÌNH ẢNH TTB",
        "BP TECH XÁC NHẬN THÔNG TIN", "NGÀY BẮT ĐẦU BẢO TRÌ", "NGÀY KẾT THÚC BẢO TRÌ", "KẾT QUẢ", "HÌNH ẢNH HOÀN THÀNH", "PHẢN HỒI TỪ BP KỶ THUẬT (Mua vật tư, thiết bị)", "NẾU LÍ DO KHÔNG THỰC HIỆN", "Ghi chú riêng"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

/// 15 cột mẫu của bộ phận + cột riêng + 7 cột app cần (người dùng tự thêm, app không tự thêm).
fn full_header() -> Vec<String> {
    let mut h = user_header();
    h.extend(["MÃ YÊU CẦU", "PHÂN LOẠI HẠNG MỤC", "ĐỐI TƯỢNG", "MÃ THIẾT BỊ", "KHU VỰC", "VỊ TRÍ CHI TIẾT", "TRẠNG THÁI"].map(String::from));
    h
}

fn col_of(f: &fake::Fake, title: &str) -> usize {
    f.rows[0].iter().position(|h| h == title).unwrap_or_else(|| panic!("không có cột {title}: {:?}", f.rows[0]))
}

#[tokio::test]
async fn sheet_sync_end_to_end() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (base, fk) = fake::start("Phiếu SC").await;
    let g = Google::with_bases(&base, &base);
    let sheet_id = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
    {
        let mut f = fk.lock().unwrap();
        f.rows.push(full_header());
        // một dòng do Google Form nhập (chưa có mã), đã có kết quả
        let mut form = vec![String::new(); 16];
        form[0] = "10/12/2026 09:00:00".into();
        form[1] = "Bếp".into();
        form[2] = "Lan".into();
        form[3] = "Bàn inox - Bếp nóng".into();
        form[4] = "Gãy chân bàn".into();
        form[5] = "3".into();
        form[6] = "Kế hoạch tháng".into();
        form[10] = "12/12/2026".into();
        form[11] = "Hoạt động bình thường".into();
        form[15] = "ghi chú của tôi".into();
        f.rows.push(form);
        f.add_folder("ROOTFOLDER01", "Ảnh sửa chữa", None);
    }
    store::save(p, w.boss.id, sheet_id, "Phiếu SC", "ROOTFOLDER01", Some(15)).await.unwrap();

    // Yêu cầu trong app: có ký tự đầu "=" (không được thành công thức)
    let (_, a) = repo::report(p, &w.bep, &ReportInput { description: "=HYPERLINK(\"http://x\",\"bấm\")".into(), ..input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT") }).await.unwrap();
    let (_, b) = repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa", "cửa thoát hiểm trái", "WEEKLY")).await.unwrap();
    // Ảnh lúc báo (đang chờ tải lên Drive)
    let t = repo::photo_target(p, &w.bep, &a, "REQUEST").await.unwrap();
    repo::photo_insert(p, &w.bep, &t, "REQUEST", "SC-x_bao_1.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 9, 9]).await.unwrap();

    // Lượt 1: nhập dòng Form, tải ảnh, ghi 2 yêu cầu mới
    let rep = sync::run_with(p, &g).await.unwrap_or_else(|e| panic!("{}", e.message()));
    assert_eq!(rep.imported, 1);
    assert_eq!(rep.appended, 2);
    assert_eq!(rep.photos, 1);
    {
        let f = fk.lock().unwrap();
        assert!(f.input_options.iter().all(|o| o == "RAW"), "luôn ghi RAW: {:?}", f.input_options);
        let code = col_of(&f, "MÃ YÊU CẦU");
        assert_eq!(f.rows.len(), 4, "1 tiêu đề + 1 dòng Form + 2 yêu cầu");
        assert!(f.cell(2, code).starts_with("SC-"), "dòng Form được ghi mã");
        assert_eq!(f.cell(2, 15), "ghi chú của tôi", "cột riêng giữ nguyên");
        // dòng app ghi: thấy đủ cột theo mẫu của người dùng
        let mine = (3..=4).find(|r| f.cell(*r, 3).starts_with("Cửa")).unwrap();
        assert_eq!(f.cell(mine, 3), "Cửa - cửa thoát hiểm trái");
        assert_eq!(f.cell(mine, col_of(&f, "KHU VỰC")), "", "S3: cột KHU VỰC để trống");
        assert_eq!(f.cell(mine, col_of(&f, "VỊ TRÍ CHI TIẾT")), "cửa thoát hiểm trái");
        assert_eq!(f.cell(mine, 1), "Bar");
        assert_eq!(f.cell(mine, 6), "Kế hoạch tuần");
        assert_eq!(f.cell(mine, col_of(&f, "PHÂN LOẠI HẠNG MỤC")), "Cơ sở vật chất");
        assert_eq!(f.cell(mine, col_of(&f, "TRẠNG THÁI")), "Mới");
        let other = if mine == 3 { 4 } else { 3 };
        assert!(f.cell(other, 4).starts_with("=HYPERLINK"), "chữ bắt đầu bằng = vẫn là chữ");
        assert_eq!(f.cell(other, 6), "Cấp thiết");
        assert_eq!(f.cell(other, col_of(&f, "MÃ THIẾT BỊ")), "TD-014");
        // ảnh: thư mục gốc / năm-tháng / mã thiết bị
        let photo = f.files.iter().find(|x| x.name.ends_with("_bao_1.jpg")).expect("ảnh đã lên Drive");
        let path = f.path_of(&photo.id);
        assert!(path.starts_with("Ảnh sửa chữa/20") && path.ends_with("/TD-014/SC-x_bao_1.jpg"), "{path}");
        assert!(f.cell(other, 7).starts_with("https://drive.google.com/file/d/FILEID"), "ảnh tải lên trước rồi mới ghi dòng nên có đường dẫn ngay: {}", f.cell(other, 7));
    }
    // Dòng đã nhập: DB đúng
    let imp: (String, String, String, i32, String, bool) = sqlx::query_as("SELECT status, department_name, target_name, quantity, priority, sheet_dirty FROM facility_repairs WHERE import_fingerprint IS NOT NULL").fetch_one(p).await.unwrap();
    assert_eq!(imp, ("DONE".to_string(), "Bếp".to_string(), "Bàn inox".to_string(), 3, "MONTHLY".to_string(), false));
    // Nhân viên bộ phận Bếp thấy yêu cầu nhập từ Form (khớp tên bộ phận)
    assert!(repo::list(p, &w.bep, &tab_filter("CLOSED")).await.unwrap().total >= 1);

    // Lượt 2: không nhập lại, không nhân đôi, không ghi lại gì
    let rep = sync::run_with(p, &g).await.unwrap();
    assert_eq!((rep.imported, rep.appended, rep.photos, rep.updated), (0, 0, 0, 0), "{rep:?}");
    assert_eq!(fk.lock().unwrap().rows.len(), 4, "không thêm dòng");
    let writes_before = fk.lock().unwrap().writes;

    // Đổi một yêu cầu -> ghi đè ĐÚNG dòng đó, giữ cột riêng
    let (target_row, writes_after) = {
        repo::claim(p, &w.tech_a, &b).await.unwrap();
        let rep = sync::run_with(p, &g).await.unwrap();
        assert_eq!((rep.updated, rep.appended), (1, 0));
        let f = fk.lock().unwrap();
        let row = (3..=4).find(|r| f.cell(*r, 3).starts_with("Cửa")).unwrap();
        assert_eq!(f.cell(row, col_of(&f, "TRẠNG THÁI")), "Đang sửa");
        assert_eq!(f.cell(row, 8), "", "đã bỏ bước Xác nhận thông tin: nhận sửa không ghi cột xác nhận");
        assert!(f.cell(row, 9).contains("/12/2026"), "ngày bắt đầu: {}", f.cell(row, 9));
        (row, f.writes)
    };
    assert_eq!(writes_after, writes_before + 1);
    // Người dùng sửa tay cột riêng, rồi app cập nhật lại: không mất
    fk.lock().unwrap().rows[target_row - 1][15] = "ghi chú sau".into();
    repo::record_result(p, &w.tech_a, &b, &ResultInput { outcome: "WAITING_PARTS".into(), reason: String::new(), parts: vec![PartInput { kind: "VAT_TU".into(), name: "Bản lề".into(), quantity: 2, have: false }], eta: "2026-12-25".into(), follow_until: String::new() }).await.unwrap();
    sync::run_with(p, &g).await.unwrap();
    {
        let f = fk.lock().unwrap();
        assert_eq!(f.cell(target_row, 15), "ghi chú sau");
        assert_eq!(f.cell(target_row, 11), "Thiếu vật tư");
        assert!(f.cell(target_row, 13).contains("Bản lề x2") && f.cell(target_row, 13).contains("25/12/2026"), "{}", f.cell(target_row, 13));
    }

    // Google lỗi: không mất thay đổi, lần sau ghi bù
    repo::record_result(p, &w.tech_a, &b, &result("WAITING_VENDOR", "Đã đặt hàng")).await.unwrap();
    fk.lock().unwrap().fail_sheet = true;
    assert!(sync::run_with(p, &g).await.is_err());
    let dirty: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repairs WHERE sheet_dirty").fetch_one(p).await.unwrap();
    assert_eq!(dirty, 1, "vẫn còn cờ cần ghi");
    fk.lock().unwrap().fail_sheet = false;
    let rep = sync::run_with(p, &g).await.unwrap();
    assert_eq!(rep.updated, 1);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repairs WHERE sheet_dirty").fetch_one(p).await.unwrap(), 0);

    // Drive lỗi: ảnh còn trong app (xem được), phiếu và Sheet vẫn chạy; lần sau tải bù
    let t = repo::photo_target(p, &w.tech_a, &b, "RESULT").await.unwrap();
    repo::photo_insert(p, &w.tech_a, &t, "RESULT", "kq.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 7]).await.unwrap();
    fk.lock().unwrap().fail_drive = true;
    let r = sync::run_with(p, &g).await;
    assert!(r.is_err(), "Drive lỗi phải báo lỗi để tự thử lại");
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repair_photos WHERE drive_file_id IS NULL AND pending_data IS NOT NULL").fetch_one(p).await.unwrap(), 1);
    fk.lock().unwrap().fail_drive = false;
    let rep = sync::run_with(p, &g).await.unwrap();
    assert_eq!(rep.photos, 1);
    {
        let f = fk.lock().unwrap();
        let kq = f.files.iter().find(|x| x.name == "kq.jpg").unwrap();
        // thư mục năm-tháng và thư mục yêu cầu được dùng lại, không tạo trùng
        let path = f.path_of(&kq.id);
        assert!(path.ends_with(&format!("/{}/kq.jpg", sqlx::query_scalar::<_, String>("SELECT code FROM facility_repairs WHERE id = $1").bind(Uuid::parse_str(&b).unwrap()).fetch_one(p).await.unwrap())), "{path}");
        let folders = f.files.iter().filter(|x| x.mime == fake::FOLDER).count();
        assert_eq!(folders, 1 + 1 + 2, "gốc + tháng + (TD-014) + (mã yêu cầu cửa)");
    }
}

/// Người dùng 22/12/2026: "không được thêm cột ở sheet". Thiếu cột bắt buộc: không ghi gì, báo tên cột, yêu cầu còn chờ ghi.
#[tokio::test]
async fn thieu_cot_thi_khong_dung_vao_sheet() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (base, fk) = fake::start("Phiếu SC").await;
    let g = Google::with_bases(&base, &base);
    let mut header = user_header();
    header[4] = "Cột khác".into();
    let mut form = vec![String::new(); 16];
    form[3] = "Bàn inox - Bếp nóng".into();
    fk.lock().unwrap().rows.extend([header.clone(), form.clone()]);
    store::save(p, w.boss.id, "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789", "Phiếu SC", "", Some(15)).await.unwrap();
    repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa", "cửa thoát hiểm trái", "WEEKLY")).await.unwrap();
    for chieu in [sync::Chieu::CA_HAI, sync::Chieu::APP, sync::Chieu::SHEET] {
        let m = sync::run_with_dir(p, &g, chieu).await.err().expect("phải dừng").message();
        assert!(m.contains("Sheet thiếu 1 cột: MÔ TẢ CHI TIẾT TÌNH TRẠNG TTB/CCDC.") && m.contains("không tự thêm cột"), "{m}");
    }
    assert!(sync::kiem_tra_with(p, &g).await.err().expect("kiểm tra dữ liệu cũng báo").message().contains("Sheet thiếu 1 cột"));
    let f = fk.lock().unwrap();
    assert_eq!((f.writes, f.grid_expansions), (0, 0));
    assert_eq!(f.rows, vec![header, form], "Sheet giữ nguyên");
    drop(f);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repairs WHERE sheet_dirty").fetch_one(p).await.unwrap(), 1, "còn chờ ghi; chưa nhập dòng nào");
}

/// Người dùng chọn 1c (22/12/2026): Sheet đúng 15 cột mẫu, không có MÃ YÊU CẦU. App nhận dòng theo nội dung, không ghi trùng.
#[tokio::test]
async fn sheet_khong_co_cot_ma_nhan_dong_theo_noi_dung() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (base, fk) = fake::start("Phiếu SC").await;
    let g = Google::with_bases(&base, &base);
    let mut form = vec![String::new(); 16];
    (form[0], form[1], form[2], form[3], form[4]) = ("10/12/2026 9:00:05".into(), "Bếp".into(), "Lan".into(), "Bàn inox - Bếp nóng".into(), "Gãy chân bàn".into());
    form[15] = "ghi chú của tôi".into();
    fk.lock().unwrap().rows.extend([user_header(), form]);
    store::save(p, w.boss.id, "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789", "Phiếu SC", "", Some(15)).await.unwrap();
    let (_, b) = repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa", "cửa thoát hiểm trái", "WEEKLY")).await.unwrap();
    assert_eq!(sync::kiem_tra_with(p, &g).await.unwrap().sheet_moi, 1);
    let counts = |r: &sync::Report| (r.imported, r.appended, r.updated);
    let run = || async { sync::run_with(p, &g).await.unwrap_or_else(|e| panic!("{}", e.message())) };
    assert_eq!(counts(&run().await), (1, 1, 0));
    assert_eq!(counts(&run().await), (0, 0, 0), "không nhập lại, không ghi lại");
    assert_eq!(sync::kiem_tra_with(p, &g).await.unwrap().sheet_moi, 0);
    let check = |rows: usize| {
        let f = fk.lock().unwrap();
        assert_eq!(f.rows[0], user_header(), "không thêm cột");
        assert_eq!(f.rows.len(), rows, "{:?}", f.rows);
        assert!(f.rows.iter().all(|r| r.len() <= 16));
    };
    check(3);
    // Hai phiếu đổi trong app: ghi đúng dòng của mình dù Sheet đã đổi thứ tự; cột riêng giữ nguyên
    let imported: String = sqlx::query_scalar("SELECT id::text FROM facility_repairs WHERE import_fingerprint IS NOT NULL").fetch_one(p).await.unwrap();
    fk.lock().unwrap().rows.swap(1, 2);
    for id in [&imported, &b] {
        repo::claim(p, &w.tech_a, id).await.unwrap();
    }
    assert_eq!(counts(&run().await), (0, 0, 2));
    check(3);
    {
        let f = fk.lock().unwrap();
        assert!(f.cell(2, 3).starts_with("Cửa") && f.cell(3, 3).starts_with("Bàn inox"));
        assert_eq!((f.cell(3, 15), f.cell(3, 0)), ("ghi chú của tôi".to_string(), "10/12/2026 09:00:05".to_string()));
        assert!((2..=3).all(|r| !f.cell(r, 9).is_empty()), "ngày bắt đầu ở cả hai dòng");
    }
    assert_eq!(counts(&run().await), (0, 0, 0));
    // Người dùng sửa tay mô tả trên Sheet: không thành phiếu mới; lần sau app vẫn ghi vào dòng đó
    fk.lock().unwrap().rows[2][4] = "Gãy hai chân bàn".into();
    assert_eq!(counts(&run().await), (0, 0, 0));
    repo::record_result(p, &w.tech_a, &imported, &result("WAITING_VENDOR", "Đã gọi")).await.unwrap();
    assert_eq!(counts(&run().await), (0, 0, 1));
    check(3);
    // Google ghi xong nhưng app chưa kịp đánh dấu đã ghi: lần sau ghi lại đúng dòng, không thêm dòng
    let (_, c) = repo::report(p, &w.bar, &input(w.cat_building, None, "Đèn", "kho", "WEEKLY")).await.unwrap();
    assert_eq!(counts(&run().await), (0, 1, 0));
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id = $1").bind(Uuid::parse_str(&c).unwrap()).execute(p).await.unwrap();
    assert_eq!(counts(&run().await), (0, 0, 1));
    check(4);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM facility_repairs").fetch_one(p).await.unwrap(), 3);
}

/// Tab thật "MAINTENANCE REQUIRED - VVK" nhưng Cài đặt gõ khác hoa/thường.
#[tokio::test]
async fn tab_name_is_resolved() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (base, fk) = fake::start("MAINTENANCE REQUIRED - VVK").await;
    let g = Google::with_bases(&base, &base);
    let sheet_id = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
    {
        let mut f = fk.lock().unwrap();
        f.rows.push(full_header());
        f.cols = 23;
    }
    repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa", "cửa thoát hiểm trái", "WEEKLY")).await.unwrap();

    // Tên tab sai hẳn: báo kèm danh sách tab thật, không ghi gì
    store::save(p, w.boss.id, sheet_id, "Tab không có", "", Some(15)).await.unwrap();
    let err = sync::run_with(p, &g).await.err().expect("phải lỗi").message();
    assert!(err.contains("Không thấy tab “Tab không có”") && err.contains("“MAINTENANCE REQUIRED - VVK”"), "{err}");
    assert_eq!(fk.lock().unwrap().writes, 0);

    // Chỉ khác hoa/thường + dấu cách thừa: vẫn chạy, dùng tên thật
    store::save(p, w.boss.id, sheet_id, "  maintenance  required - vvk ", "", Some(15)).await.unwrap();
    let rep = sync::run_with(p, &g).await.unwrap_or_else(|e| panic!("{}", e.message()));
    assert_eq!(rep.appended, 1, "{rep:?}");
    let f = fk.lock().unwrap();
    assert_eq!((f.grid_expansions, f.cols), (0, 23), "không nới lưới Sheet");
    assert_eq!(f.rows.len(), 2);
    assert!(f.cell(2, col_of(&f, "MÃ YÊU CẦU")).starts_with("SC-"));
}

#[tokio::test]
async fn schedule_and_settings() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    // Chưa đặt gì: không có việc nền, không đánh thức database
    assert_eq!(sync::secs_until_next(p).await, None);
    sync::tick(p).await;
    assert!(store::load(p).await.unwrap().last_attempt_at.is_none(), "chưa cấu hình thì không thử");

    let sheet_id = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
    store::save(p, w.boss.id, sheet_id, "Phiếu SC", "", None).await.unwrap();
    // Đã cấu hình nhưng chưa có yêu cầu nào cần ghi và không đặt chu kỳ: vẫn không có việc
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = false").execute(p).await.unwrap();
    assert_eq!(sync::secs_until_next(p).await, None);
    // Có yêu cầu mới: cần ghi ngay
    repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    assert_eq!(sync::secs_until_next(p).await, Some(5.0));
    // Chạy không có khóa Google: ghi lỗi rõ ràng và chờ 2 phút mới thử lại
    sync::tick(p).await;
    let s = store::load(p).await.unwrap();
    assert_eq!(s.last_sync_ok, Some(false));
    assert!(s.last_sync_message.unwrap().contains("Nguồn dữ liệu › Cài đặt"));
    assert!(s.last_sync_auto);
    let wait = sync::secs_until_next(p).await.unwrap();
    assert!(wait > 100.0 && wait <= 120.0, "{wait}");
    let attempt = store::load(p).await.unwrap().last_attempt_at;
    sync::tick(p).await;
    assert_eq!(store::load(p).await.unwrap().last_attempt_at, attempt, "đang chờ thử lại thì không gọi tiếp");
    // Đặt chu kỳ: tới hạn tính từ lần thử gần nhất
    store::save(p, w.boss.id, sheet_id, "Phiếu SC", "", Some(15)).await.unwrap();
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = false").execute(p).await.unwrap();
    store::record(p, true, "ok", true).await.unwrap();
    let w2 = sync::secs_until_next(p).await.unwrap();
    assert!(w2 > 14.0 * 60.0 && w2 <= 15.0 * 60.0, "{w2}");
    // Ràng buộc database chặn dữ liệu sai
    assert!(store::save(p, w.boss.id, "ngắn", "t", "", None).await.is_err());
    assert!(store::save(p, w.boss.id, sheet_id, "t", "", Some(2)).await.is_err());
    // Quản lý hạng mục/khu vực
    assert!(err(repo::save_category(p, &w.boss, &hang_muc("", "thiết bị điện", true, true)).await).contains("Đã có"), "tên trùng không phân biệt hoa thường");
    repo::save_category(p, &w.boss, &hang_muc("", "Âm thanh", false, true)).await.unwrap();
    let cats = repo::categories(p, true).await.unwrap();
    let am = cats.iter().find(|c| c.name == "Âm thanh").unwrap().id.clone();
    repo::save_category(p, &w.boss, &hang_muc(&am, "Âm thanh", true, false)).await.unwrap();
    assert!(!repo::categories(p, false).await.unwrap().iter().any(|c| c.name == "Âm thanh"), "hạng mục ẩn không hiện trong form");
    assert_eq!(repo::options(p, &w.bep).await.unwrap().my_department, "Bếp");
    let _ = w.dept_bep;
}

/// Việc 10 (L031): "Kiểm tra kết nối" kiểm đúng giá trị đang có trong ô, không cần Lưu; "Chưa đặt" chỉ khi ô trống.
#[tokio::test]
async fn kiem_tra_ket_noi_theo_o_dang_nhap() {
    use super::service::{check_lines, CheckInput};
    let (base, fk) = fake::start("Phiếu SC").await;
    fk.lock().unwrap().rows.push(full_header());
    fk.lock().unwrap().add_folder("ROOTFOLDER01", "Ảnh sửa chữa", None);
    let g = Google::with_bases(&base, &base);
    let texts = |l: Vec<CheckLine>| l.into_iter().map(|c| format!("{}:{}", c.level, c.text)).collect::<Vec<_>>().join("\n");
    let sheet = "https://docs.google.com/spreadsheets/d/1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789/edit#gid=0";
    let folder = "https://drive.google.com/drive/folders/ROOTFOLDER01?usp=sharing";
    let i = CheckInput::new(sheet, " Phiếu SC ", folder);
    let t = texts(check_lines(&g, &i, None).await);
    assert!(t.contains("ok:Đọc được tab “Phiếu SC”") && t.contains("ok:Thư mục ảnh “Ảnh sửa chữa”") && !t.contains("Chưa đặt"), "{t}");
    assert!(!t.contains("Tên tab trong Cài đặt"), "dấu cách thừa không báo lệch tên: {t}");
    let t = texts(check_lines(&g, &CheckInput::new("", "", ""), None).await);
    assert!(t.contains("warn:Chưa đặt Google Sheet") && t.contains("warn:Chưa đặt thư mục"), "{t}");
    let t = texts(check_lines(&g, &CheckInput::new("abc", "x", "a/b"), None).await);
    assert!(t.contains("err:Link hoặc ID Google Sheet không đúng.") && t.contains("err:Link hoặc ID thư mục Google Drive không đúng."), "{t}");
    let t = texts(check_lines(&g, &CheckInput::new(sheet, " ", folder), None).await);
    assert!(t.contains("err:Nhập tên tab") && !t.contains("Chưa đặt Google Sheet"), "{t}");
    // So với cấu hình đã lưu theo ID
    let mut saved = store::Settings { sheet_id: "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789".into(), tab_name: "Phiếu SC".into(), folder_id: "ROOTFOLDER01".into(), interval_minutes: None, last_attempt_at: None, last_sync_at: None, last_sync_ok: None, last_sync_message: None, last_sync_auto: false };
    assert!(!i.differs(&saved));
    saved.sheet_id.clear();
    assert!(i.differs(&saved));
}

/// Chạy tay để chụp giao diện: máy Google giả trên cổng cố định, có sẵn Sheet mẫu. `cargo test ... serve_fake_google -- --ignored`
#[tokio::test]
#[ignore]
async fn serve_fake_google() {
    let port: u16 = std::env::var("FAKE_PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(3555);
    let (base, fk) = fake::start_on(port, "Phiếu SC").await;
    {
        let mut f = fk.lock().unwrap();
        f.rows.push(full_header());
        let mut form = vec![String::new(); 16];
        form[0] = "10/12/2026 09:00:00".into();
        form[1] = "Bếp".into();
        form[2] = "Lan".into();
        form[3] = "Bàn inox - Bếp nóng".into();
        form[4] = "Gãy chân bàn".into();
        form[5] = "3".into();
        form[6] = "Kế hoạch tháng".into();
        f.rows.push(form);
        f.add_folder("ROOTFOLDER01", "Ảnh sửa chữa", None);
    }
    eprintln!("FAKE GOOGLE {base}");
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
    }
}

/// TASK-152: a soft-deleted claimer keeps the request (shown as "(đã xóa) …") and Admin can release it.
#[tokio::test]
async fn deleted_claimer_keeps_request_and_admin_can_release() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    repo::claim(p, &w.tech_a, &id).await.unwrap();
    let tech_name = w.tech_a.full_name.clone();

    crate::server::auth::admin::delete(p, w.boss.id, w.tech_a.id, "ky_thuat_a").await.unwrap();

    assert_eq!(status_of(p, &id).await, "IN_PROGRESS");
    let d = repo::detail(p, &w.boss, &id).await.unwrap().unwrap();
    let shown = format!("(đã xóa) {tech_name}");
    assert_eq!(d.item.claimer.as_deref(), Some(shown.as_str()));
    assert!(d.events.iter().any(|e| e.kind == "CLAIM" && e.user == shown), "{:?}", d.events);
    let listed = repo::list(p, &w.boss, &tab_filter("all")).await.unwrap();
    assert!(!format!("{listed:?}").contains("Hệ thống"));

    repo::release(p, &w.boss, &id, "").await.unwrap();
    assert_eq!(status_of(p, &id).await, "OPEN");
}

/// Inserts one ticket directly (any status); `closed_days_ago` = how long ago a closed ticket was closed.
async fn raw_repair(w: &World, reporter: &Actor, dept: Option<Uuid>, status: &str, closed_days_ago: Option<i32>) {
    let handler = w.tech_a.id;
    let (claimed, closed) = match status {
        "OPEN" => (false, false),
        "DONE" | "NOT_DONE" | "REJECTED" | "SCRAPPED" => (false, true),
        _ => (true, false),
    };
    sqlx::query(
        "INSERT INTO facility_repairs (description, status, reported_by, department_id, category_id, claimed_by, claimed_at, done_by, done_at) \
         VALUES ('mô tả', $1, $2, $3, $4, \
                 CASE WHEN $5 THEN $6 END, CASE WHEN $5 THEN now() END, \
                 CASE WHEN $7 THEN $6 END, CASE WHEN $7 THEN now() - make_interval(days => $8) END)",
    )
    .bind(status)
    .bind(reporter.id)
    .bind(dept)
    .bind(w.cat_building)
    .bind(claimed)
    .bind(handler)
    .bind(closed)
    .bind(closed_days_ago.unwrap_or(0))
    .execute(&w.pool)
    .await
    .unwrap();
}

/// TASK-119 home card: same visibility and status groups as the list tabs; "closed this month" counts only this month (Vietnam time).
#[tokio::test]
async fn home_summary_follows_visibility_and_the_list_counts() {
    let Some(w) = world().await else { return };
    let bar_dept: Uuid = sqlx::query_scalar("SELECT id FROM departments WHERE code = 'BAR'").fetch_one(&w.pool).await.unwrap();
    let (x, y) = (Some(w.dept_bep), Some(bar_dept));
    raw_repair(&w, &w.bep, x, "OPEN", None).await; // reported by V1
    raw_repair(&w, &w.tech_b, x, "OPEN", None).await; // department X, reported by someone else
    raw_repair(&w, &w.bar, y, "OPEN", None).await; // department Y
    raw_repair(&w, &w.tech_a, x, "IN_PROGRESS", None).await;
    raw_repair(&w, &w.bar, y, "IN_PROGRESS", None).await;
    raw_repair(&w, &w.tech_a, x, "WAITING_PARTS", None).await;
    raw_repair(&w, &w.bar, y, "PROPOSE_SCRAP", None).await;
    raw_repair(&w, &w.tech_a, x, "DONE", Some(0)).await; // closed now
    raw_repair(&w, &w.bar, y, "NOT_DONE", Some(0)).await; // closed now
    raw_repair(&w, &w.tech_a, x, "DONE", Some(40)).await; // closed in an earlier month

    let month: i32 = sqlx::query_scalar("SELECT EXTRACT(MONTH FROM now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::int").fetch_one(&w.pool).await.unwrap();
    for staff in [&w.boss, &w.tech_a] {
        let s = repo::summary(&w.pool, staff).await.unwrap();
        assert_eq!((s.waiting, s.in_progress, s.pending_approval, s.closed_this_month), (3, 2, 2, 2), "kỹ thuật/Admin thấy mọi phiếu");
        assert_eq!(s.month, month as u32);
    }
    let v1 = repo::summary(&w.pool, &w.bep).await.unwrap();
    assert_eq!((v1.waiting, v1.in_progress, v1.pending_approval, v1.closed_this_month), (2, 1, 1, 1), "V1: phiếu của mình + bộ phận mình");
    let y_only = repo::summary(&w.pool, &w.bar).await.unwrap();
    assert_eq!((y_only.waiting, y_only.in_progress, y_only.pending_approval, y_only.closed_this_month), (1, 1, 1, 1));

    // TC-05: the 3 numbers equal the tab counts of the list for the same person
    for who in [&w.boss, &w.tech_a, &w.bep, &w.bar] {
        let s = repo::summary(&w.pool, who).await.unwrap();
        let c = repo::list(&w.pool, who, &tab_filter("OPEN")).await.unwrap().counts;
        assert_eq!((s.waiting, s.in_progress, s.pending_approval), (c.open, c.in_progress, c.waiting));
    }
}

/// Trang Tổng quan: tổng số là số thật theo quyền xem, số hiện tại không đổi theo kỳ, "Đã đóng" và "Mới báo" theo kỳ.
#[tokio::test]
async fn tong_quan_theo_quyen_va_ky() {
    let Some(w) = world().await else { return };
    let bar_dept: Uuid = sqlx::query_scalar("SELECT id FROM departments WHERE code = 'BAR'").fetch_one(&w.pool).await.unwrap();
    let today = crate::server::auto_plan::today_vn();
    let load = |a: Actor, f: RepairFilter| {
        let pool = w.pool.clone();
        async move { super::tong_quan::load(&pool, &a, &f, today).await.unwrap() }
    };
    for _ in 0..7 {
        raw_repair(&w, &w.tech_a, Some(w.dept_bep), "WAITING_PARTS", None).await;
    }
    raw_repair(&w, &w.bar, Some(bar_dept), "PROPOSE_SCRAP", None).await;
    raw_repair(&w, &w.bar, Some(bar_dept), "DONE", Some(0)).await;
    let all = load(w.tech_a.clone(), RepairFilter::default()).await;
    assert_eq!((all.pending_approval, all.pending_rows.len(), all.closed), (8, 8, 1));
    assert_eq!(all.new_rows.len() as i64, all.new_total);
    let bep = load(w.bep.clone(), RepairFilter::default()).await;
    assert_eq!((bep.pending_approval, bep.pending_rows.len(), bep.closed), (7, 7, 0), "không thấy phiếu bộ phận khác");
    assert!(bep.new_rows.iter().all(|r| r.cells.len() == 5) && bep.new_total < all.new_total);
    let old = load(w.tech_a.clone(), RepairFilter { ky: Some("t1".into()), nam: Some(2001), ..Default::default() }).await;
    assert_eq!((old.pending_approval, old.closed, old.new_total, old.label.as_str()), (8, 0, 0, "Tháng 1/2001"));
}

/// "Kiểm tra dữ liệu" chỉ đọc; "Đồng bộ app" chỉ nhập dòng mới từ Sheet; "Đồng bộ sheet" chỉ ghi lên Sheet + tải ảnh
/// (người dùng chọn 2a, 2c, 21/12/2026).
#[tokio::test]
async fn kiem_tra_du_lieu_va_dong_bo_hai_chieu_rieng() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (base, fk) = fake::start("Phiếu SC").await;
    let g = Google::with_bases(&base, &base);
    {
        let mut f = fk.lock().unwrap();
        f.rows.push(full_header());
        let mut form = vec![String::new(); 16];
        form[0] = "10/12/2026 09:00:00".into();
        form[1] = "Bếp".into();
        form[2] = "Lan".into();
        form[3] = "Bàn inox - Bếp nóng".into();
        form[4] = "Gãy chân bàn".into();
        f.rows.push(form);
        f.add_folder("ROOTFOLDER01", "Ảnh sửa chữa", None);
    }
    store::save(p, w.boss.id, "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789", "Phiếu SC", "ROOTFOLDER01", None).await.unwrap();
    let (_, a) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "URGENT")).await.unwrap();
    let t = repo::photo_target(p, &w.bep, &a, "REQUEST").await.unwrap();
    repo::photo_insert(p, &w.bep, &t, "REQUEST", "SC-x_bao_1.jpg", "image/jpeg", &[0xFF, 0xD8, 0xFF, 9, 9]).await.unwrap();

    let writes0 = fk.lock().unwrap().writes;
    let k = sync::kiem_tra_with(p, &g).await.unwrap_or_else(|e| panic!("{}", e.message()));
    assert_eq!((k.sheet_moi, k.app_chua_ghi, k.anh_cho), (1, 1, 1));
    {
        let f = fk.lock().unwrap();
        assert_eq!((f.writes, f.rows.len()), (writes0, 2), "kiểm tra không ghi gì");
    }

    let rep = sync::run_with_dir(p, &g, sync::Chieu::APP).await.unwrap_or_else(|e| panic!("{}", e.message()));
    assert_eq!((rep.imported, rep.appended, rep.updated, rep.photos), (1, 0, 0, 0), "{rep:?}");
    let k = sync::kiem_tra_with(p, &g).await.unwrap();
    assert_eq!((k.sheet_moi, k.app_chua_ghi, k.anh_cho), (0, 1, 1));

    let rep = sync::run_with_dir(p, &g, sync::Chieu::SHEET).await.unwrap_or_else(|e| panic!("{}", e.message()));
    assert_eq!((rep.imported, rep.appended, rep.photos), (0, 1, 1), "{rep:?}");
    let k = sync::kiem_tra_with(p, &g).await.unwrap();
    assert_eq!((k.sheet_moi, k.app_chua_ghi, k.anh_cho), (0, 0, 0));
    assert_eq!(fk.lock().unwrap().rows.len(), 3);
}

/// Xuất Excel / CSV: đúng tab, đúng quyền xem của người tải, ngày có năm; "Đang theo dõi" không lộ ra ngoài kỹ thuật.
#[tokio::test]
async fn xuat_file_theo_quyen_xem_va_bo_loc() {
    use super::xuat_file::table;
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let (_, a) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "WEEKLY")).await.unwrap();
    repo::report(p, &w.bar, &input(w.cat_building, None, "Cửa kho", "Tầng 1", "URGENT")).await.unwrap();
    let col = |t: &crate::server::export::Table, name: &str| t.headers.iter().position(|h| h == name).unwrap();

    let all = table(p, &w.tech_a, &tab_filter("OPEN")).await.unwrap();
    assert!(all.rows.iter().all(|r| r.len() == all.headers.len()) && all.widths.len() == all.headers.len());
    let names = |t: &crate::server::export::Table| t.rows.iter().map(|r| r[col(t, "ĐỐI TƯỢNG")].clone()).collect::<Vec<_>>();
    assert_eq!(names(&all), ["Cửa kho", "Tủ đông 2 cánh"], "đủ mọi phiếu, Cấp thiết trước như trên trang");
    assert_eq!(names(&table(p, &w.bep, &tab_filter("OPEN")).await.unwrap()), ["Tủ đông 2 cánh"], "chỉ phiếu bộ phận mình");
    assert_eq!(names(&table(p, &w.tech_a, &RepairFilter { search: "Cửa".into(), ..tab_filter("OPEN") }).await.unwrap()), ["Cửa kho"]);
    let day = &all.rows[0][col(&all, "NGÀY BÁO")];
    assert_eq!(day.len(), "22/12/2026 09:05".len(), "{day}");

    repo::claim(p, &w.tech_a, &a).await.unwrap();
    let until = (crate::server::auto_plan::today_vn() + chrono::Days::new(7)).format("%Y-%m-%d").to_string();
    repo::record_result(p, &w.tech_a, &a, &ResultInput { follow_until: until, ..result("MONITORING", "Nghe tiếng kêu lạ") }).await.unwrap();
    let tech = table(p, &w.tech_b, &tab_filter("WAITING")).await.unwrap();
    assert_eq!(tech.rows[0][col(&tech, "TRẠNG THÁI")], "Đang theo dõi");
    assert!(table(p, &w.bep, &tab_filter("WAITING")).await.unwrap().rows.is_empty());
    let own = table(p, &w.bep, &tab_filter("IN_PROGRESS")).await.unwrap();
    assert_eq!(own.rows[0][col(&own, "TRẠNG THÁI")], "Đang sửa");
    assert!(!own.rows[0].join("|").to_lowercase().contains("theo dõi") && !own.rows[0].join("|").contains("Nghe tiếng kêu"), "{:?}", own.rows[0]);
    let closed = table(p, &w.tech_a, &RepairFilter { ky: Some("q4".into()), nam: Some(2026), ..tab_filter("CLOSED") }).await.unwrap();
    assert_eq!(closed.preamble[0][0], "MAINTENANCE REQUIRED · Đã đóng · Quý 4/2026");
}

/// QT14, E5: mỗi kết quả một quyền; phiếu Đang theo dõi do người có quyền "Kết quả: Đang theo dõi" ghi tiếp.
#[tokio::test]
async fn quyen_tung_ket_qua() {
    let Some(w) = world().await else { return };
    let p = &w.pool;
    let without = |a: &Actor, off: &[&str]| {
        let keys: Vec<String> = crate::apps::FEATURES.iter().map(|f| f.key.to_string()).filter(|k| !off.contains(&k.as_str())).collect();
        a.clone().limit(&keys)
    };
    let until = (crate::server::auto_plan::today_vn() + chrono::Days::new(7)).format("%Y-%m-%d").to_string();
    let monitor = ResultInput { follow_until: until, ..result("MONITORING", "Theo dõi") };
    let (_, id) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.tu_dong), "", "", "WEEKLY")).await.unwrap();
    // Tắt Nhận sửa: không còn nút, máy chủ cũng chặn
    let no_claim = without(&w.tech_a, &["suachua.claim"]);
    assert!(!repo::detail(p, &no_claim, &id).await.unwrap().unwrap().allowed.claim);
    assert!(repo::claim(p, &no_claim, &id).await.is_err());
    repo::claim(p, &w.tech_a, &id).await.unwrap();
    // Tắt một kết quả: chỉ kết quả đó bị chặn, lựa chọn không gửi về trình duyệt
    let no_mon = without(&w.tech_a, &["suachua.result_monitoring"]);
    let d = repo::detail(p, &no_mon, &id).await.unwrap().unwrap();
    assert!(d.allowed.result && d.outcomes.len() == 6 && !d.outcomes.iter().any(|o| o == "MONITORING"));
    assert!(err(repo::record_result(p, &no_mon, &id, &monitor).await).contains("không được ghi kết quả"));
    assert_eq!(status_of(p, &id).await, "IN_PROGRESS");
    // Người quản trị khác không ghi được phiếu Đang sửa, nhưng ghi được khi Đang theo dõi
    assert!(repo::record_result(p, &w.tech_b, &id, &monitor).await.is_err());
    repo::record_result(p, &w.tech_a, &id, &monitor).await.unwrap();
    assert!(!repo::detail(p, &no_mon, &id).await.unwrap().unwrap().allowed.result, "người nhận sửa mất quyền Đang theo dõi");
    assert!(repo::record_result(p, &no_mon, &id, &result("DONE", "")).await.is_err());
    assert!(repo::detail(p, &w.tech_b, &id).await.unwrap().unwrap().allowed.result);
    let t = repo::photo_target(p, &w.tech_b, &id, "RESULT").await.unwrap();
    repo::photo_insert(p, &w.tech_b, &t, "RESULT", "k.jpg", "image/jpeg", &JPG).await.unwrap();
    assert!(repo::record_result(p, &w.bep, &id, &result("DONE", "")).await.is_err(), "người báo không ghi được");
    assert!(repo::detail(p, &w.bep, &id).await.unwrap().unwrap().outcomes.is_empty());
    repo::record_result(p, &w.tech_b, &id, &result("DONE", "Hết kêu")).await.unwrap();
    assert_eq!(status_of(p, &id).await, "DONE");
    // Không còn quyền Kết quả nào: không có nút
    let (_, id2) = repo::report(p, &w.bep, &input(w.cat_equipment, Some(w.may_xay), "", "", "WEEKLY")).await.unwrap();
    repo::claim(p, &w.tech_a, &id2).await.unwrap();
    let none: Vec<&str> = crate::sua_chua::logic::OUTCOME_FEATURES.iter().map(|f| f.1).collect();
    assert!(!repo::detail(p, &without(&w.tech_a, &none), &id2).await.unwrap().unwrap().allowed.result);
}
