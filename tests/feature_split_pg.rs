//! TASK-151: the merged maintenance keys are split per sub-form and the old settings are copied (migration 0028), through
//! the real guard on a real HTTP server + PostgreSQL. Skipped (pass) without TEST_DATABASE_URL. It DROPs and recreates
//! schema `public`: point it at a throw-away database only. Run with `-- --test-threads=1`.
#![cfg(feature = "ssr")]

use axum::routing::{get, post};
use axum::{middleware, Router};
use maintenance_dashboard::apps::{find_feature, FEATURES};
use maintenance_dashboard::server::apps::{self, allowed_feature_keys, evaluate, guard, Who};
use maintenance_dashboard::server::auth::http::COOKIE_NAME;
use maintenance_dashboard::server::auth::session;
use maintenance_dashboard::server::{db, feature_scope};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

const MIGRATION: &str = include_str!("../migrations/0028_feature_split_maintenance.sql");

/// (old key, new key) as in the migration.
const PAIRS: [(&str, &str); 6] = [
    ("maintenance.equipment_edit", "maintenance.equipment_add"),
    ("maintenance.equipment_edit", "maintenance.equipment_update"),
    ("maintenance.equipment_edit", "maintenance.equipment_hide"),
    ("maintenance.equipment_view", "maintenance.equipment_detail"),
    ("maintenance.history_edit", "maintenance.history_add"),
    ("maintenance.history_edit", "maintenance.history_delete"),
];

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

async fn fresh(url: &str) -> PgPool {
    let pool = PgPoolOptions::new().max_connections(4).connect(url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    db::init_pool(pool.clone());
    pool
}

type Row = (bool, Vec<String>, Option<Vec<Uuid>>);

async fn setting(pool: &PgPool, key: &str) -> Option<Row> {
    sqlx::query_as("SELECT enabled, allowed_roles, allowed_departments FROM feature_settings WHERE feature_key = $1")
        .bind(key)
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn overrides(pool: &PgPool, key: &str) -> Vec<(Uuid, String, String)> {
    sqlx::query_as("SELECT user_id, mode, reason FROM feature_user_overrides WHERE feature_key = $1 ORDER BY user_id")
        .bind(key)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn migration_copies_old_settings_without_widening_and_is_repeatable() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = fresh(&url).await;

    let (admin, _) = user(&pool, "boss", "ADMIN").await;
    let (ed_kt, _) = user(&pool, "ed_kt", "EDITOR").await;
    let (ed_bep, _) = user(&pool, "ed_bep", "EDITOR").await;
    let (ed_free, _) = user(&pool, "ed_free", "EDITOR").await;
    let (vw_kt, _) = user(&pool, "vw_kt", "VIEWER").await;
    let (vw_free, _) = user(&pool, "vw_free", "VIEWER").await;
    let kt = Uuid::from_u128(0xA1);
    let bep = Uuid::from_u128(0xA2);
    for (id, name) in [(kt, "KT"), (bep, "BEP")] {
        sqlx::query("INSERT INTO departments (id, name, code) VALUES ($1, $2, $2)").bind(id).bind(name).execute(&pool).await.unwrap();
    }
    for (u, d) in [(ed_kt, kt), (ed_bep, bep), (vw_kt, kt)] {
        sqlx::query("UPDATE users SET department_id = $1 WHERE id = $2").bind(d).bind(u).execute(&pool).await.unwrap();
    }

    // State before the new code: only the old keys have rows, customised.
    sqlx::query("DELETE FROM feature_settings").execute(&pool).await.unwrap();
    let custom = |key: &'static str, enabled: bool, roles: &'static [&'static str], depts: Option<Vec<Uuid>>| {
        let pool = pool.clone();
        async move {
            sqlx::query("INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by) VALUES ($1, $2, $3, $4, $5)")
                .bind(key)
                .bind(enabled)
                .bind(roles.iter().map(|r| r.to_string()).collect::<Vec<_>>())
                .bind(depts)
                .bind(admin)
                .execute(&pool)
                .await
                .unwrap();
        }
    };
    custom("maintenance.equipment_edit", true, &["ADMIN", "EDITOR"], Some(vec![kt])).await;
    custom("maintenance.equipment_view", true, &["ADMIN", "EDITOR"], None).await;
    custom("maintenance.history_edit", false, &["ADMIN"], Some(vec![kt, bep])).await;
    for (key, user_id, mode, reason) in [
        ("maintenance.equipment_edit", ed_bep, "SHOW", "Hỗ trợ kỹ thuật"),
        ("maintenance.equipment_edit", ed_kt, "HIDE", "Tạm dừng"),
        ("maintenance.equipment_view", vw_free, "SHOW", "Cần xem"),
        ("maintenance.history_edit", ed_free, "SHOW", "Ghi hộ"),
    ] {
        sqlx::query("INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by) VALUES ($1, $2, $3, $4, $5)")
            .bind(key)
            .bind(user_id)
            .bind(mode)
            .bind(reason)
            .bind(admin)
            .execute(&pool)
            .await
            .unwrap();
    }

    // TC-01: the migration copies every column of the settings and every exception (mode + reason).
    sqlx::raw_sql(MIGRATION).execute(&pool).await.unwrap();
    for (old, new) in PAIRS {
        assert_eq!(setting(&pool, new).await, setting(&pool, old).await, "{new} must equal {old}");
        let (o, n) = (overrides(&pool, old).await, overrides(&pool, new).await);
        assert_eq!(o, n, "exceptions of {new} must equal {old}");
    }
    assert!(!overrides(&pool, "maintenance.equipment_hide").await.is_empty());
    // the old rows are untouched
    assert_eq!(setting(&pool, "maintenance.equipment_edit").await.unwrap(), (true, vec!["ADMIN".to_string(), "EDITOR".to_string()], Some(vec![kt])));

    // TC-02: nobody gains or loses a feature: evaluate(new key) == evaluate(old key) for every person.
    apps::ensure_defaults(&pool).await.unwrap();
    let snap = apps::snapshot(&pool).await.unwrap();
    let people = [
        ("ADMIN", admin, None),
        ("EDITOR", ed_kt, Some(kt)),
        ("EDITOR", ed_bep, Some(bep)),
        ("EDITOR", ed_free, None),
        ("VIEWER", vw_kt, Some(kt)),
        ("VIEWER", vw_free, None),
    ];
    for (role, id, department) in people {
        let who = Who { id, role, department };
        for (old, new) in PAIRS {
            let (o, n) = (find_feature(old).unwrap(), find_feature(new).unwrap());
            assert_eq!(
                evaluate(&snap, o.app(), Some(o), Some(&who)),
                evaluate(&snap, n.app(), Some(n), Some(&who)),
                "{role} {id}: {new} differs from {old}"
            );
        }
    }
    // spot check that the data above is not trivially all-blocked or all-allowed
    let keys_of = |id, role, department| allowed_feature_keys(&snap, &Who { id, role, department });
    assert!(keys_of(ed_bep, "EDITOR", Some(bep)).contains(&"maintenance.equipment_update".to_string()), "SHOW exception copied");
    assert!(!keys_of(ed_kt, "EDITOR", Some(kt)).contains(&"maintenance.equipment_update".to_string()), "HIDE exception copied");
    assert!(keys_of(admin, "ADMIN", None).len() == FEATURES.len());

    // TC-01 (repeat): a second run changes nothing and never overwrites what the Admin changed in between.
    apps::set_feature_roles(&pool, admin, "maintenance.equipment_hide", &["ADMIN".to_string()]).await.unwrap();
    feature_scope::set_override(&pool, admin, "maintenance.equipment_hide", ed_bep, Some("HIDE"), "Đổi sau chép").await.unwrap();
    let before = (setting(&pool, "maintenance.equipment_hide").await, overrides(&pool, "maintenance.equipment_hide").await);
    sqlx::raw_sql(MIGRATION).execute(&pool).await.unwrap();
    let after = (setting(&pool, "maintenance.equipment_hide").await, overrides(&pool, "maintenance.equipment_hide").await);
    assert_eq!(before, after);
    assert_eq!(after.0.unwrap().1, vec!["ADMIN".to_string()]);
    assert!(after.1.iter().any(|(u, m, r)| *u == ed_bep && m == "HIDE" && r == "Đổi sau chép"), "a changed exception is not overwritten");
    // (A removed exception would be copied again by a literal re-run of the SQL; sqlx runs a migration only once, so
    // that cannot happen in production.)
    // key count: still exactly one row per catalogue key
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM feature_settings").fetch_one(&pool).await.unwrap();
    assert_eq!(n as usize, FEATURES.len());
}

#[tokio::test]
async fn fresh_database_gets_defaults_and_each_gate_is_independent() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = fresh(&url).await;
    // TC-03: empty database: the new keys get the defaults of their min_role.
    apps::ensure_defaults(&pool).await.unwrap();
    for (_, new) in PAIRS {
        let def = find_feature(new).unwrap();
        let (enabled, roles, depts) = setting(&pool, new).await.unwrap();
        let want: Vec<String> = def.default_roles().iter().map(|r| r.to_string()).collect();
        assert_eq!((enabled, roles, depts), (true, want, None), "{new}");
    }

    let (admin, admin_tok) = user(&pool, "boss", "ADMIN").await;
    let (_, editor_tok) = user(&pool, "edit1", "EDITOR").await;
    let (_, viewer_tok) = user(&pool, "view1", "VIEWER").await;
    let ok = || async { "ok" };
    let router = Router::new()
        .route("/equipment", get(ok))
        .route("/equipment/T0001", get(ok))
        .route("/api/maintenance/create_equipment123", post(ok))
        .route("/api/maintenance/update_equipment123", post(ok))
        .route("/api/maintenance/hide_equipment123", post(ok))
        .route("/api/maintenance/get_equipment_detail123", post(ok))
        .route("/api/maintenance/equipment_maintenance_log123", post(ok))
        .route("/api/maintenance/history_device_options123", post(ok))
        .route("/api/maintenance/add_history_entry123", post(ok))
        .route("/api/maintenance/delete_history_entry123", post(ok))
        .layer(middleware::from_fn(guard));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let c = Client { http: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap(), base: format!("http://{addr}") };
    let post_ = |name: &'static str| format!("/api/maintenance/{name}123");

    // TC-04: switching off Hide for EDITOR blocks hide_equipment only; Update and Add still pass the guard.
    apps::set_feature_roles(&pool, admin, "maintenance.equipment_hide", &["ADMIN".to_string()]).await.unwrap();
    assert_eq!(c.status("POST", &post_("hide_equipment"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("update_equipment"), &editor_tok).await, 200);
    assert_eq!(c.status("POST", &post_("create_equipment"), &editor_tok).await, 200);
    assert_eq!(c.status("POST", &post_("hide_equipment"), &admin_tok).await, 200, "Admin always passes");
    apps::set_feature_roles(&pool, admin, "maintenance.equipment_hide", &["ADMIN".to_string(), "EDITOR".to_string()]).await.unwrap();
    assert_eq!(c.status("POST", &post_("hide_equipment"), &editor_tok).await, 200);

    // Same for Update, Add, and the history pair.
    apps::set_feature_enabled(&pool, admin, "maintenance.equipment_update", false).await.unwrap();
    assert_eq!(c.status("POST", &post_("update_equipment"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("create_equipment"), &editor_tok).await, 200);
    assert_eq!(c.status("POST", &post_("hide_equipment"), &editor_tok).await, 200);
    apps::set_feature_enabled(&pool, admin, "maintenance.equipment_update", true).await.unwrap();
    apps::set_feature_enabled(&pool, admin, "maintenance.equipment_add", false).await.unwrap();
    assert_eq!(c.status("POST", &post_("create_equipment"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("update_equipment"), &editor_tok).await, 200);
    apps::set_feature_enabled(&pool, admin, "maintenance.equipment_add", true).await.unwrap();

    apps::set_feature_enabled(&pool, admin, "maintenance.history_delete", false).await.unwrap();
    assert_eq!(c.status("POST", &post_("delete_history_entry"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("add_history_entry"), &editor_tok).await, 200);
    assert_eq!(c.status("POST", &post_("history_device_options"), &editor_tok).await, 200);
    apps::set_feature_enabled(&pool, admin, "maintenance.history_delete", true).await.unwrap();
    apps::set_feature_enabled(&pool, admin, "maintenance.history_add", false).await.unwrap();
    assert_eq!(c.status("POST", &post_("add_history_entry"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("history_device_options"), &editor_tok).await, 403);
    assert_eq!(c.status("POST", &post_("delete_history_entry"), &editor_tok).await, 200);
    apps::set_feature_enabled(&pool, admin, "maintenance.history_add", true).await.unwrap();

    // The old merged keys no longer gate anything: switching them off changes nothing.
    apps::set_feature_enabled(&pool, admin, "maintenance.equipment_edit", false).await.unwrap();
    apps::set_feature_enabled(&pool, admin, "maintenance.history_edit", false).await.unwrap();
    assert_eq!(c.status("POST", &post_("update_equipment"), &editor_tok).await, 200);
    assert_eq!(c.status("POST", &post_("add_history_entry"), &editor_tok).await, 200);

    // TC-06 (route + detail functions): detail off for VIEWER => detail page and its functions blocked, list stays open.
    apps::set_feature_roles(&pool, admin, "maintenance.equipment_detail", &["ADMIN".to_string(), "EDITOR".to_string()]).await.unwrap();
    let r = c.http.get(format!("{}/equipment/T0001", c.base)).header("cookie", format!("{COOKIE_NAME}={viewer_tok}")).send().await.unwrap();
    assert_eq!(r.status().as_u16(), 303);
    let loc = r.headers().get("location").unwrap().to_str().unwrap().to_string();
    assert_eq!(loc, "/apps?app=maintenance&why=role&feature=maintenance.equipment_detail");
    assert_eq!(c.status("POST", &post_("get_equipment_detail"), &viewer_tok).await, 403);
    assert_eq!(c.status("POST", &post_("equipment_maintenance_log"), &viewer_tok).await, 403);
    assert_eq!(c.status("GET", "/equipment", &viewer_tok).await, 200, "the list page stays open");
    assert_eq!(c.status("GET", "/equipment/T0001", &editor_tok).await, 200);
}

#[tokio::test]
async fn hidden_keys_ignore_stored_switch_roles_and_exceptions() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = fresh(&url).await;
    apps::ensure_defaults(&pool).await.unwrap();
    let (admin, _) = user(&pool, "boss", "ADMIN").await;
    let (viewer, viewer_tok) = user(&pool, "view1", "VIEWER").await;
    let (_, editor_tok) = user(&pool, "edit1", "EDITOR").await;
    // Old data that no screen can change any more: events.pdf off + HIDE for the viewer, mail app opened to EDITOR.
    sqlx::query("UPDATE feature_settings SET enabled = false, allowed_roles = '{}' WHERE feature_key = 'events.pdf'").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by) VALUES ('events.pdf', $1, 'HIDE', 'cũ', $2)")
        .bind(viewer)
        .bind(admin)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE app_settings SET enabled = true, allowed_roles = '{ADMIN,EDITOR}' WHERE app_key = 'mail'").execute(&pool).await.unwrap();
    apps::ensure_defaults(&pool).await.unwrap(); // clears the cache

    let ok = || async { "ok" };
    let router = Router::new()
        .route("/events/12/pdf", get(ok))
        .route("/events/admin", get(ok))
        .layer(middleware::from_fn(guard));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let c = Client { http: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap(), base: format!("http://{addr}") };
    assert_eq!(c.status("GET", "/events/12/pdf", &viewer_tok).await, 200, "no longer locked by a hidden HIDE / off switch");
    assert_eq!(c.status("GET", "/events/12/pdf", &editor_tok).await, 200);
    // mail stays Admin-only by the code default (min role of its app), whatever is stored
    assert_eq!(c.status("GET", "/events/admin", &editor_tok).await, 303, "stored EDITOR role on mail is ignored");
}

/// QT14: quyền Sửa chữa cũ được chép sang Nhận sửa, Chi tiết và 7 dòng Kết quả (0037); 7 dòng Kết quả thêm Người theo dõi.
#[tokio::test]
async fn tach_quyen_sua_chua_chep_cai_dat_cu() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    const SQL: &str = include_str!("../migrations/0037_tach_quyen_sua_chua.sql");
    let pool = fresh(&url).await;
    let (admin, _) = user(&pool, "boss", "ADMIN").await;
    let (ed, _) = user(&pool, "edit1", "EDITOR").await;
    let kt = Uuid::from_u128(0xA1);
    sqlx::query("INSERT INTO departments (id, name, code) VALUES ($1, 'KT', 'KT')").bind(kt).execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM feature_settings").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by) VALUES ('suachua.handle', true, '{ADMIN,EDITOR}', $1, $2), ('suachua.view', true, '{ADMIN,EDITOR}', NULL, $2)")
        .bind(vec![kt])
        .bind(admin)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by) VALUES ('suachua.handle', $1, 'HIDE', 'Tạm dừng', $2)").bind(ed).bind(admin).execute(&pool).await.unwrap();
    for _ in 0..2 {
        sqlx::raw_sql(SQL).execute(&pool).await.unwrap();
    }
    assert_eq!(setting(&pool, "suachua.detail").await, setting(&pool, "suachua.view").await);
    assert_eq!(setting(&pool, "suachua.claim").await, setting(&pool, "suachua.handle").await);
    let results: Vec<&str> = FEATURES.iter().map(|f| f.key).filter(|k| k.starts_with("suachua.result_")).collect();
    assert_eq!(results.len(), 7);
    let roles = ["ADMIN", "EDITOR", "VIEWER"].map(String::from).to_vec();
    for k in results.iter().chain(&["suachua.claim"]) {
        if *k != "suachua.claim" {
            assert_eq!(setting(&pool, k).await, Some((true, roles.clone(), Some(vec![kt]))), "{k}");
        }
        assert_eq!(overrides(&pool, k).await, overrides(&pool, "suachua.handle").await, "{k}");
    }
}

/// Migration 0041: Lịch tiệc, Hồ sơ, Tổng quan MAINTENANCE REQUIRED chép đúng quyền cũ; "Xem phiếu BEO / layout" chỉ chép phần
/// đang có hiệu lực của events.pdf (bộ phận), chạy lại không đổi gì.
#[tokio::test]
async fn tach_quyen_tiec_ho_so_chep_cai_dat_cu() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    const SQL: &str = include_str!("../migrations/0041_tach_quyen_tiec_ho_so.sql");
    let pool = fresh(&url).await;
    let (admin, _) = user(&pool, "boss", "ADMIN").await;
    let (vi, _) = user(&pool, "view1", "VIEWER").await;
    let kt = Uuid::from_u128(0xA1);
    sqlx::query("INSERT INTO departments (id, name, code) VALUES ($1, 'KT', 'KT')").bind(kt).execute(&pool).await.unwrap();
    sqlx::query("DELETE FROM feature_settings").execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO feature_settings (feature_key, enabled, allowed_roles, allowed_departments, updated_by) VALUES \
         ('events.week', true, '{ADMIN,EDITOR}', $1, $2), ('events.ccdc', true, '{ADMIN,EDITOR,VIEWER}', $1, $2), \
         ('events.match', true, '{ADMIN}', NULL, $2), ('events.pdf', false, '{}', $1, $2), \
         ('hoso.view', false, '{ADMIN,EDITOR,VIEWER}', NULL, $2), ('hoso.add', true, '{ADMIN}', $1, $2), \
         ('suachua.view', true, '{ADMIN,EDITOR}', NULL, $2)",
    )
    .bind(vec![kt])
    .bind(admin)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by) VALUES \
         ('events.week', $1, 'SHOW', 'Cần xem lịch', $2), ('events.pdf', $1, 'HIDE', 'cũ', $2)",
    )
    .bind(vi)
    .bind(admin)
    .execute(&pool)
    .await
    .unwrap();
    for _ in 0..2 {
        sqlx::raw_sql(SQL).execute(&pool).await.unwrap();
    }
    for (old, new) in [
        ("suachua.view", "suachua.overview"),
        ("events.week", "events.overview"),
        ("events.week", "events.month"),
        ("events.week", "events.export"),
        ("events.match", "events.match_pick"),
        ("events.ccdc", "events.ccdc_edit"),
        ("hoso.view", "hoso.overview"),
        ("hoso.view", "hoso.detail"),
        ("hoso.view", "hoso.guide"),
        ("hoso.view", "hoso.export"),
        ("hoso.add", "hoso.add_new"),
        ("hoso.add", "hoso.guide_add"),
    ] {
        assert_eq!(setting(&pool, new).await, setting(&pool, old).await, "{new}");
        assert!(FEATURES.iter().any(|f| f.key == new), "{new}");
    }
    for new in ["events.beo", "events.beo_download"] {
        let (enabled, roles, departments): (bool, Vec<String>, Option<Vec<Uuid>>) =
            sqlx::query_as("SELECT enabled, allowed_roles, allowed_departments FROM feature_settings WHERE feature_key = $1").bind(new).fetch_one(&pool).await.unwrap();
        assert!(enabled, "{new}");
        assert_eq!((roles.len(), departments), (3, Some(vec![kt])), "{new}: Người theo dõi cũng xem và tải được");
    }
    let over: Vec<String> = sqlx::query_scalar("SELECT feature_key FROM feature_user_overrides WHERE user_id = $1 ORDER BY 1").bind(vi).fetch_all(&pool).await.unwrap();
    assert_eq!(over, ["events.export", "events.month", "events.overview", "events.pdf", "events.week"], "ngoại lệ cũ của events.pdf không chép sang events.beo");
}
