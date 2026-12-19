//! Tests for the Google key store. Fake keys only: the RSA key is generated at run time with `openssl` (nothing committed),
//! Google is replaced by a local fake token endpoint. PG tests need TEST_DATABASE_URL (they DROP SCHEMA public:
//! throwaway database only, run with `--test-threads=1`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::*;
use crate::server::sheets::{access_token_scoped, GoogleApp as App};

/// A PEM generated once per test run; `None` when `openssl` is missing (tests needing it are skipped).
fn pem() -> Option<&'static str> {
    static PEM: OnceLock<Option<String>> = OnceLock::new();
    PEM.get_or_init(|| {
        let out = std::process::Command::new("openssl").args(["genrsa", "2048"]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
    })
    .as_deref()
}

fn key_json(email: &str, token_uri: &str) -> String {
    serde_json::json!({
        "type": "service_account",
        "client_email": email,
        "private_key": pem().unwrap_or("x"),
        "token_uri": token_uri,
    })
    .to_string()
}

struct Fake {
    uri: String,
    handle: tokio::task::JoinHandle<()>,
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

#[derive(Clone)]
struct FakeState {
    name: String,
    fail_first: usize,
    hits: Arc<AtomicUsize>,
}

async fn token(State(s): State<FakeState>) -> (StatusCode, Json<serde_json::Value>) {
    let n = s.hits.fetch_add(1, Ordering::SeqCst);
    if n < s.fail_first {
        (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "invalid_grant", "error_description": "Invalid JWT Signature."})))
    } else {
        (StatusCode::OK, Json(serde_json::json!({"access_token": format!("tok-{}", s.name)})))
    }
}

/// Fake Google token endpoint: the first `fail_first` calls answer 400 invalid_grant, then 200 with token `tok-<name>`.
async fn fake(name: &str, fail_first: usize) -> Fake {
    let hits = Arc::new(AtomicUsize::new(0));
    let state = FakeState { name: name.to_string(), fail_first, hits };
    let app = Router::new().route("/token", post(token)).with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}/token", listener.local_addr().unwrap());
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let list = match std::env::var("GOOGLE_TOKEN_URI_ALLOW_PREFIX") {
        Ok(v) if !v.is_empty() => format!("{v},{origin}"),
        _ => origin,
    };
    std::env::set_var("GOOGLE_TOKEN_URI_ALLOW_PREFIX", list);
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.ok();
    });
    Fake { uri, handle }
}

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    if pem().is_none() {
        eprintln!("Bỏ qua: không có openssl để sinh khóa giả");
        return None;
    }
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    crate::server::db::run_migrations(&pool).await.expect("chạy migration");
    std::env::remove_var("GOOGLE_SA_KEY_JSON");
    std::env::remove_var("GOOGLE_SA_KEY_FILE");
    // Fake token servers are on localhost (`fake()` lists its origin); a debug build accepts only listed origins.
    std::env::remove_var("GOOGLE_TOKEN_URI_ALLOW_PREFIX");
    clear_for_test();
    load_all(&pool).await.unwrap();
    Some(pool)
}

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Quản trị', 'x', 'ADMIN') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

// ---- pure ----

#[test]
fn parse_key_json_cases() {
    assert_eq!(parse_key_json(""), Err(KeyJsonError::NotJson));
    assert_eq!(parse_key_json("không phải json"), Err(KeyJsonError::NotJson));
    assert_eq!(parse_key_json("[]"), Err(KeyJsonError::NotJson));
    assert_eq!(parse_key_json(r#"{"type":"user"}"#), Err(KeyJsonError::NotServiceAccount));
    assert_eq!(parse_key_json(r#"{"type":"service_account","client_email":"a@b"}"#), Err(KeyJsonError::MissingPrivateKey));
    assert_eq!(parse_key_json(r#"{"type":"service_account","private_key":"x"}"#), Err(KeyJsonError::MissingClientEmail));
    assert_eq!(parse_key_json(r#"{"type":"service_account","private_key":"  ","client_email":"a@b"}"#), Err(KeyJsonError::MissingPrivateKey));
    let k = parse_key_json(r#" {"type":"service_account","private_key":"x","client_email":" a@b "} "#).unwrap();
    assert_eq!(k.client_email, "a@b");
    assert_eq!(k.token_uri, DEFAULT_TOKEN_URI);
    // The private key never shows in Debug output.
    assert!(!format!("{k:?}").contains("private_key\": \"x") && !format!("{k:?}").contains("\"x\""));
}

#[test]
fn token_uri_only_google() {
    std::env::remove_var("GOOGLE_TOKEN_URI_ALLOW_PREFIX");
    assert!(token_uri_allowed(DEFAULT_TOKEN_URI));
    for bad in [
        "http://oauth2.googleapis.com/token",
        "https://oauth2.googleapis.com/token/",
        "https://oauth2.googleapis.com/token?x=1",
        "https://accounts.google.com/o/oauth2/token",
        "https://evil.example/token",
        "https://oauth2.googleapis.com.evil.example/token",
        "https://user:pw@oauth2.googleapis.com/token",
        "https://oauth2.googleapis.com:8443/token",
        "http://127.0.0.1:9/token",
        "not a url",
        "",
    ] {
        assert!(!token_uri_allowed(bad), "{bad}");
    }
    // Test override (debug build only): the whole origin must match, not a text prefix.
    std::env::set_var("GOOGLE_TOKEN_URI_ALLOW_PREFIX", "http://127.0.0.1:41301");
    assert!(token_uri_allowed("http://127.0.0.1:41301/ok/token"));
    for bad in ["http://127.0.0.1:41302/token", "http://127.0.0.1/token", "https://127.0.0.1:41301/token", "http://127.0.0.1.evil.example:41301/token", "http://user@127.0.0.1:41301/token"] {
        assert!(!token_uri_allowed(bad), "{bad}");
    }
    std::env::remove_var("GOOGLE_TOKEN_URI_ALLOW_PREFIX");
    let bad = r#"{"type":"service_account","private_key":"x","client_email":"a@b","token_uri":"https://evil.example/token"}"#;
    assert_eq!(parse_key_json(bad), Err(KeyJsonError::BadTokenUri));
    assert_eq!(parse_key_json(&" ".repeat(MAX_KEY_BYTES + 1)), Err(KeyJsonError::TooLarge));
}

#[tokio::test]
async fn token_call_does_not_follow_redirects() {
    use axum::response::Redirect;
    let hits = Arc::new(AtomicUsize::new(0));
    let h2 = hits.clone();
    let target = Router::new().route("/stolen", post(move || { let h = h2.clone(); async move { h.fetch_add(1, Ordering::SeqCst); StatusCode::OK } }));
    let l2 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let t_addr = l2.local_addr().unwrap();
    let t = tokio::spawn(async move { axum::serve(l2, target).await.ok(); });
    let bounce = Router::new().route("/token", post(move || async move { Redirect::temporary(&format!("http://{t_addr}/stolen")) }));
    let l1 = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}/token", l1.local_addr().unwrap());
    let b = tokio::spawn(async move { axum::serve(l1, bounce).await.ok(); });
    let Some(pem) = pem() else { return };
    let r = crate::server::sheets::request_token("a@b", pem, &uri, "scope").await;
    assert!(r.is_err(), "a redirect answer is not a token");
    assert_eq!(hits.load(Ordering::SeqCst), 0, "the redirect target must not be called");
    t.abort();
    b.abort();
}

#[test]
fn bad_pem_is_reported_and_good_pem_passes() {
    assert_eq!(parse_and_check(&key_json("a@b", DEFAULT_TOKEN_URI)).map(|_| ()), if pem().is_some() { Ok(()) } else { Err(KeyJsonError::BadPrivateKey) });
    let bad = r#"{"type":"service_account","private_key":"-----BEGIN PRIVATE KEY-----\nabc\n-----END PRIVATE KEY-----","client_email":"a@b"}"#;
    assert_eq!(parse_and_check(bad), Err(KeyJsonError::BadPrivateKey));
}

#[test]
fn apps_and_kinds() {
    for a in GoogleApp::ALL {
        assert_eq!(GoogleApp::parse(a.as_str()), Some(a));
    }
    assert_eq!(GoogleApp::from_source_kind("equipment"), GoogleApp::Maintenance);
    assert_eq!(GoogleApp::from_source_kind("maintenance_log"), GoogleApp::Maintenance);
    assert_eq!(GoogleApp::from_source_kind("repair_log"), GoogleApp::Maintenance);
    assert_eq!(GoogleApp::from_source_kind("banquet"), GoogleApp::Events);
    assert_eq!(GoogleApp::SuaChua.as_str(), "suachua");
}

#[test]
fn safe_message_hides_key_material() {
    assert!(!safe_message("-----BEGIN PRIVATE KEY----- abc").contains("PRIVATE KEY"));
    assert_eq!(safe_message(&"a".repeat(500)).chars().count(), 300);
}

#[test]
fn server_fns_are_admin_only_and_hide_the_key() {
    let src = include_str!("../api/google_keys.rs");
    let fns = src.matches("#[server]").count();
    assert_eq!(fns, 10);
    // the two lists (status, no key material) are for every Admin; every action is for the admin gốc only
    assert_eq!(src.matches("require_admin().await").count(), 2);
    assert_eq!(src.matches("require_root_admin().await").count(), fns - 2);
    assert!(!src.contains("key_json") && !src.contains("private_key"));
}

// ---- PG ----

#[tokio::test]
async fn environment_key_is_ignored_and_no_key_is_a_clean_error() {
    let Some(pool) = fresh_pool().await else { return };
    let f = fake("A", 0).await;
    // The old variables are not read any more (TASK-219): the table stays empty.
    std::env::set_var("GOOGLE_SA_KEY_JSON", key_json("main@fake.test", &f.uri));
    load_all(&pool).await.unwrap();
    std::env::remove_var("GOOGLE_SA_KEY_JSON");
    assert_eq!(count(&pool, "SELECT count(*) FROM google_keys").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE entity_type = 'google_key'").await, 0);
    // No key at all: "no key" error, no panic (AC-02).
    assert_eq!(key_for(App::Maintenance).unwrap_err(), SheetError::BadKey);
    let client = reqwest::Client::new();
    assert_eq!(access_token_scoped(&client, App::Maintenance, "s").await.unwrap_err(), SheetError::BadKey);
    clear_for_test();
}

/// RV-1-01 TASK-218: a key saved by ANOTHER process on the same database shows up here without a restart.
#[tokio::test]
async fn keys_saved_by_another_process_are_picked_up() {
    let Some(pool) = fresh_pool().await else { return };
    let f = fake("A", 0).await;
    load_all(&pool).await.unwrap();
    assert!(email_for(App::HoSo).is_none());
    // another process inserts a key directly (this process's cache is not told)
    sqlx::query("INSERT INTO google_keys (name, client_email, key_json, is_default) VALUES ('Khác', 'other@fake.test', $1, true)")
        .bind(key_json("other@fake.test", &f.uri))
        .execute(&pool)
        .await
        .unwrap();
    ensure_fresh().await;
    assert!(email_for(App::HoSo).is_none(), "checked less than 20 s ago: no new query");
    expire_fresh_for_test();
    ensure_fresh().await;
    assert_eq!(email_for(App::HoSo).as_deref(), Some("other@fake.test"));
    // a changed key (version) and a changed app pick are noticed too
    sqlx::query("UPDATE google_keys SET key_json = $1, client_email = 'third@fake.test', version = version + 1").bind(key_json("third@fake.test", &f.uri)).execute(&pool).await.unwrap();
    expire_fresh_for_test();
    ensure_fresh().await;
    assert_eq!(email_for(App::HoSo).as_deref(), Some("third@fake.test"));
    // nothing changed: the next check does not reload (cache identity kept: same stamp)
    let before = key_stamp(App::HoSo);
    expire_fresh_for_test();
    ensure_fresh().await;
    assert_eq!(key_stamp(App::HoSo), before);
    clear_for_test();
}

#[tokio::test]
async fn per_app_keys_default_and_delete_rules() {
    let Some(pool) = fresh_pool().await else { return };
    let f = fake("A", 0).await;
    let boss = admin(&pool).await;
    let k1 = add(&pool, boss, "Một", &key_json("one@fake.test", &f.uri)).await.unwrap();
    let k2 = add(&pool, boss, "Hai", &key_json("two@fake.test", &f.uri)).await.unwrap();
    let defaults = || count(&pool, "SELECT count(*) FROM google_keys WHERE is_default");
    assert_eq!(defaults().await, 1);
    assert!(sqlx::query_scalar::<_, bool>("SELECT is_default FROM google_keys WHERE id = $1").bind(k1).fetch_one(&pool).await.unwrap(), "first key is Default");
    // The DB itself refuses a second Default.
    assert!(sqlx::query("UPDATE google_keys SET is_default = true WHERE id = $1").bind(k2).execute(&pool).await.is_err());
    // Duplicate email (any case) refused.
    let dup = add(&pool, boss, "Trùng", &key_json("ONE@fake.test", &f.uri)).await.unwrap_err();
    assert!(dup.contains("đã có"), "{dup}");

    set_app_key(&pool, boss, GoogleApp::HoSo, Some(k2)).await.unwrap();
    assert_eq!(email_for(App::HoSo).as_deref(), Some("two@fake.test"));
    assert_eq!(email_for(App::Maintenance).as_deref(), Some("one@fake.test"));
    assert_eq!(email_for(App::SuaChua).as_deref(), Some("one@fake.test"));
    let picks = app_picks(&pool).await.unwrap();
    assert_eq!(apps_using(k2, false, &picks), vec![GoogleApp::HoSo]);
    assert_eq!(apps_using(k1, true, &picks).len(), 5);

    // Default key cannot go while others exist.
    let e = delete(&pool, boss, k1).await.unwrap_err();
    assert_eq!(e, "Đặt khóa khác làm Mặc định trước.");
    // Deleting a key an app uses sends the app back to Default.
    delete(&pool, boss, k2).await.unwrap();
    assert_eq!(email_for(App::HoSo).as_deref(), Some("one@fake.test"));
    assert_eq!(count(&pool, "SELECT count(*) FROM app_google_keys WHERE key_id IS NOT NULL").await, 0);
    // Only one key left: it is Default; moving Default then deleting the old one.
    assert_eq!(defaults().await, 1);
    let k3 = add(&pool, boss, "Ba", &key_json("three@fake.test", &f.uri)).await.unwrap();
    set_default(&pool, boss, k3).await.unwrap();
    assert_eq!(defaults().await, 1);
    assert_eq!(email_for(App::Maintenance).as_deref(), Some("three@fake.test"));
    delete(&pool, boss, k1).await.unwrap();
    assert!(sqlx::query_scalar::<_, bool>("SELECT is_default FROM google_keys WHERE id = $1").bind(k3).fetch_one(&pool).await.unwrap());
    // Rename and clear pick.
    rename(&pool, boss, k3, "  Ba mới ").await.unwrap();
    assert!(rename(&pool, boss, k3, "   ").await.is_err());
    set_app_key(&pool, boss, GoogleApp::HoSo, Some(k3)).await.unwrap();
    set_app_key(&pool, boss, GoogleApp::HoSo, None).await.unwrap();
    // The change log: add K1,K2,K3 (3) + pick (1) + delete K2 (1) + set default (1) + delete K1 (1) + rename (1) + pick x2 (2) = 10.
    let rows = count(&pool, "SELECT count(*) FROM maintenance_history WHERE entity_type IN ('google_key', 'app_google_key')").await;
    assert_eq!(rows, 10);
    // Nothing in the log or in the listing contains key material.
    let leaked = count(
        &pool,
        "SELECT count(*) FROM maintenance_history WHERE summary ILIKE '%PRIVATE KEY%' OR before_data::text ILIKE '%PRIVATE KEY%' \
         OR after_data::text ILIKE '%PRIVATE KEY%' OR before_data::text ILIKE '%private_key%' OR after_data::text ILIKE '%private_key%' \
         OR after_data::text ILIKE '%key_json%'",
    )
    .await;
    assert_eq!(leaked, 0);
    let listing = format!("{:?}", list(&pool).await.unwrap());
    assert!(!listing.contains("PRIVATE KEY") && !listing.contains("private_key"));
    assert_eq!(crate::api::settings::audit_entity_types("settings").len(), 4);
    clear_for_test();
}

#[tokio::test]
async fn token_status_counts_failures_and_recovers() {
    let Some(pool) = fresh_pool().await else { return };
    let ok = fake("ok", 0).await;
    let boss = admin(&pool).await;
    let id = add(&pool, boss, "Chính", &key_json("main@fake.test", &ok.uri)).await.unwrap();
    // Point the saved key at a failing endpoint (3 refusals, then OK).
    let bad = fake("bad", 3).await;
    sqlx::query("UPDATE google_keys SET key_json = $2 WHERE id = $1").bind(id).bind(key_json("main@fake.test", &bad.uri)).execute(&pool).await.unwrap();
    load_all(&pool).await.unwrap();
    let client = reqwest::Client::new();
    let mut since: Option<String> = None;
    for n in 1..=3 {
        assert_eq!(access_token_scoped(&client, App::Maintenance, "s").await.unwrap_err(), SheetError::BadKey);
        let (err, fails, s): (Option<String>, i32, Option<String>) =
            sqlx::query_as("SELECT last_error, fail_count, error_since::text FROM google_keys WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
        assert_eq!(fails, n);
        let err = err.unwrap();
        assert!(err.contains("invalid_grant") && err.chars().count() <= 300, "{err}");
        if let Some(first) = &since {
            assert_eq!(Some(first), s.as_ref(), "error_since keeps the first moment");
        }
        since = s;
    }
    assert_eq!(access_token_scoped(&client, App::Maintenance, "s").await.unwrap(), "tok-bad");
    let (err, fails, since, ok_at): (Option<String>, i32, Option<String>, Option<String>) =
        sqlx::query_as("SELECT last_error, fail_count, error_since::text, last_ok_at::text FROM google_keys WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    assert!(err.is_none() && since.is_none() && ok_at.is_some());
    assert_eq!(fails, 0);
    // A second success within 5 minutes does not write again.
    let before: String = sqlx::query_scalar("SELECT last_ok_at::text FROM google_keys WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    access_token_scoped(&client, App::Maintenance, "s").await.unwrap();
    let after: String = sqlx::query_scalar("SELECT last_ok_at::text FROM google_keys WHERE id = $1").bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!(before, after);
    clear_for_test();
}

#[tokio::test]
async fn add_refused_by_google_saves_nothing() {
    let Some(pool) = fresh_pool().await else { return };
    let bad = fake("bad", 1000).await;
    let boss = admin(&pool).await;
    let e = add(&pool, boss, "Hỏng", &key_json("x@fake.test", &bad.uri)).await.unwrap_err();
    assert!(e.contains("invalid_grant"), "{e}");
    assert_eq!(count(&pool, "SELECT count(*) FROM google_keys").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM maintenance_history WHERE entity_type = 'google_key'").await, 0);
    // preview: each reason in Vietnamese.
    for (raw, want) in [
        ("", "JSON"),
        (r#"{"type":"user"}"#, "Service Account"),
        (r#"{"type":"service_account","client_email":"a@b"}"#, "private_key"),
        (r#"{"type":"service_account","private_key":"x"}"#, "client_email"),
        (r#"{"type":"service_account","private_key":"x","client_email":"a@b","token_uri":"https://evil.example/token"}"#, "token_uri"),
    ] {
        let e = preview(&pool, raw, None).await.unwrap_err();
        assert!(e.contains(want), "{raw}: {e}");
    }
    let ok = fake("ok", 0).await;
    assert_eq!(preview(&pool, &key_json("y@fake.test", &ok.uri), None).await.unwrap(), "y@fake.test");
    let id = add(&pool, boss, "Thật", &key_json("y@fake.test", &ok.uri)).await.unwrap();
    assert!(preview(&pool, &key_json("y@fake.test", &ok.uri), None).await.unwrap_err().contains("đã có"));
    assert!(preview(&pool, &key_json("y@fake.test", &ok.uri), Some(id)).await.is_ok(), "replacing the same key may keep its email");
    // Replace refused by Google: nothing changes.
    let e = replace(&pool, boss, id, &key_json("z@fake.test", &bad.uri)).await.unwrap_err();
    assert!(e.contains("invalid_grant"));
    assert_eq!(email_for(App::Maintenance).as_deref(), Some("y@fake.test"));
    // check() on a saved key records the result.
    assert!(check(&pool, id).await.is_ok());
    clear_for_test();
}

#[tokio::test]
async fn replacing_a_key_drops_the_old_token_stamp() {
    let Some(pool) = fresh_pool().await else { return };
    let a = fake("A", 0).await;
    let b = fake("B", 0).await;
    let boss = admin(&pool).await;
    let id = add(&pool, boss, "Hồ sơ", &key_json("hs@fake.test", &a.uri)).await.unwrap();
    set_app_key(&pool, boss, GoogleApp::HoSo, Some(id)).await.unwrap();
    let client = reqwest::Client::new();
    assert_eq!(access_token_scoped(&client, App::HoSo, "s").await.unwrap(), "tok-A");
    let stamp1 = key_stamp(App::HoSo).unwrap();
    replace(&pool, boss, id, &key_json("hs2@fake.test", &b.uri)).await.unwrap();
    let stamp2 = key_stamp(App::HoSo).unwrap();
    assert_eq!(stamp1.0, stamp2.0);
    assert_eq!(stamp2.1, stamp1.1 + 1, "version goes up so cached tokens are dropped");
    assert_eq!(access_token_scoped(&client, App::HoSo, "s").await.unwrap(), "tok-B");
    assert_eq!(email_for(App::HoSo).as_deref(), Some("hs2@fake.test"));
    clear_for_test();
}
