//! First-password flow (TASK-223) on a real PostgreSQL. Fake data only.
//! Skipped (passes) without TEST_DATABASE_URL. It DROPS and recreates schema `public`:
//! point it at a throwaway database only and run with `--test-threads=1`.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::auth::password::{verify_password, UNSET_PASSWORD_HASH};
use maintenance_dashboard::server::auth::users::{self, Role};
use maintenance_dashboard::server::auth::first_password::{self, SetupOutcome};
use maintenance_dashboard::server::auth::{admin, session, throttle};
use maintenance_dashboard::server::db;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

const SECRET_A: &str = "Zq9-dac-biet-AAA-7731";
const SECRET_B: &str = "Zq9-dac-biet-BBB-7732";

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("connect test database");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("run migrations");
    Some(pool)
}

async fn hash_of(pool: &PgPool, username: &str) -> String {
    sqlx::query_scalar("SELECT password_hash FROM users WHERE username = $1").bind(username).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn first_password_flow() {
    let Some(pool) = fresh_pool().await else { return };
    let boss: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Boss', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // TC-03: create leaves the account unset, no forced change, history says password_set=false
    let nva = users::create_user(&pool, Some(boss), "nva", "Nguyễn Văn A", Role::Viewer).await.unwrap();
    assert_eq!(hash_of(&pool, "nva").await, UNSET_PASSWORD_HASH);
    let must: bool = sqlx::query_scalar("SELECT must_change_password FROM users WHERE id = $1").bind(nva).fetch_one(&pool).await.unwrap();
    assert!(!must);
    let after: serde_json::Value = sqlx::query_scalar(
        "SELECT after_data FROM maintenance_history WHERE entity_id = $1 AND action = 'CREATE'",
    )
    .bind(nva)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(after["password_set"], false);
    assert!(users::is_unset(&pool, "nva").await.unwrap());
    assert!(users::is_unset(&pool, " NVA ").await.unwrap());
    assert!(!users::is_unset(&pool, "boss").await.unwrap());
    assert!(!users::is_unset(&pool, "khong_co").await.unwrap());
    // an unset account can never authenticate, whatever the password
    for p in ["", "!unset", SECRET_A] {
        assert!(users::authenticate(&pool, "nva", p).await.unwrap().is_none());
    }

    // TC-04: first set works, second returns None and keeps the first password
    let got = users::set_first_password(&pool, "nva", SECRET_A).await.unwrap().expect("first set");
    assert_eq!(got.id, nva);
    assert!(!got.must_change_password);
    assert!(verify_password(SECRET_A, &hash_of(&pool, "nva").await));
    assert!(users::set_first_password(&pool, "nva", SECRET_B).await.unwrap().is_none());
    assert!(verify_password(SECRET_A, &hash_of(&pool, "nva").await));
    assert!(!users::is_unset(&pool, "nva").await.unwrap());
    assert!(users::authenticate(&pool, "nva", SECRET_A).await.unwrap().is_some());
    let summary: String = sqlx::query_scalar(
        "SELECT summary FROM maintenance_history WHERE entity_id = $1 AND action = 'UPDATE'",
    )
    .bind(nva)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(summary, "nva tự đặt mật khẩu lần đầu");

    // TC-05: unknown name / locked / soft-deleted / already set -> None, hash unchanged
    users::create_user(&pool, Some(boss), "khoa01", "Bị khóa", Role::Editor).await.unwrap();
    sqlx::query("UPDATE users SET is_active = FALSE WHERE username = 'khoa01'").execute(&pool).await.unwrap();
    let xoa = users::create_user(&pool, Some(boss), "xoa01", "Đã xóa", Role::Editor).await.unwrap();
    admin::delete(&pool, boss, xoa, "xoa01").await.unwrap();
    for name in ["khong_co", "khoa01", "xoa01", "boss"] {
        assert!(users::set_first_password(&pool, name, SECRET_B).await.unwrap().is_none(), "{name}");
    }
    assert_eq!(hash_of(&pool, "khoa01").await, UNSET_PASSWORD_HASH);
    assert_eq!(hash_of(&pool, "boss").await, "x");
    assert!(!users::is_unset(&pool, "khoa01").await.unwrap());

    // TC-06: reset returns the account to unset and signs out everywhere
    let hapt = users::create_user(&pool, Some(boss), "hapt", "Hà PT", Role::Editor).await.unwrap();
    users::set_first_password(&pool, "hapt", SECRET_A).await.unwrap().unwrap();
    session::create(&pool, hapt).await.unwrap();
    session::create(&pool, hapt).await.unwrap();
    assert_eq!(admin::reset_password(&pool, boss, hapt).await.unwrap(), "hapt");
    assert_eq!(hash_of(&pool, "hapt").await, UNSET_PASSWORD_HASH);
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions WHERE user_id = $1").bind(hapt).fetch_one(&pool).await.unwrap();
    assert_eq!(sessions, 0);
    let reset_log: String = sqlx::query_scalar(
        "SELECT summary FROM maintenance_history WHERE entity_id = $1 AND action = 'UPDATE' ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(hapt)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(reset_log.contains("người dùng tự đặt lại"), "{reset_log}");
    assert!(users::is_unset(&pool, "hapt").await.unwrap());
    // a locked account cannot be reset (old rule)
    let khoa: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE username = 'khoa01'").fetch_one(&pool).await.unwrap();
    assert!(admin::reset_password(&pool, boss, khoa).await.is_err());
    // nor oneself
    assert!(admin::reset_password(&pool, boss, boss).await.is_err());

    // TC-07: no secret anywhere in the audit trail
    let leaks: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM maintenance_history WHERE concat_ws(' ', summary, before_data::text, after_data::text) LIKE '%dac-biet%' \
            OR concat_ws(' ', summary, before_data::text, after_data::text) LIKE '%argon2%'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(leaks, 0);
}

/// TC-04 / AC-07: two concurrent first-password requests for one account -> exactly one wins.
#[tokio::test]
async fn concurrent_first_password_has_one_winner() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "dua", "Đua tay", Role::Viewer).await.unwrap();
    for _ in 0..5 {
        sqlx::query("UPDATE users SET password_hash = $1 WHERE username = 'dua'").bind(UNSET_PASSWORD_HASH).execute(&pool).await.unwrap();
        let (p1, p2) = (pool.clone(), pool.clone());
        let (r1, r2) = tokio::join!(
            tokio::spawn(async move { users::set_first_password(&p1, "dua", SECRET_A).await.unwrap() }),
            tokio::spawn(async move { users::set_first_password(&p2, "dua", SECRET_B).await.unwrap() }),
        );
        let (r1, r2) = (r1.unwrap(), r2.unwrap());
        assert_eq!(r1.is_some() as u8 + r2.is_some() as u8, 1, "exactly one winner");
        let hash = hash_of(&pool, "dua").await;
        let winner = if r1.is_some() { SECRET_A } else { SECRET_B };
        let loser = if r1.is_some() { SECRET_B } else { SECRET_A };
        assert!(verify_password(winner, &hash));
        assert!(!verify_password(loser, &hash));
    }
}

const NOT_ALLOWED: &str = "Sai tên đăng nhập hoặc mật khẩu.";

async fn go(pool: &PgPool, name: &str, pw: &str, ip: &str) -> SetupOutcome {
    first_password::attempt(pool, name, pw, pw, ip).await.unwrap()
}

fn refused(o: &SetupOutcome) -> &str {
    match o {
        SetupOutcome::Refused(m) => m,
        SetupOutcome::Done(_) => panic!("expected Refused"),
    }
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

/// TC-01 / AC-01: 10 parallel attempts -> one winner, who can log in at once; losers only hit `#setup`.
#[tokio::test]
async fn parallel_setups_do_not_lock_the_winner() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "dua", "Đua tay", Role::Viewer).await.unwrap();
    let mut tasks = Vec::new();
    for i in 0..10 {
        let p = pool.clone();
        tasks.push(tokio::spawn(async move {
            let pw = format!("Zq9-dac-biet-{i:02}-7733");
            (pw.clone(), first_password::attempt(&p, "dua", &pw, &pw, "10.0.0.1").await.unwrap())
        }));
    }
    let mut winners = Vec::new();
    for t in tasks {
        let (pw, out) = t.await.unwrap();
        match out {
            SetupOutcome::Done(_) => winners.push(pw),
            SetupOutcome::Refused(m) => assert_eq!(m, NOT_ALLOWED),
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(throttle::check(&pool, "dua", "10.0.0.1").await.unwrap(), throttle::Decision::Allowed);
    assert!(verify_password(&winners[0], &hash_of(&pool, "dua").await));
    assert!(users::authenticate(&pool, "dua", &winners[0]).await.unwrap().is_some());
    assert_eq!(count(&pool, "SELECT count(*) FROM login_attempts WHERE username='dua' AND NOT success").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM login_attempts WHERE username='#setup'").await, 9);
}

/// TC-02 / AC-02, AC-06: wrong-state attempts never lock the name and never hash.
#[tokio::test]
async fn failed_setups_never_lock_a_name() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "da_dat", "Đã đặt", Role::Viewer).await.unwrap();
    users::set_first_password(&pool, "da_dat", SECRET_A).await.unwrap().unwrap();
    let before = hash_of(&pool, "da_dat").await;
    let started = std::time::Instant::now();
    for _ in 0..10 {
        assert_eq!(refused(&go(&pool, "da_dat", SECRET_B, "10.0.0.2").await), NOT_ALLOWED);
    }
    for _ in 0..5 {
        assert_eq!(refused(&go(&pool, "khong_ton_tai", SECRET_B, "10.0.0.2").await), NOT_ALLOWED);
    }
    // 15 refusals without a single Argon2 hash (one hash alone takes tens of ms)
    assert!(started.elapsed().as_millis() < 1500, "{:?}", started.elapsed());
    assert_eq!(hash_of(&pool, "da_dat").await, before);
    assert_eq!(throttle::check(&pool, "da_dat", "10.0.0.3").await.unwrap(), throttle::Decision::Allowed);
    assert!(users::authenticate(&pool, "da_dat", SECRET_A).await.unwrap().is_some());
    assert_eq!(count(&pool, "SELECT count(*) FROM login_attempts WHERE username <> '#setup'").await, 0);
}

/// TC-03 / AC-03: the 31st failure from one IP blocks that IP only.
#[tokio::test]
async fn setup_failures_block_the_ip_only() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "moi", "Mới", Role::Viewer).await.unwrap();
    for _ in 0..throttle::MAX_FAILURES_PER_IP {
        throttle::record_ip_failure(&pool, "10.0.0.9").await.unwrap();
    }
    let out = go(&pool, "moi", SECRET_A, "10.0.0.9").await;
    assert!(refused(&out).contains("phút"), "{}", refused(&out));
    assert!(users::is_unset(&pool, "moi").await.unwrap());
    assert!(matches!(go(&pool, "moi", SECRET_A, "10.0.0.8").await, SetupOutcome::Done(_)));
}

/// TC-04 / AC-04: oversized input -> refused, nothing written.
#[tokio::test]
async fn oversized_input_writes_nothing() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "dai", "Dài", Role::Viewer).await.unwrap();
    let started = std::time::Instant::now();
    for _ in 0..10 {
        assert_eq!(refused(&go(&pool, &"a".repeat(200), SECRET_A, "10.0.0.4").await), NOT_ALLOWED);
        assert_eq!(refused(&go(&pool, "dai", &"p".repeat(600), "10.0.0.4").await), NOT_ALLOWED);
    }
    assert!(started.elapsed().as_millis() < 1500, "{:?}", started.elapsed());
    assert_eq!(count(&pool, "SELECT count(*) FROM login_attempts").await, 0);
    assert!(users::is_unset(&pool, "dai").await.unwrap());
}

/// TC-05 / AC-05: a name locked through /login cannot be set.
#[tokio::test]
async fn name_locked_by_login_cannot_be_set() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "bi_khoa", "Bị khóa", Role::Viewer).await.unwrap();
    for _ in 0..throttle::MAX_FAILURES_PER_USER {
        throttle::record(&pool, "bi_khoa", "10.0.0.5", false).await.unwrap();
    }
    let out = go(&pool, "bi_khoa", SECRET_A, "10.0.0.6").await;
    assert!(refused(&out).contains("phút"), "{}", refused(&out));
    assert!(users::is_unset(&pool, "bi_khoa").await.unwrap());
}

/// TC-06 / AC-06: the cheap pre-check.
#[tokio::test]
async fn first_password_pending_cases() {
    let Some(pool) = fresh_pool().await else { return };
    let boss: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Boss', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    users::create_user(&pool, Some(boss), "cho", "Chờ", Role::Viewer).await.unwrap();
    users::create_user(&pool, Some(boss), "khoa02", "Khóa", Role::Viewer).await.unwrap();
    sqlx::query("UPDATE users SET is_active = FALSE WHERE username = 'khoa02'").execute(&pool).await.unwrap();
    let xoa = users::create_user(&pool, Some(boss), "xoa02", "Xóa", Role::Viewer).await.unwrap();
    admin::delete(&pool, boss, xoa, "xoa02").await.unwrap();
    assert!(users::first_password_pending(&pool, "cho").await.unwrap());
    for name in ["boss", "khong_co", "khoa02", "xoa02"] {
        assert!(!users::first_password_pending(&pool, name).await.unwrap(), "{name}");
    }
}

/// TC-08 / AC-08: `#setup` rows never show up as a locked account.
#[tokio::test]
async fn setup_marker_does_not_lock_any_account() {
    let Some(pool) = fresh_pool().await else { return };
    users::create_user(&pool, None, "binh_thuong", "Bình thường", Role::Viewer).await.unwrap();
    for i in 0..5 {
        throttle::record_ip_failure(&pool, &format!("10.1.0.{i}")).await.unwrap();
    }
    let locked = throttle::locked_usernames(&pool).await.unwrap();
    assert!(!locked.contains_key("binh_thuong"));
    assert!(users::is_unset(&pool, "binh_thuong").await.unwrap());
}
