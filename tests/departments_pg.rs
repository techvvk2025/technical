//! Bộ phận và trưởng bộ phận với PostgreSQL thật. Bỏ qua (pass) khi không có TEST_DATABASE_URL.
//! Test này TỰ XÓA và tạo lại schema `public` của database đó, nên chỉ trỏ vào database thử.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::auth::departments::{self as dept, DeptInput};
use maintenance_dashboard::server::auth::admin;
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

fn input(name: &str, code: &str) -> DeptInput {
    DeptInput { name: name.into(), code: code.into(), description: String::new(), color: "#38bdf8".into() }
}

fn err<T: std::fmt::Debug>(r: Result<T, impl std::fmt::Display>) -> String {
    match r {
        Ok(v) => panic!("lẽ ra bị từ chối nhưng thành công: {v:?}"),
        Err(e) => e.to_string(),
    }
}

async fn dept_of(pool: &PgPool, id: Uuid) -> (Option<Uuid>, bool) {
    sqlx::query_as("SELECT department_id, is_department_head FROM users WHERE id = $1").bind(id).fetch_one(pool).await.unwrap()
}

async fn dept_id(pool: &PgPool, code: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM departments WHERE code = $1").bind(code).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn departments_and_heads() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    db::init_pool(pool.clone());

    let boss = user(&pool, "boss", "ADMIN").await;
    let head1 = user(&pool, "truong1", "EDITOR").await;
    let head2 = user(&pool, "truong2", "EDITOR").await;
    let member = user(&pool, "thanhvien", "VIEWER").await;
    let free1 = user(&pool, "chua_phan1", "VIEWER").await;
    let free2 = user(&pool, "chua_phan2", "EDITOR").await;
    let other_head = user(&pool, "truong_bep", "EDITOR").await;
    let stranger = user(&pool, "nguoi_la", "EDITOR").await; // EDITOR nhưng không phải trưởng
    let admin2 = user(&pool, "admin_phu", "ADMIN").await;

    // --- Tạo / trùng / dữ liệu sai
    dept::create(&pool, boss, input("Kỹ thuật", "kt")).await.unwrap();
    dept::create(&pool, boss, input("Bếp", "BEP")).await.unwrap();
    assert!(err(dept::create(&pool, boss, input("kỹ thuật", "KT2")).await).contains("đã có"), "tên trùng (không phân biệt hoa thường)");
    assert!(err(dept::create(&pool, boss, input("Khác", "kt")).await).contains("đã có"), "mã trùng");
    assert!(err(dept::create(&pool, boss, input("", "X")).await).contains("Tên"));
    let kt = dept_id(&pool, "KT").await;
    let bep = dept_id(&pool, "BEP").await;

    // --- Admin xếp người; trưởng phải từ Người quản trị trở lên; nhiều trưởng
    dept::set_user_department(&pool, boss, head1, Some(kt), true).await.unwrap();
    dept::set_user_department(&pool, boss, head2, Some(kt), true).await.unwrap();
    dept::set_user_department(&pool, boss, member, Some(kt), false).await.unwrap();
    assert!(err(dept::set_user_department(&pool, boss, free1, Some(kt), true).await).contains("Người quản trị"), "VIEWER không làm trưởng");
    assert_eq!(dept_of(&pool, free1).await, (None, false));
    dept::set_user_department(&pool, boss, other_head, Some(bep), true).await.unwrap();
    // bỏ bộ phận thì mất cờ trưởng; cơ sở dữ liệu không cho trưởng không có bộ phận
    dept::set_user_department(&pool, boss, head2, None, true).await.unwrap();
    assert_eq!(dept_of(&pool, head2).await, (None, false));
    assert!(sqlx::query("UPDATE users SET is_department_head = TRUE WHERE id = $1").bind(head2).execute(&pool).await.is_err(), "ràng buộc: trưởng phải có bộ phận");
    assert!(sqlx::query("UPDATE users SET is_department_head = TRUE WHERE id = $1").bind(member).execute(&pool).await.is_err(), "ràng buộc: trưởng phải từ EDITOR");
    dept::set_user_department(&pool, boss, head2, Some(kt), true).await.unwrap();
    let list = dept::list(&pool).await.unwrap();
    let k = list.iter().find(|d| d.code == "KT").unwrap();
    assert_eq!((k.members, k.heads.len()), (3, 2));

    // --- Xóa bộ phận chỉ khi không còn thành viên
    assert!(err(dept::delete(&pool, boss, kt).await).contains("thành viên"));
    assert!(sqlx::query("DELETE FROM departments WHERE id = $1").bind(kt).execute(&pool).await.is_err(), "khóa ngoại RESTRICT chặn ở cơ sở dữ liệu");

    // --- Trưởng bộ phận: thêm người CHƯA có bộ phận
    dept::head_add_member(&pool, head1, free1).await.unwrap();
    assert_eq!(dept_of(&pool, free1).await, (Some(kt), false));
    // không kéo người đang ở bộ phận khác
    assert!(err(dept::head_add_member(&pool, head1, other_head).await).contains("đã thuộc"));
    assert_eq!(dept_of(&pool, other_head).await, (Some(bep), true));
    // người không phải trưởng không thêm được, kể cả là EDITOR
    assert!(err(dept::head_add_member(&pool, stranger, free2).await).contains("không phải trưởng"));
    assert_eq!(dept_of(&pool, free2).await, (None, false));
    // trưởng không thêm người bị khóa
    let locked = user(&pool, "bi_khoa", "VIEWER").await;
    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1").bind(locked).execute(&pool).await.unwrap();
    assert!(err(dept::head_add_member(&pool, head1, locked).await).contains("khóa"));

    // --- Trưởng bộ phận: gỡ thành viên của mình, không gỡ trưởng, không gỡ người ở bộ phận khác, không tự gỡ
    dept::head_remove_member(&pool, head1, free1).await.unwrap();
    assert_eq!(dept_of(&pool, free1).await, (None, false));
    assert!(err(dept::head_remove_member(&pool, head1, other_head).await).contains("không thuộc"));
    assert!(err(dept::head_remove_member(&pool, head1, head2).await).contains("trưởng bộ phận"));
    assert!(err(dept::head_remove_member(&pool, head1, head1).await).contains("không tự gỡ"));
    assert!(err(dept::head_remove_member(&pool, stranger, member).await).contains("không phải trưởng"));
    assert_eq!(dept_of(&pool, member).await, (Some(kt), false));

    // --- Trưởng không đổi được vai trò hay tạo tài khoản: các hàm đó chỉ nhận Admin (security_audit canh); ở đây kiểm danh sách
    let candidates = dept::candidates(&pool, head1).await.unwrap();
    assert!(candidates.iter().all(|c| c.username != "truong_bep" && c.username != "thanhvien"), "chỉ người chưa có bộ phận");
    assert!(candidates.iter().any(|c| c.username == "chua_phan2"));
    assert!(dept::candidates(&pool, stranger).await.unwrap().is_empty(), "không phải trưởng thì không xem được danh sách");
    assert!(candidates.iter().all(|c| c.username != "admin_phu"), "Admin không nằm trong danh sách trưởng bộ phận thêm");
    assert!(err(dept::head_add_member(&pool, head1, admin2).await).contains("Admin"), "trưởng không thêm được Admin");
    assert_eq!(dept_of(&pool, admin2).await, (None, false));
    let mine = dept::mine(&pool, head1).await.unwrap().unwrap();
    assert!(mine.is_head && mine.members.len() >= 3);
    let mine_member = dept::mine(&pool, member).await.unwrap().unwrap();
    assert!(!mine_member.is_head && mine_member.members.is_empty(), "thành viên thường không thấy danh sách người khác");
    assert!(dept::mine(&pool, stranger).await.unwrap().is_none());

    // --- Bộ phận ngừng: không nhận người mới, thành viên giữ nguyên
    dept::set_active(&pool, boss, kt, false).await.unwrap();
    assert!(err(dept::head_add_member(&pool, head1, free2).await).contains("ngừng"));
    assert!(err(dept::set_user_department(&pool, boss, free2, Some(kt), false).await).contains("ngừng"));
    assert_eq!(dept_of(&pool, member).await, (Some(kt), false));
    dept::set_active(&pool, boss, kt, true).await.unwrap();
    dept::head_add_member(&pool, head1, free2).await.unwrap();

    // --- Hạ trưởng xuống Người theo dõi thì tự mất cờ trưởng (không vỡ ràng buộc)
    admin::update(&pool, boss, head2, "truong2", "VIEWER").await.unwrap();
    assert_eq!(dept_of(&pool, head2).await, (Some(kt), false));

    // --- Khóa tài khoản trưởng: mất quyền ngay (đọc cơ sở dữ liệu, không dựa phiên)
    sqlx::query("UPDATE users SET is_active = FALSE WHERE id = $1").bind(head1).execute(&pool).await.unwrap();
    assert!(err(dept::head_add_member(&pool, head1, free1).await).contains("không phải trưởng"));
    sqlx::query("UPDATE users SET is_active = TRUE WHERE id = $1").bind(head1).execute(&pool).await.unwrap();

    // --- Xóa bộ phận rỗng; nhật ký ghi từng thay đổi
    dept::create(&pool, boss, input("Kho", "KHO")).await.unwrap();
    let kho = dept_id(&pool, "KHO").await;
    dept::delete(&pool, boss, kho).await.unwrap();
    assert!(dept::list(&pool).await.unwrap().iter().all(|d| d.code != "KHO"));
    let logs: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type IN ('department') OR summary LIKE '%bộ phận%'").fetch_one(&pool).await.unwrap();
    assert!(logs >= 10, "mỗi thay đổi đều có nhật ký, thấy {logs}");

    // --- Người chưa có bộ phận giữ nguyên: không bị ảnh hưởng
    assert_eq!(dept_of(&pool, stranger).await, (None, false));
}
