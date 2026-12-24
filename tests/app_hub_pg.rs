//! Hub ứng dụng với PostgreSQL thật và một máy chủ HTTP thật (cổng ngẫu nhiên, không cần Google).
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public` của database đó,
//! nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use axum::routing::{get, post};
use axum::{middleware, Router};
use maintenance_dashboard::server::apps::{self, guard};
use maintenance_dashboard::server::auth::http::COOKIE_NAME;
use maintenance_dashboard::server::auth::session;
use maintenance_dashboard::server::db;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn user(pool: &PgPool, name: &str, role: &str) -> (Uuid, String) {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id",
    )
    .bind(name)
    .bind(role)
    .fetch_one(pool)
    .await
    .unwrap();
    let token = session::create(pool, id).await.unwrap();
    (id, token)
}

struct Client {
    http: reqwest::Client,
    base: String,
}

impl Client {
    async fn status(&self, method: &str, path: &str, token: &str) -> (u16, String) {
        let url = format!("{}{}", self.base, path);
        let req = if method == "POST" { self.http.post(url) } else { self.http.get(url) };
        let resp = req.header("cookie", format!("{COOKIE_NAME}={token}")).send().await.unwrap();
        let status = resp.status().as_u16();
        let location = resp
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        (status, location)
    }
}

#[tokio::test]
async fn app_hub_toggles_apps_independently() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    db::init_pool(pool.clone());

    apps::ensure_defaults(&pool).await.unwrap();
    let map = apps::settings(&pool).await.unwrap();
    assert_eq!(map.len(), 7);
    assert!(map.values().all(|s| s.enabled));
    assert_eq!(map["mail"].allowed_roles, vec!["ADMIN".to_string()], "Quét mail mặc định chỉ dành cho quản trị viên");

    let (admin_id, admin_tok) = user(&pool, "admin1", "ADMIN").await;
    let (_, editor_tok) = user(&pool, "editor1", "EDITOR").await;
    let (_, viewer_tok) = user(&pool, "viewer1", "VIEWER").await;

    // Máy chủ thật với một route cho mỗi nhóm đường dẫn, đặt lớp chặn đúng như main.rs
    let ok = || async { "ok" };
    let router = Router::new()
        .route("/", get(ok))
        .route("/settings", get(ok))
        .route("/dashboard", get(ok))
        .route("/equipment", get(ok))
        .route("/equipment/{id}", get(ok))
        .route("/events", get(ok))
        .route("/events/admin", get(ok))
        .route("/events/{id}", get(ok))
        .route("/events/{id}/stage", get(ok))
        .route("/import-export", get(ok))
        .route("/api/maintenance/add_history_entry123", post(ok))
        .route("/api/maintenance/preview_sheet_sync123", post(ok))
        .route("/api/maintenance/list_equipment123", post(ok))
        .route("/api/events/load_week123", post(ok))
        .route("/api/mail/scan_mail123", post(ok))
        .route("/api/GetCurrentUser123", post(ok))
        .route("/ho-so", get(ok))
        .route("/ho-so/{key}", get(ok))
        .route("/ho-so/tep/{id}", get(ok))
        .route("/ho-so/them", post(ok))
        .route("/api/hoso/hoso_list123", post(ok))
        .route("/sua-chua", get(ok))
        .route("/sua-chua/anh", post(ok))
        .route("/sua-chua/anh/{id}", get(ok))
        .route("/api/suachua/suachua_list123", post(ok))
        .route("/tool/chuyen-doi", get(ok))
        .route("/tool/chuyen-doi/xuat", get(ok))
        .route("/tool/chuyen-doi/tep", post(ok))
        .route("/api/tool/tool_cd_chay123", post(ok))
        .route("/api/tool/tool_cd_tra_lai123", post(ok))
        .route("/tool/ma-qr", get(ok))
        .route("/tool/doi-ma", get(ok))
        .route("/tool/doi-ma/xuat", get(ok))
        .route("/tool/doi-ma/tep", post(ok))
        .route("/api/tool/tool_dm_trang123", post(ok))
        .route("/api/tool/tool_dm_chay123", post(ok))
        .route("/tool/lich-su-ma-qr", get(ok))
        .route("/tool/ma-qr/anh", get(ok))
        .route("/tool/ma-qr/tai", post(ok))
        .route("/api/tool/tool_qr_mau123", post(ok))
        .route("/api/tool/tool_qr_luu123", post(ok))
        .route("/tool/du-lieu-chung", get(ok))
        .route("/tool/du-lieu-chung/xuat", get(ok))
        .route("/api/tool/tool_dlc_so_sanh123", post(ok))
        .route("/api/tool/tool_dlc_dong_bo123", post(ok))
        .route("/nang-luong/dien", get(ok))
        .route("/nang-luong/xuat", get(ok))
        .route("/api/nangluong/nangluong_dien123", post(ok))
        .layer(middleware::from_fn(guard));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let c = Client {
        http: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap(),
        base: format!("http://{addr}"),
    };

    let pages = ["/dashboard", "/equipment/A1", "/events"];
    let apis = ["/api/maintenance/list_equipment123", "/api/events/load_week123"];

    // 1. Mọi app bật: viewer vào được 2 app đầu, không vào được "Quét mail" (mặc định chỉ ADMIN)
    for p in pages {
        assert_eq!(c.status("GET", p, &viewer_tok).await.0, 200, "{p}");
    }
    for p in apis {
        assert_eq!(c.status("POST", p, &viewer_tok).await.0, 200, "{p}");
    }
    // Năng Lượng: mặc định ai cũng xem và xuất được (đồng bộ: hàm tự kiểm Admin, dong_bo.rs::bam_tay)
    for p in ["/nang-luong/dien", "/nang-luong/xuat"] {
        assert_eq!(c.status("GET", p, &viewer_tok).await.0, 200, "{p}");
    }
    assert_eq!(c.status("POST", "/api/nangluong/nangluong_dien123", &viewer_tok).await.0, 200);
    let (s, loc) = c.status("GET", "/events/admin", &viewer_tok).await;
    assert_eq!((s, loc.as_str()), (303, "/apps?app=mail&why=role"));
    assert_eq!(c.status("POST", "/api/mail/scan_mail123", &viewer_tok).await.0, 403);
    assert_eq!(c.status("GET", "/events/admin", &admin_tok).await.0, 200);

    // Tool hỗ trợ: mặc định chỉ Admin
    for (tok, trang, ham) in [(&admin_tok, 200, 200), (&editor_tok, 303, 403), (&viewer_tok, 303, 403)] {
        for p in ["/tool/du-lieu-chung", "/tool/du-lieu-chung/xuat", "/tool/chuyen-doi", "/tool/chuyen-doi/xuat", "/tool/ma-qr", "/tool/lich-su-ma-qr", "/tool/ma-qr/anh", "/tool/doi-ma", "/tool/doi-ma/xuat"] {
            assert_eq!(c.status("GET", p, tok).await.0, trang, "{p}");
        }
        for p in ["/api/tool/tool_dlc_so_sanh123", "/api/tool/tool_dlc_dong_bo123", "/api/tool/tool_cd_chay123", "/api/tool/tool_cd_tra_lai123", "/api/tool/tool_qr_mau123", "/api/tool/tool_qr_luu123", "/api/tool/tool_dm_trang123", "/api/tool/tool_dm_chay123"] {
            assert_eq!(c.status("POST", p, tok).await.0, ham, "{p}");
        }
        // Tải file Excel lên: người không được cấp quyền không gửi được
        assert_eq!(c.status("POST", "/tool/chuyen-doi/tep", tok).await.0 == 200, ham == 200);
        assert_eq!(c.status("POST", "/tool/doi-ma/tep", tok).await.0 == 200, ham == 200);
        assert_eq!(c.status("POST", "/tool/ma-qr/tai", tok).await.0 == 200, ham == 200);
    }

    // 1b. Hồ sơ kỹ thuật: ai cũng xem được, chỉ EDITOR trở lên được thêm file
    for tok in [&admin_tok, &editor_tok, &viewer_tok] {
        for p in ["/ho-so", "/ho-so/12", "/ho-so/tep/abcDEF_123-xyz"] {
            assert_eq!(c.status("GET", p, tok).await.0, 200, "{p}");
        }
        assert_eq!(c.status("POST", "/api/hoso/hoso_list123", tok).await.0, 200);
    }
    assert_eq!(c.status("POST", "/ho-so/them", &editor_tok).await.0, 200);
    assert_eq!(c.status("POST", "/ho-so/them", &admin_tok).await.0, 200);
    // Quyền thêm file (Gia hạn / Hạng mục mới) do chính hàm xử lý kiểm theo việc đang làm; lớp chặn chỉ xét ở mức app.
    // Tắt riêng "Gia hạn": EDITOR mất đúng quyền đó, còn Hạng mục mới; quản trị viên vẫn đủ; xem vẫn chạy
    let rights = |tok: String| {
        let pool = pool.clone();
        async move {
            let u = maintenance_dashboard::server::auth::session::lookup(&pool, &tok).await.unwrap().unwrap();
            use maintenance_dashboard::api::auth::feature_allowed;
            (feature_allowed(&u, "hoso.add").await.unwrap(), feature_allowed(&u, "hoso.add_new").await.unwrap())
        }
    };
    assert_eq!(rights(editor_tok.clone()).await, (true, true));
    assert_eq!(rights(viewer_tok.clone()).await, (false, false));
    apps::set_feature_enabled(&pool, admin_id, "hoso.add", false).await.unwrap();
    assert_eq!(rights(editor_tok.clone()).await, (false, true));
    assert_eq!(rights(admin_tok.clone()).await, (true, true));
    assert_eq!(c.status("GET", "/ho-so", &editor_tok).await.0, 200);
    assert_eq!(c.status("GET", "/ho-so/tep/abcDEF_123-xyz", &viewer_tok).await.0, 200);
    apps::set_feature_enabled(&pool, admin_id, "hoso.add", true).await.unwrap();
    assert_eq!(rights(editor_tok.clone()).await, (true, true));

    // 1c. Sửa chữa là app riêng: ai cũng xem/báo sửa được; công tắc "Báo sửa" chỉ chặn gửi yêu cầu và ảnh, không chặn xem
    for tok in [&admin_tok, &editor_tok, &viewer_tok] {
        for p in ["/sua-chua", "/sua-chua/anh/0b6f1a3e-0000-4000-8000-000000000001"] {
            assert_eq!(c.status("GET", p, tok).await.0, 200, "{p}");
        }
        assert_eq!(c.status("POST", "/api/suachua/suachua_list123", tok).await.0, 200);
        assert_eq!(c.status("POST", "/sua-chua/anh", tok).await.0, 200);
    }
    apps::set_feature_enabled(&pool, admin_id, "suachua.report", false).await.unwrap();
    assert_eq!(c.status("POST", "/sua-chua/anh", &viewer_tok).await.0, 303);
    assert_eq!(c.status("GET", "/sua-chua", &viewer_tok).await.0, 200);
    assert_eq!(c.status("GET", "/dashboard", &viewer_tok).await.0, 200, "app Bảo trì không bị ảnh hưởng");
    apps::set_feature_enabled(&pool, admin_id, "suachua.report", true).await.unwrap();
    assert_eq!(c.status("POST", "/sua-chua/anh", &viewer_tok).await.0, 200);

    // 2. Tắt "Bảo trì": chỉ đúng app này bị chặn, trừ quản trị viên (vẫn xem được)
    apps::set_enabled(&pool, admin_id, "maintenance", false).await.unwrap();
    for p in ["/dashboard", "/equipment/A1"] {
        assert_eq!(c.status("GET", p, &admin_tok).await.0, 200, "admin vẫn xem được {p}");
    }
    assert_eq!(c.status("POST", "/api/maintenance/list_equipment123", &admin_tok).await.0, 200);
    for tok in [&editor_tok, &viewer_tok] {
        let (s, loc) = c.status("GET", "/dashboard", tok).await;
        assert_eq!((s, loc.as_str()), (303, "/apps?app=maintenance&why=off"));
        assert_eq!(c.status("GET", "/equipment/A1", tok).await.0, 303);
        assert_eq!(c.status("POST", "/api/maintenance/list_equipment123", tok).await.0, 403);
    }
    // ...còn mọi thứ khác vẫn chạy bình thường
    for tok in [&admin_tok, &editor_tok, &viewer_tok] {
        for p in ["/", "/settings", "/events"] {
            assert_eq!(c.status("GET", p, tok).await.0, 200, "{p}");
        }
        for p in ["/api/events/load_week123", "/api/GetCurrentUser123"] {
            assert_eq!(c.status("POST", p, tok).await.0, 200, "{p}");
        }
    }
    let map = apps::settings(&pool).await.unwrap();
    assert!(!map["maintenance"].enabled);
    assert!(map["events"].enabled && map["mail"].enabled, "app khác không được đổi");

    // 3. Bật lại: vào được ngay (cache đã được xóa)
    apps::set_enabled(&pool, admin_id, "maintenance", true).await.unwrap();
    assert_eq!(c.status("GET", "/dashboard", &viewer_tok).await.0, 200);

    // 4. App "Quét mail" không còn ô nào trong Cài đặt ứng dụng (TASK-150/151): giá trị lưu trong database bị bỏ qua, luôn
    //    theo mặc định của code (chỉ ADMIN) để không ai bị khoá bởi giá trị không chỉnh được. Dòng vẫn được ghi (nhật ký).
    apps::set_roles(&pool, admin_id, "mail", &["EDITOR".to_string()]).await.unwrap();
    assert_eq!(c.status("GET", "/events/admin", &viewer_tok).await.0, 303);
    assert_eq!(c.status("GET", "/events/admin", &editor_tok).await.0, 303, "mail: giá trị lưu bị bỏ qua");
    assert_eq!(c.status("GET", "/events/admin", &admin_tok).await.0, 200);
    assert_eq!(c.status("GET", "/events", &viewer_tok).await.0, 200, "app Lịch tiệc không bị ảnh hưởng");

    // 5. Dữ liệu sai bị từ chối, không ghi gì
    assert!(apps::set_roles(&pool, admin_id, "mail", &["ROOT".to_string()]).await.is_err());
    assert!(apps::set_enabled(&pool, admin_id, "khong_co", false).await.is_err());

    // 6. Nhật ký: mỗi thay đổi thật có một dòng, đặt lại đúng giá trị cũ không ghi thêm
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(before, 7, "tắt/bật Thêm file, tắt/bật Báo sửa, tắt, bật, đổi quyền");
    apps::set_enabled(&pool, admin_id, "maintenance", true).await.unwrap();
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(after, before);

    // 7. Khởi động lại (ensure_defaults) không ghi đè cài đặt đã đổi
    apps::ensure_defaults(&pool).await.unwrap();
    let map = apps::settings(&pool).await.unwrap();
    assert_eq!(map["mail"].allowed_roles, vec!["ADMIN".to_string()], "mail: luôn theo mặc định của code");
    let stored: Vec<String> = sqlx::query_scalar("SELECT unnest(allowed_roles) FROM app_settings WHERE app_key = 'mail'")
        .fetch_all(&pool).await.unwrap();
    assert_eq!(stored, vec!["EDITOR".to_string()], "giá trị đã lưu vẫn còn trong database (chỉ bị bỏ qua khi xét quyền)");

    // 8. Công tắc theo tính năng
    let fmap = apps::feature_settings(&pool).await.unwrap();
    assert_eq!(fmap.len(), maintenance_dashboard::apps::FEATURES.len());
    assert!(fmap.values().all(|f| f.enabled));
    assert_eq!(fmap["maintenance.history_add"].allowed_roles, vec!["ADMIN".to_string(), "EDITOR".to_string(), "VIEWER".to_string()]);
    assert_eq!(fmap["maintenance.sheet_sync"].allowed_roles, vec!["ADMIN".to_string()]);
    assert_eq!(fmap["maintenance.overview"].allowed_roles.len(), 3);

    // 8a. Tắt "Danh sách thiết bị": chỉ đúng tính năng này bị chặn, trừ quản trị viên
    let audit_before: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app'")
        .fetch_one(&pool).await.unwrap();
    apps::set_feature_enabled(&pool, admin_id, "maintenance.equipment_view", false).await.unwrap();
    assert_eq!(c.status("GET", "/equipment", &admin_tok).await.0, 200, "admin vẫn xem được");
    assert_eq!(c.status("POST", "/api/maintenance/list_equipment123", &admin_tok).await.0, 200);
    for tok in [&admin_tok, &editor_tok, &viewer_tok] {
        if tok == &admin_tok {
            assert_eq!(c.status("GET", "/dashboard", tok).await.0, 200);
            continue;
        }
        let (s, loc) = c.status("GET", "/equipment", tok).await;
        assert_eq!((s, loc.as_str()), (303, "/apps?app=maintenance&why=off&feature=maintenance.equipment_view"));
        // TASK-151: trang chi tiết là tính năng riêng, không bị chặn theo Danh sách thiết bị
        assert_eq!(c.status("GET", "/equipment/A1", tok).await.0, 200);
        assert_eq!(c.status("POST", "/api/maintenance/list_equipment123", tok).await.0, 403);
        // các tính năng khác của cùng app và các app khác vẫn chạy
        assert_eq!(c.status("GET", "/dashboard", tok).await.0, 200);
        assert_eq!(c.status("GET", "/import-export", tok).await.0, 200);
        assert_eq!(c.status("GET", "/events", tok).await.0, 200);
        assert_eq!(c.status("POST", "/api/events/load_week123", tok).await.0, 200);
    }
    assert_eq!(c.status("POST", "/api/maintenance/add_history_entry123", &editor_tok).await.0, 200);
    apps::set_feature_enabled(&pool, admin_id, "maintenance.equipment_view", true).await.unwrap();
    assert_eq!(c.status("GET", "/equipment/A1", &viewer_tok).await.0, 200);

    // 8b. Đổi vai trò: bỏ EDITOR khỏi "Ghi nhận thực hiện" thì chỉ quản trị viên còn dùng được
    apps::set_feature_roles(&pool, admin_id, "maintenance.history_add", &[]).await.unwrap();
    assert_eq!(c.status("POST", "/api/maintenance/add_history_entry123", &editor_tok).await.0, 403);
    assert_eq!(c.status("POST", "/api/maintenance/add_history_entry123", &admin_tok).await.0, 200);
    apps::set_feature_roles(&pool, admin_id, "maintenance.history_add", &["EDITOR".to_string()]).await.unwrap();
    assert_eq!(c.status("POST", "/api/maintenance/add_history_entry123", &editor_tok).await.0, 200);

    // 8c. Không mở rộng quyền vượt mức code cho phép: VIEWER bị bỏ khỏi tính năng EDITOR trở lên (Xóa lần bảo trì)
    apps::set_feature_roles(&pool, admin_id, "maintenance.history_delete", &["EDITOR".to_string(), "VIEWER".to_string()])
        .await
        .unwrap();
    let fmap = apps::feature_settings(&pool).await.unwrap();
    assert_eq!(fmap["maintenance.history_delete"].allowed_roles, vec!["EDITOR".to_string()]);
    assert_eq!(c.status("POST", "/api/maintenance/add_history_entry123", &viewer_tok).await.0, 403);
    // Đồng bộ Google Sheet chỉ dành cho quản trị viên: thử cấp cho EDITOR thì bị bỏ, EDITOR vẫn không mở được
    apps::set_feature_roles(&pool, admin_id, "maintenance.sheet_sync", &["EDITOR".to_string()]).await.unwrap();
    assert_eq!(c.status("POST", "/api/maintenance/preview_sheet_sync123", &editor_tok).await.0, 403);
    assert_eq!(c.status("POST", "/api/maintenance/preview_sheet_sync123", &admin_tok).await.0, 200);

    // 8d. Trang chi tiết và màn hình sân khấu là hai tính năng riêng
    apps::set_feature_enabled(&pool, admin_id, "events.stage", false).await.unwrap();
    assert_eq!(c.status("GET", "/events/7/stage", &viewer_tok).await.0, 303);
    assert_eq!(c.status("GET", "/events/7", &viewer_tok).await.0, 200);
    assert_eq!(c.status("GET", "/events", &viewer_tok).await.0, 200);
    apps::set_feature_enabled(&pool, admin_id, "events.stage", true).await.unwrap();

    // 8e. Tắt cả app thắng tính năng: chuyển hướng ở mức app, không nêu tính năng. Admin vẫn vào được
    apps::set_enabled(&pool, admin_id, "events", false).await.unwrap();
    let (s, loc) = c.status("GET", "/events/7/stage", &editor_tok).await;
    assert_eq!((s, loc.as_str()), (303, "/apps?app=events&why=off"));
    assert_eq!(c.status("GET", "/events/7/stage", &admin_tok).await.0, 200);
    apps::set_enabled(&pool, admin_id, "events", true).await.unwrap();

    // 8f. Dữ liệu sai bị từ chối
    assert!(apps::set_feature_enabled(&pool, admin_id, "khong.co", false).await.is_err());
    assert!(apps::set_feature_roles(&pool, admin_id, "events.week", &["ROOT".to_string()]).await.is_err());

    // 8g. Nhật ký: đúng số thay đổi thật; đặt lại đúng giá trị cũ không ghi thêm
    let audit_after: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app'")
        .fetch_one(&pool).await.unwrap();
    // tắt+bật equipment_view (2), history_add: []→(đổi)→[EDITOR] = 2, history_delete: [EDITOR,VIEWER] lọc còn [EDITOR] = 1,
    // sheet_sync (1), events.stage tắt+bật (2), app events tắt+bật (2)
    assert_eq!(audit_after - audit_before, 2 + 2 + 1 + 1 + 2 + 2);
    apps::set_feature_enabled(&pool, admin_id, "events.stage", true).await.unwrap();
    let audit_same: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app'")
        .fetch_one(&pool).await.unwrap();
    assert_eq!(audit_same, audit_after);

    // 8h. Khởi động lại không ghi đè cài đặt tính năng đã đổi
    apps::ensure_defaults(&pool).await.unwrap();
    let fmap = apps::feature_settings(&pool).await.unwrap();
    assert!(fmap["maintenance.sheet_sync"].allowed_roles.is_empty(), "vai trò thấp hơn mức tối thiểu đã bị bỏ");
    assert_eq!(fmap["maintenance.history_add"].allowed_roles, vec!["EDITOR".to_string()]);
}
