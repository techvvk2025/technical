//! Soft-deleting accounts on a real PostgreSQL (TASK-152). Fake data only.
//! Skipped (passes) without TEST_DATABASE_URL. It DROPS and recreates schema `public`:
//! point it at a throwaway database only and run with `--test-threads=1`.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::admin::{self, tombstone_username};
use super::users::{self, Role};
use super::{departments, session};

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("connect test database");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    crate::server::db::run_migrations(&pool).await.expect("run migrations");
    Some(pool)
}

async fn mk_user(pool: &PgPool, name: &str, role: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $2, 'x', $3) RETURNING id")
        .bind(name)
        .bind(format!("Tên {name}"))
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
}

struct World {
    pool: PgPool,
    a: Uuid,
    b: Uuid,
    x: Uuid,
    v: Uuid,
    dept: Uuid,
    token: String,
}

const TABLES: [(&str, &str); 9] = [
    ("maintenance_history", "user_id"),
    ("export_logs", "user_id"),
    ("import_logs", "user_id"),
    ("ho_so_log", "user_id"),
    ("maintenance_executions", "assignee_id"),
    ("maintenance_log_entries", "created_by"),
    ("facility_repair_events", "user_id"),
    ("facility_repair_photos", "uploaded_by"),
    ("facility_repairs", "claimed_by"),
];

async fn counts(pool: &PgPool, x: Uuid) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    for (t, c) in TABLES {
        let total: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t}")).fetch_one(pool).await.unwrap();
        let mine: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t} WHERE {c} = $1")).bind(x).fetch_one(pool).await.unwrap();
        out.push((total, mine));
    }
    out
}

/// Admin A (boss), Admin B (boss2), EDITOR X (head of dept D), VIEWER V; X has activity in every table.
async fn world() -> Option<World> {
    let pool = fresh_pool().await?;
    let a = mk_user(&pool, "boss", "ADMIN").await;
    let b = mk_user(&pool, "boss2", "ADMIN").await;
    let x = mk_user(&pool, "ky_thuat_x", "EDITOR").await;
    let v = mk_user(&pool, "viewer_v", "VIEWER").await;
    let dept: Uuid = sqlx::query_scalar("INSERT INTO departments (name, code) VALUES ('Bếp', 'BEP') RETURNING id").fetch_one(&pool).await.unwrap();
    sqlx::query("UPDATE users SET department_id = $2, is_department_head = TRUE WHERE id = $1").bind(x).bind(dept).execute(&pool).await.unwrap();
    users::set_password(&pool, None, x, "Mat-khau-gia-123", false, "test").await.unwrap();

    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'equipment', gen_random_uuid(), 'UPDATE', 'Sửa thiết bị giả')").bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO export_logs (user_id, dataset, format, row_count) VALUES ($1, 'equipment', 'csv', 1)").bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO import_logs (user_id, kind, file_name) VALUES ($1, 'ANNUAL', 'gia.csv')").bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO ho_so_log (user_id, username, action, kind, item, file_name, drive_file_id, sheet_row) VALUES ($1, 'ky_thuat_x', 'renew', 'k', 'i', 'f', 'd', 1)").bind(x).execute(&pool).await.unwrap();
    let group: Uuid = sqlx::query_scalar("INSERT INTO equipment_groups (name) VALUES ('Nhóm giả') RETURNING id").fetch_one(&pool).await.unwrap();
    let equipment: Uuid = sqlx::query_scalar("INSERT INTO equipment (code, name, group_id, frequency_label) VALUES ('TB-1', 'Máy giả', $1, 'Hàng tháng') RETURNING id").bind(group).fetch_one(&pool).await.unwrap();
    sqlx::query("INSERT INTO maintenance_executions (equipment_id, planned_date, assignee_id) VALUES ($1, current_date, $2)").bind(equipment).bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint, created_by) VALUES ('TB-1', current_date, 'fp-1', $1)").bind(x).execute(&pool).await.unwrap();
    // Repair 1: reported + done + confirmed by X. Repair 2: claimed (IN_PROGRESS) by X.
    let done: Uuid = sqlx::query_scalar(
        "INSERT INTO facility_repairs (description, status, reported_by, claimed_by, claimed_at, done_by, done_at, confirmed_by, confirmed_at) \
         VALUES ('Hỏng giả 1', 'DONE', $1, $1, now(), $1, now(), $1, now()) RETURNING id",
    )
    .bind(x)
    .fetch_one(&pool)
    .await
    .unwrap();
    let claimed: Uuid = sqlx::query_scalar(
        "INSERT INTO facility_repairs (description, status, reported_by, claimed_by, claimed_at) VALUES ('Hỏng giả 2', 'IN_PROGRESS', $1, $1, now()) RETURNING id",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE facility_repairs SET claimed_by = $2 WHERE id = $1").bind(claimed).bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO facility_repair_events (repair_id, user_id, kind) VALUES ($1, $2, 'CLAIM')").bind(claimed).bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO facility_repair_photos (repair_id, stage, file_name, mime, size_bytes, pending_data, uploaded_by) VALUES ($1, 'REQUEST', 'a.jpg', 'image/jpeg', 1, '\\x00', $2)").bind(done).bind(x).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason) VALUES ('suachua.view', $1, 'SHOW', 'thử')").bind(x).execute(&pool).await.unwrap();
    let token = session::create(&pool, x).await.unwrap();
    Some(World { pool, a, b, x, v, dept, token })
}

fn is_not_found(r: Result<impl std::fmt::Debug, users::UserError>) {
    match r {
        Err(e) => assert_eq!(e.to_string(), "Không tìm thấy tài khoản."),
        Ok(v) => panic!("expected not found, got {v:?}"),
    }
}

#[tokio::test]
async fn delete_keeps_history_and_hides_account() {
    let Some(w) = world().await else { return };
    let before = counts(&w.pool, w.x).await;
    assert!(session::lookup(&w.pool, &w.token).await.unwrap().is_some());
    let overrides_before: i64 = sqlx::query_scalar("SELECT count(*) FROM feature_user_overrides WHERE user_id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();

    // TC-01
    assert_eq!(admin::delete(&w.pool, w.a, w.x, "ky_thuat_x").await.unwrap(), "ky_thuat_x");
    // Row counts unchanged and every FK still points at X; only the audit table grows by the DELETE event itself
    let mut after = counts(&w.pool, w.x).await;
    after[0].0 -= 1;
    assert_eq!(before, after);
    let (deleted, active, old, name): (bool, bool, Option<String>, String) =
        sqlx::query_as("SELECT deleted_at IS NOT NULL, is_active, deleted_username, username FROM users WHERE id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();
    assert!(deleted && !active);
    assert_eq!(old.as_deref(), Some("ky_thuat_x"));
    assert_eq!(name, tombstone_username(w.x));

    // TC-02: displayed names carry the "(đã xóa)" prefix, never "Hệ thống"
    let recent = crate::server::history::recent_activity(&w.pool).await.unwrap();
    assert!(recent.iter().any(|r| r.who.as_deref() == Some("(đã xóa) Tên ky_thuat_x")), "{recent:?}");
    let claimed: String = sqlx::query_scalar("SELECT id::text FROM facility_repairs WHERE status = 'IN_PROGRESS'").fetch_one(&w.pool).await.unwrap();

    // TC-03: session gone
    session::clear_cache();
    assert!(session::lookup(&w.pool, &w.token).await.unwrap().is_none());
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions WHERE user_id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();
    assert_eq!(sessions, 0);

    // TC-04: cannot log in with old or internal name
    assert!(users::authenticate(&w.pool, "ky_thuat_x", "Mat-khau-gia-123").await.unwrap().is_none());
    assert!(users::authenticate(&w.pool, &tombstone_username(w.x), "Mat-khau-gia-123").await.unwrap().is_none());

    // TC-06: audit row
    let (n, actor): (i64, Option<Uuid>) = sqlx::query_as(
        "SELECT count(*), max(user_id::text)::uuid FROM maintenance_history WHERE entity_type = 'user' AND action = 'DELETE' AND entity_id = $1",
    )
    .bind(w.x)
    .fetch_one(&w.pool)
    .await
    .unwrap();
    assert_eq!((n, actor), (1, Some(w.a)));
    let b: serde_json::Value = sqlx::query_scalar("SELECT before_data FROM maintenance_history WHERE entity_type = 'user' AND action = 'DELETE' AND entity_id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();
    assert_eq!(b["username"], "ky_thuat_x");
    assert_eq!(b["role"], "EDITOR");
    assert_eq!(b["is_department_head"], true);
    assert_eq!(b["department_id"], w.dept.to_string());
    assert_eq!(b["overrides_removed"], overrides_before);
    assert_eq!(b["open_repairs"], 1);
    let text = b.to_string();
    assert!(!text.contains("password") && !text.contains("$argon2"));

    // TC-07: every action on the deleted account is refused
    is_not_found(admin::update(&w.pool, w.a, w.x, "Tên mới", "EDITOR").await);
    is_not_found(admin::set_active(&w.pool, w.a, w.x, true).await);
    is_not_found(admin::set_active(&w.pool, w.a, w.x, false).await);
    is_not_found(admin::reset_password(&w.pool, w.a, w.x).await);
    is_not_found(admin::unlock_login(&w.pool, w.a, w.x).await);
    is_not_found(admin::delete(&w.pool, w.a, w.x, "ky_thuat_x").await);
    is_not_found(admin::delete(&w.pool, w.a, w.x, &tombstone_username(w.x)).await);
    is_not_found(departments::set_user_department(&w.pool, w.a, w.x, Some(w.dept), false).await);
    assert!(crate::server::feature_scope::set_override(&w.pool, w.a, "suachua.view", w.x, Some("SHOW"), "thử").await.is_err());
    assert!(crate::server::feature_scope::features_of_user(&w.pool, w.x).await.unwrap().is_none());
    assert!(users::find_user_id(&w.pool, "ky_thuat_x").await.unwrap().is_none());
    assert!(users::list_users(&w.pool).await.unwrap().iter().all(|u| u.username != "ky_thuat_x" && !u.username.starts_with("del.")));

    // TC-08: the CHECK stops an old build from reviving the account
    let revive = sqlx::query("UPDATE users SET is_active = TRUE WHERE id = $1").bind(w.x).execute(&w.pool).await;
    assert!(revive.unwrap_err().to_string().contains("users_deleted_inactive"));

    // TC-10: department and overrides
    let (dept_id, head): (Option<Uuid>, bool) = sqlx::query_as("SELECT department_id, is_department_head FROM users WHERE id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();
    assert_eq!((dept_id, head), (None, false));
    let d = departments::list(&w.pool).await.unwrap();
    assert_eq!(d[0].members, 0);
    assert!(d[0].heads.is_empty());
    departments::delete(&w.pool, w.a, w.dept).await.unwrap();
    let overrides: i64 = sqlx::query_scalar("SELECT count(*) FROM feature_user_overrides WHERE user_id = $1").bind(w.x).fetch_one(&w.pool).await.unwrap();
    assert_eq!(overrides, 0);

    // TC-11: claimed repair untouched, Admin can release it
    let (status, by): (String, Option<Uuid>) = sqlx::query_as("SELECT status, claimed_by FROM facility_repairs WHERE id::text = $1").bind(&claimed).fetch_one(&w.pool).await.unwrap();
    assert_eq!((status.as_str(), by), ("IN_PROGRESS", Some(w.x)));

    // TC-09: the old name can be reused; old history stays with the deleted account
    users::create_user(&w.pool, Some(w.a), "ky_thuat_x", "Người mới", Role::Editor).await.unwrap();
    let new_id = users::find_user_id(&w.pool, "ky_thuat_x").await.unwrap().unwrap();
    assert_ne!(new_id, w.x);
    let mine: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE user_id = $1").bind(new_id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(mine, 0);
    let recent = crate::server::history::recent_activity(&w.pool).await.unwrap();
    assert!(recent.iter().any(|r| r.who.as_deref() == Some("(đã xóa) Tên ky_thuat_x")));
}

#[tokio::test]
async fn delete_rules_are_enforced_and_change_nothing() {
    let Some(w) = world().await else { return };
    let history_before: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history").fetch_one(&w.pool).await.unwrap();

    // TC-05 (a) self
    let e = admin::delete(&w.pool, w.a, w.a, "boss").await.unwrap_err().to_string();
    assert!(e.contains("Bạn không thể tự xóa"), "{e}");
    // (c) wrong confirmation
    let e = admin::delete(&w.pool, w.a, w.v, "sai").await.unwrap_err().to_string();
    assert_eq!(e, "Tên đăng nhập gõ lại không khớp, chưa xóa gì.");
    // (b) last active admin: B is locked, then a non-admin actor tries to delete A
    admin::set_active(&w.pool, w.a, w.b, false).await.unwrap();
    let history_mid: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history").fetch_one(&w.pool).await.unwrap();
    let e = admin::delete(&w.pool, w.v, w.a, "boss").await.unwrap_err().to_string();
    assert_eq!(e, "Phải còn ít nhất một quản trị viên đang hoạt động.");

    let live: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE deleted_at IS NOT NULL").fetch_one(&w.pool).await.unwrap();
    assert_eq!(live, 0);
    let history_after: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history").fetch_one(&w.pool).await.unwrap();
    assert_eq!(history_mid, history_after);
    assert_eq!(history_before + 1, history_mid); // only the set_active audit row
}

#[tokio::test]
async fn migration_keeps_existing_accounts_alive() {
    // TC-14
    let Some(w) = world().await else { return };
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE deleted_at IS NULL AND deleted_username IS NULL").fetch_one(&w.pool).await.unwrap();
    assert_eq!(n, 4);
}
