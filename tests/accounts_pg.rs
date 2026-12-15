//! Xóa tài khoản với PostgreSQL thật. Bỏ qua (pass) khi không có TEST_DATABASE_URL.
//! Test này TỰ XÓA và tạo lại schema `public` của database đó, nên chỉ trỏ vào database thử.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::auth::{admin, session};
use maintenance_dashboard::server::db;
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

/// True while the account is live (not soft-deleted).
async fn exists(pool: &PgPool, id: Uuid) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND deleted_at IS NULL)").bind(id).fetch_one(pool).await.unwrap()
}

fn msg(r: Result<String, impl std::fmt::Display>) -> String {
    match r {
        Ok(u) => panic!("lẽ ra bị từ chối nhưng đã xóa {u}"),
        Err(e) => e.to_string(),
    }
}

#[tokio::test]
async fn delete_account_rules() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    db::init_pool(pool.clone());

    let admin1 = user(&pool, "admin1", "ADMIN").await;
    let admin2 = user(&pool, "admin2", "ADMIN").await;
    let fresh = user(&pool, "moi01", "VIEWER").await;
    let busy = user(&pool, "da_lam_viec", "EDITOR").await;
    let exporter = user(&pool, "da_tai_file", "VIEWER").await;
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary) VALUES ($1, 'equipment', 'CREATE', 'thử')")
        .bind(busy)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO export_logs (user_id, dataset, format, row_count) VALUES ($1, 'equipment', 'csv', 1)")
        .bind(exporter)
        .execute(&pool)
        .await
        .unwrap();
    session::create(&pool, fresh).await.unwrap();

    // Tự xóa mình
    assert!(msg(admin::delete(&pool, admin1, admin1, "admin1").await).contains("tự xóa"));
    // Gõ sai tên xác nhận: không xóa gì
    assert!(msg(admin::delete(&pool, admin1, fresh, "moi0").await).contains("không khớp"));
    assert!(exists(&pool, fresh).await);
    // Admin cuối cùng: khóa admin2, rồi admin1 xóa admin2 không phải "cuối cùng" nhưng xóa admin1 bởi admin2 (đã khóa) là
    // đường vòng không có thật; kiểm tra bằng cách để admin1 là Admin hoạt động duy nhất rồi xóa admin2 (bị khóa) được,
    // còn xóa Admin hoạt động duy nhất thì bị chặn.
    admin::set_active(&pool, admin1, admin2, false).await.unwrap();
    let editor_actor = user(&pool, "editor_actor", "EDITOR").await;
    assert!(msg(admin::delete(&pool, editor_actor, admin1, "admin1").await).contains("ít nhất một"));
    assert!(exists(&pool, admin1).await);

    // Tài khoản đã có lịch sử (TASK-152): vẫn xóa được (xóa mềm); dòng users và khóa ngoại của lịch sử được giữ
    for (id, name) in [(busy, "da_lam_viec"), (exporter, "da_tai_file")] {
        assert_eq!(admin::delete(&pool, admin1, id, name).await.unwrap(), name);
        assert!(!exists(&pool, id).await);
        let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE id = $1 AND NOT is_active AND deleted_username = $2")
            .bind(id)
            .bind(name)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(kept, 1);
    }
    let hist: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE user_id = $1").bind(busy).fetch_one(&pool).await.unwrap();
    let exp: i64 = sqlx::query_scalar("SELECT count(*) FROM export_logs WHERE user_id = $1").bind(exporter).fetch_one(&pool).await.unwrap();
    assert_eq!((hist, exp), (1, 1));

    // Tài khoản chưa dùng: xóa được, phiên đi theo, nhật ký ghi ai xóa ai
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE action = 'DELETE'").fetch_one(&pool).await.unwrap();
    assert_eq!(admin::delete(&pool, admin1, fresh, "moi01").await.unwrap(), "moi01");
    assert!(!exists(&pool, fresh).await);
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions WHERE user_id = $1").bind(fresh).fetch_one(&pool).await.unwrap();
    assert_eq!(sessions, 0);
    let (actor, entity, summary): (Option<Uuid>, Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT user_id, entity_id, summary FROM maintenance_history WHERE action = 'DELETE' ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((actor, entity), (Some(admin1), Some(fresh)));
    assert!(summary.unwrap().contains("moi01"));
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE action = 'DELETE'").fetch_one(&pool).await.unwrap();
    assert_eq!(after, before + 1);
    // Xóa lần nữa (kể cả tài khoản đã xóa mềm): không còn tài khoản
    assert!(msg(admin::delete(&pool, admin1, fresh, "moi01").await).contains("Không tìm thấy"));
    assert!(msg(admin::delete(&pool, admin1, busy, "da_lam_viec").await).contains("Không tìm thấy"));
}
