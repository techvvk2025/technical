//! Giới hạn tính năng theo bộ phận và ngoại lệ theo người, qua lớp chặn thật trên máy chủ HTTP thật + PostgreSQL thật.
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. TỰ XÓA và tạo lại schema `public`: chỉ trỏ vào database thử.
#![cfg(feature = "ssr")]

use axum::routing::{get, post};
use axum::{middleware, Router};
use maintenance_dashboard::server::apps::{self, guard};
use maintenance_dashboard::server::auth::departments::{self as dept, DeptInput};
use maintenance_dashboard::server::auth::http::COOKIE_NAME;
use maintenance_dashboard::server::auth::session;
use maintenance_dashboard::server::{db, feature_scope};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn user(pool: &PgPool, name: &str, role: &str) -> (Uuid, String) {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id")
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
    async fn status(&self, method: &str, path: &str, token: &str) -> u16 {
        let url = format!("{}{}", self.base, path);
        let req = if method == "POST" { self.http.post(url) } else { self.http.get(url) };
        req.header("cookie", format!("{COOKIE_NAME}={token}")).send().await.unwrap().status().as_u16()
    }
}

fn input(name: &str, code: &str) -> DeptInput {
    DeptInput { name: name.into(), code: code.into(), description: String::new(), color: "#38bdf8".into() }
}

#[tokio::test]
async fn departments_and_exceptions_are_enforced_on_the_server() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    db::init_pool(pool.clone());
    apps::ensure_defaults(&pool).await.unwrap();

    let (boss, boss_tok) = user(&pool, "boss", "ADMIN").await;
    let (kt_user, kt_tok) = user(&pool, "nv_kt", "EDITOR").await;
    let (bep_user, bep_tok) = user(&pool, "nv_bep", "EDITOR").await;
    let (free_user, free_tok) = user(&pool, "chua_phan", "EDITOR").await;
    let (viewer_user, viewer_tok) = user(&pool, "nguoi_xem", "VIEWER").await;

    let (kt, _) = dept::create(&pool, boss, input("Kỹ thuật", "KT")).await.unwrap();
    let (bep, _) = dept::create(&pool, boss, input("Bếp", "BEP")).await.unwrap();
    dept::set_user_department(&pool, boss, kt_user, Some(kt), false).await.unwrap();
    dept::set_user_department(&pool, boss, bep_user, Some(bep), false).await.unwrap();
    dept::set_user_department(&pool, boss, viewer_user, Some(bep), false).await.unwrap();

    let ok = || async { "ok" };
    let router = Router::new()
        .route("/maintenance/repairs", get(ok))
        .route("/api/maintenance/list_repairs123", post(ok))
        .route("/maintenance/annual", get(ok))
        .route("/dashboard", get(ok))
        .layer(middleware::from_fn(guard));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let c = Client { http: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap(), base: format!("http://{addr}") };
    let page = "/maintenance/repairs";
    let api = "/api/maintenance/list_repairs123";

    // 0. Chưa giới hạn bộ phận: mọi người đúng vai trò đều vào được
    for t in [&boss_tok, &kt_tok, &bep_tok, &free_tok, &viewer_tok] {
        assert_eq!(c.status("GET", page, t).await, 200);
    }

    // 1. Chỉ Kỹ thuật: Bếp và người chưa có bộ phận bị chặn cả trang lẫn hàm server (QT15); Admin vẫn vào
    feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", Some(vec![kt])).await.unwrap();
    assert_eq!(c.status("GET", page, &kt_tok).await, 200);
    assert_eq!(c.status("POST", api, &kt_tok).await, 200);
    assert_eq!(c.status("GET", page, &bep_tok).await, 303, "bộ phận Bếp không được vào trang");
    assert_eq!(c.status("POST", api, &bep_tok).await, 403, "hàm server cũng phải chặn, không chỉ ẩn menu");
    assert_eq!(c.status("GET", page, &viewer_tok).await, 303);
    assert_eq!(c.status("GET", page, &free_tok).await, 303, "chưa có bộ phận: bị chặn khi tính năng giới hạn bộ phận");
    assert_eq!(c.status("POST", api, &free_tok).await, 403, "hàm server cũng chặn người chưa có bộ phận");
    assert_eq!(c.status("GET", page, &boss_tok).await, 200, "Admin luôn vào được");
    // Chức năng khác không bị ảnh hưởng
    assert_eq!(c.status("GET", "/maintenance/annual", &bep_tok).await, 200);

    // 2. Ngoại lệ "luôn hiện" cho người Bếp; "luôn ẩn" cho người Kỹ thuật; phải có lý do
    assert!(feature_scope::set_override(&pool, boss, "maintenance.repairs", bep_user, Some("SHOW"), "  ").await.is_err(), "thiếu lý do phải bị từ chối");
    feature_scope::set_override(&pool, boss, "maintenance.repairs", bep_user, Some("SHOW"), "Hỗ trợ sửa chữa tháng 12").await.unwrap();
    feature_scope::set_override(&pool, boss, "maintenance.repairs", kt_user, Some("HIDE"), "Tạm dừng quyền").await.unwrap();
    assert_eq!(c.status("GET", page, &bep_tok).await, 200);
    assert_eq!(c.status("POST", api, &bep_tok).await, 200);
    assert_eq!(c.status("GET", page, &kt_tok).await, 303, "luôn ẩn thắng cả bộ phận được phép");
    assert_eq!(c.status("POST", api, &kt_tok).await, 403);
    assert_eq!(c.status("GET", page, &viewer_tok).await, 303, "ngoại lệ chỉ áp cho đúng một người");

    // 2b. Người chưa có bộ phận: "luôn hiện" cứu được, gỡ thì bị chặn lại
    feature_scope::set_override(&pool, boss, "maintenance.repairs", free_user, Some("SHOW"), "Chưa phân bộ phận").await.unwrap();
    assert_eq!(c.status("GET", page, &free_tok).await, 200);
    assert_eq!(c.status("POST", api, &free_tok).await, 200);
    assert!(feature_scope::features_of_user(&pool, free_user).await.unwrap().unwrap().contains(&"maintenance.repairs".to_string()));
    feature_scope::set_override(&pool, boss, "maintenance.repairs", free_user, None, "").await.unwrap();
    assert_eq!(c.status("GET", page, &free_tok).await, 303);
    assert!(!feature_scope::features_of_user(&pool, free_user).await.unwrap().unwrap().contains(&"maintenance.repairs".to_string()), "xem thử như: người chưa có bộ phận không có tính năng đang giới hạn");

    // 3. Xem thử như: cùng một luật với lớp chặn
    let bep_features = feature_scope::features_of_user(&pool, bep_user).await.unwrap().unwrap();
    assert!(bep_features.contains(&"maintenance.repairs".to_string()));
    let kt_features = feature_scope::features_of_user(&pool, kt_user).await.unwrap().unwrap();
    assert!(!kt_features.contains(&"maintenance.repairs".to_string()));
    assert!(kt_features.contains(&"maintenance.annual_view".to_string()));
    let viewer_features = feature_scope::features_of_user(&pool, viewer_user).await.unwrap().unwrap();
    assert!(!viewer_features.contains(&"maintenance.repairs".to_string()));
    assert!(feature_scope::features_of_user(&pool, Uuid::nil()).await.unwrap().is_none());

    // 4. Ràng buộc của ngoại lệ
    let e = feature_scope::set_override(&pool, boss, "maintenance.repairs", boss, Some("HIDE"), "thử").await.unwrap_err().to_string();
    assert!(e.contains("Admin"), "không đặt ngoại lệ cho Admin: {e}");
    let e = feature_scope::set_override(&pool, boss, "maintenance.sheet_sync", viewer_user, Some("SHOW"), "thử").await.unwrap_err().to_string();
    assert!(e.contains("Admin") || e.contains("vai trò"), "luôn hiện không vượt quyền tối thiểu trong code: {e}");
    assert!(feature_scope::set_override(&pool, boss, "khong.co", viewer_user, Some("HIDE"), "x").await.is_err());
    assert!(feature_scope::set_override(&pool, boss, "maintenance.repairs", viewer_user, Some("XYZ"), "x").await.is_err());
    assert!(feature_scope::set_override(&pool, boss, "maintenance.repairs", viewer_user, Some("HIDE"), &"a".repeat(201)).await.is_err());
    let rows = feature_scope::list_overrides(&pool).await.unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|r| r.username == "nv_bep" && r.mode == "SHOW" && r.reason.contains("tháng 12")));

    // 5. Gỡ ngoại lệ: về lại theo bộ phận
    feature_scope::set_override(&pool, boss, "maintenance.repairs", bep_user, None, "").await.unwrap();
    feature_scope::set_override(&pool, boss, "maintenance.repairs", kt_user, None, "").await.unwrap();
    assert_eq!(c.status("GET", page, &bep_tok).await, 303);
    assert_eq!(c.status("GET", page, &kt_tok).await, 200);
    assert!(feature_scope::list_overrides(&pool).await.unwrap().is_empty());

    // 6. Đổi bộ phận của một người có hiệu lực ngay (xóa cache phiên)
    dept::set_user_department(&pool, boss, bep_user, Some(kt), false).await.unwrap();
    assert_eq!(c.status("GET", page, &bep_tok).await, 200, "chuyển sang Kỹ thuật thì vào được ngay");
    dept::set_user_department(&pool, boss, bep_user, Some(bep), false).await.unwrap();
    assert_eq!(c.status("GET", page, &bep_tok).await, 303);

    // 7. Chọn đủ mọi bộ phận = không giới hạn, bộ phận tạo sau cũng được dùng
    feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", Some(vec![kt, bep])).await.unwrap();
    let stored: Option<Vec<Uuid>> = sqlx::query_scalar("SELECT allowed_departments FROM feature_settings WHERE feature_key = 'maintenance.repairs'").fetch_one(&pool).await.unwrap();
    assert!(stored.is_none(), "đủ mọi bộ phận phải lưu là không giới hạn");
    let (ke_toan, _) = dept::create(&pool, boss, input("Kế toán", "KETOAN")).await.unwrap();
    let (acc_user, acc_tok) = user(&pool, "nv_ketoan", "EDITOR").await;
    dept::set_user_department(&pool, boss, acc_user, Some(ke_toan), false).await.unwrap();
    assert_eq!(c.status("GET", page, &acc_tok).await, 200, "bộ phận mới theo mặc định được dùng");

    // 8. Danh sách rỗng: không bộ phận nào; mã bộ phận lạ bị từ chối
    feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", Some(vec![])).await.unwrap();
    assert_eq!(c.status("GET", page, &kt_tok).await, 303);
    assert_eq!(c.status("GET", page, &free_tok).await, 303, "danh sách rỗng: người chưa có bộ phận cũng bị chặn");
    assert!(feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", Some(vec![Uuid::max()])).await.is_err());
    assert!(feature_scope::set_feature_departments(&pool, boss, "khong.co", None).await.is_err());

    // 9. Xóa bộ phận đang nằm trong danh sách: id bị gỡ khỏi danh sách
    dept::set_user_department(&pool, boss, acc_user, None, false).await.unwrap();
    feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", Some(vec![ke_toan])).await.unwrap();
    dept::delete(&pool, boss, ke_toan).await.unwrap();
    let stored: Option<Vec<Uuid>> = sqlx::query_scalar("SELECT allowed_departments FROM feature_settings WHERE feature_key = 'maintenance.repairs'").fetch_one(&pool).await.unwrap();
    assert_eq!(stored, Some(vec![]), "id bộ phận đã xóa phải bị gỡ khỏi danh sách");
    assert_eq!(c.status("GET", page, &kt_tok).await, 303);

    // 10. Công tắc TẮT vẫn thắng ngoại lệ "luôn hiện"
    feature_scope::set_feature_departments(&pool, boss, "maintenance.repairs", None).await.unwrap();
    feature_scope::set_override(&pool, boss, "maintenance.repairs", viewer_user, Some("SHOW"), "thử").await.unwrap();
    assert_eq!(c.status("GET", page, &viewer_tok).await, 200);
    apps::set_feature_enabled(&pool, boss, "maintenance.repairs", false).await.unwrap();
    assert_eq!(c.status("GET", page, &viewer_tok).await, 303, "tính năng đang tắt thì ngoại lệ không mở được");
    assert_eq!(c.status("GET", page, &boss_tok).await, 200);
    apps::set_feature_enabled(&pool, boss, "maintenance.repairs", true).await.unwrap();

    // 11. Nhật ký thay đổi có ghi các thao tác
    let logged: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'app' AND (summary LIKE 'Ngoại lệ%' OR summary LIKE 'Gỡ ngoại lệ%' OR summary LIKE 'Đổi bộ phận được dùng%')").fetch_one(&pool).await.unwrap();
    assert!(logged >= 8, "chỉ ghi được {logged} dòng nhật ký");
}
