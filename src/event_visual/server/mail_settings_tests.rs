//! Tests for the mail settings store. Fake values only; the POP3 server is a local fake (never a real mailbox).
//! PG tests need TEST_DATABASE_URL (they DROP SCHEMA public: throwaway database only, run with `--test-threads=1`).

use super::*;
use crate::event_visual::api::MailSettingsInput;
use sqlx::postgres::PgPoolOptions;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

const FAKE_PASSWORD: &str = "MkGia-218-xyz";

fn cfg() -> MailConfig {
    MailConfig {
        host: "mail.example.test".into(),
        port: 995,
        tls: "ssl".into(),
        user: "box@example.test".into(),
        subject_prefix: DEFAULT_PREFIX.into(),
        initial_days: 7,
        accept_invalid_certs: false,
    }
}

fn input(password: &str) -> MailSettingsInput {
    MailSettingsInput {
        host: "mail.example.test".into(),
        port: 995,
        tls: "ssl".into(),
        user: "box@example.test".into(),
        subject_prefix: DEFAULT_PREFIX.into(),
        initial_days: 7,
        accept_invalid_certs: false,
        password: password.into(),
    }
}

// ---- pure ----

#[test]
fn validate_cases() {
    assert!(validate(&cfg()).is_ok());
    let bad = |f: fn(&mut MailConfig)| {
        let mut c = cfg();
        f(&mut c);
        validate(&c).unwrap_err()
    };
    assert_eq!(bad(|c| c.host = "  ".into()), "Nhập máy chủ.");
    assert_eq!(bad(|c| c.user = "".into()), "Nhập tên đăng nhập.");
    assert_eq!(bad(|c| c.subject_prefix = " ".into()), "Nhập tiền tố tiêu đề.");
    assert_eq!(bad(|c| c.port = 0), "Cổng phải từ 1 đến 65535.");
    assert_eq!(bad(|c| c.tls = "abc".into()), "Bảo mật phải là ssl, starttls hoặc none.");
    assert_eq!(bad(|c| c.initial_days = 0), "Số ngày lấy mail lần đầu phải từ 1 đến 365.");
    assert_eq!(bad(|c| c.initial_days = 366), "Số ngày lấy mail lần đầu phải từ 1 đến 365.");
    // CR/LF would inject POP3 commands
    assert!(bad(|c| c.user = "a\r\nDELE 1".into()).contains("ký tự điều khiển"));
    assert!(bad(|c| c.host = "a\nb".into()).contains("ký tự điều khiển"));
    assert!(bad(|c| c.host = "a b".into()).contains("khoảng trắng"));
}

#[test]
fn port_over_range_is_rejected_before_u16() {
    let mut i = input("x");
    i.port = 70000;
    assert_eq!(input_to_config(&i).unwrap_err(), "Cổng phải từ 1 đến 65535.");
    i.port = 0;
    assert!(input_to_config(&i).is_err());
}

#[test]
fn internal_addresses_are_blocked() {
    use super::super::mail::is_internal_ip;
    for s in [
        "127.0.0.1", "10.1.2.3", "172.16.0.1", "172.31.255.255", "192.168.1.1", "169.254.169.254", "0.0.0.0", "100.64.0.1",
        "255.255.255.255", "224.0.0.1", "::1", "::", "fe80::1", "fc00::1", "fd12::1", "::ffff:127.0.0.1", "::ffff:10.0.0.1",
        // IPv6 carrying an IPv4 address (QA-1-01 TASK-218)
        "64:ff9b::7f00:1", "64:ff9b::a00:1", "64:ff9b::a9fe:a9fe", "64:ff9b::c0a8:101", "64:ff9b:1::1", "::127.0.0.1", "::10.0.0.1",
        "::8.8.8.8", "::2", "2002:7f00:1::1", "2002:a00:1::", "2002:a9fe:a9fe::1", "198.18.0.1", "198.19.255.255", "240.0.0.1",
    ] {
        assert!(is_internal_ip(s.parse().unwrap()), "{s} phải bị chặn");
    }
    for s in ["8.8.8.8", "1.1.1.1", "172.32.0.1", "172.15.0.1", "100.128.0.1", "2606:4700::1111", "64:ff9b::808:808", "2002:808:808::1", "198.17.0.1", "198.20.0.1"] {
        assert!(!is_internal_ip(s.parse().unwrap()), "{s} phải được phép");
    }
}

#[test]
fn timeout_errors_are_readable() {
    use super::super::mail::io_message;
    for k in [std::io::ErrorKind::WouldBlock, std::io::ErrorKind::TimedOut] {
        assert_eq!(io_message(&std::io::Error::from(k)), "Hết thời gian chờ (máy chủ mail không trả lời)");
    }
    assert!(!io_message(&std::io::Error::from(std::io::ErrorKind::ConnectionReset)).is_empty());
}

// ---- fake POP3 server ----

/// Accepts any number of connections. Replies +OK to PASS only when it equals `pass`.
fn fake_pop3(pass: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let l2 = log.clone();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut s) = conn else { break };
            let log = l2.clone();
            std::thread::spawn(move || {
                let mut r = BufReader::new(s.try_clone().unwrap());
                s.write_all(b"+OK fake POP3 ready\r\n").ok();
                loop {
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap_or(0) == 0 {
                        break;
                    }
                    let line = line.trim().to_string();
                    let up = line.to_uppercase();
                    // never keep the password in the recorded log
                    log.lock().unwrap().push(if up.starts_with("PASS") { "PASS ***".into() } else { line.clone() });
                    if up.starts_with("USER") {
                        s.write_all(b"+OK\r\n").ok();
                    } else if up.starts_with("PASS") {
                        let ok = line[4..].trim() == pass;
                        s.write_all(if ok { b"+OK logged in\r\n".as_slice() } else { b"-ERR invalid password\r\n".as_slice() }).ok();
                    } else if up == "STAT" {
                        s.write_all(b"+OK 2 320\r\n").ok();
                    } else if up == "UIDL" {
                        s.write_all(b"+OK\r\n.\r\n").ok();
                    } else if up == "QUIT" {
                        s.write_all(b"+OK bye\r\n").ok();
                        break;
                    } else {
                        s.write_all(b"-ERR unknown\r\n").ok();
                    }
                }
            });
        }
    });
    (port, log)
}

fn closed_port() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

fn fake_cfg(port: u16, password: &str) -> super::super::mail::Config {
    super::super::mail::to_config(
        MailConfig { host: "127.0.0.1".into(), port, tls: "none".into(), user: "u".into(), subject_prefix: DEFAULT_PREFIX.into(), initial_days: 7, accept_invalid_certs: false },
        password.into(),
    )
}

#[test]
fn check_blocking_against_fake_server() {
    use super::super::mail::check_blocking;
    let (port, log) = fake_pop3(FAKE_PASSWORD);
    assert_eq!(check_blocking(&fake_cfg(port, FAKE_PASSWORD)).unwrap(), "2 thư");
    let err = check_blocking(&fake_cfg(port, "wrong")).unwrap_err();
    assert!(err.starts_with("Đăng nhập mail thất bại (server trả lời: invalid password)"), "{err}");
    assert!(err.contains("Cài đặt → E. Cài đặt server"));
    assert!(!err.contains("wrong"), "lỗi không được chứa mật khẩu đã gửi");
    let err = check_blocking(&fake_cfg(closed_port(), "x")).unwrap_err();
    assert!(err.starts_with("Không kết nối được mail server (127.0.0.1:"), "{err}");
    let cmds = log.lock().unwrap().clone();
    for c in &cmds {
        let w = c.split_whitespace().next().unwrap_or("").to_uppercase();
        assert!(["USER", "PASS", "STAT", "QUIT"].contains(&w.as_str()), "lệnh không được phép: {c}");
    }
    assert!(cmds.iter().any(|c| c == "STAT"));
}

#[test]
fn endless_greeting_line_is_cut() {
    // RV-1-03 TASK-218: a server that never ends its status line must not make us buffer without limit
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let junk = vec![b'x'; 64 * 1024];
            let _ = s.write_all(b"+OK ");
            let _ = s.write_all(&junk);
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
    });
    let err = super::super::mail::check_blocking(&fake_cfg(port, "x")).unwrap_err();
    assert!(err.contains("dòng quá dài"), "{err}");
}

// ---- PG ----

async fn fresh_pool() -> Option<PgPool> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    crate::server::db::run_migrations(&pool).await.expect("chạy migration");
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

#[tokio::test]
async fn save_keeps_or_replaces_password_and_never_logs_it() {
    let Some(pool) = fresh_pool().await else { return };
    let boss = admin(&pool).await;
    // first save needs a password
    assert_eq!(save(&pool, Some(boss), &input("")).await.unwrap_err(), "Nhập mật khẩu hộp thư.");
    save(&pool, Some(boss), &input(FAKE_PASSWORD)).await.unwrap();
    let secret = |pool: PgPool| async move { sqlx::query_scalar::<_, String>("SELECT secret FROM server_settings WHERE kind='mail'").fetch_one(&pool).await.unwrap() };
    assert_eq!(secret(pool.clone()).await, FAKE_PASSWORD);
    // empty password keeps the old one, other fields change
    let mut i = input("");
    i.host = "other.example.test".into();
    save(&pool, Some(boss), &i).await.unwrap();
    assert_eq!(secret(pool.clone()).await, FAKE_PASSWORD);
    assert_eq!(load(&pool).await.unwrap().unwrap().0.host, "other.example.test", "đọc thẳng database, không nhớ tạm");
    // a new password replaces
    save(&pool, Some(boss), &input("MkGia-218-moi")).await.unwrap();
    assert_eq!(secret(pool.clone()).await, "MkGia-218-moi");
    // invalid input is refused, nothing changes
    let mut bad = input("zzz");
    bad.port = 0;
    assert!(save(&pool, Some(boss), &bad).await.is_err());
    assert_eq!(secret(pool.clone()).await, "MkGia-218-moi");

    // change log: 3 rows (CREATE, UPDATE, UPDATE), password_changed false only for the 2nd, no password anywhere
    let rows: Vec<(String, serde_json::Value)> =
        sqlx::query_as("SELECT action, after_data FROM maintenance_history WHERE entity_type = 'mail_server' ORDER BY created_at")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["CREATE", "UPDATE", "UPDATE"]);
    assert_eq!(rows.iter().map(|r| r.1["password_changed"].as_bool().unwrap()).collect::<Vec<_>>(), [true, false, true]);
    for pw in [FAKE_PASSWORD, "MkGia-218-moi"] {
        assert_eq!(count(&pool, &format!("SELECT count(*) FROM maintenance_history WHERE before_data::text LIKE '%{pw}%' OR after_data::text LIKE '%{pw}%' OR summary LIKE '%{pw}%'")).await, 0);
    }
}

#[tokio::test]
async fn view_has_no_password_and_save_resets_the_check() {
    let Some(pool) = fresh_pool().await else { return };
    let v = view(&pool).await.unwrap();
    assert!(!v.configured && !v.has_password);
    save(&pool, None, &input(FAKE_PASSWORD)).await.unwrap();
    let at = load_stamped(&pool).await.unwrap().unwrap().2;
    assert!(record_check(&pool, true, "Kết nối được (2 thư trong hộp thư)", at).await);
    let v = view(&pool).await.unwrap();
    assert!(v.configured && v.has_password);
    assert_eq!(v.last_check_ok, Some(true));
    assert_eq!(v.last_check_label.len(), 16, "dd/mm/yyyy HH:MM");
    assert!(!format!("{v:?}").contains(FAKE_PASSWORD));
    save(&pool, None, &input("")).await.unwrap();
    let v = view(&pool).await.unwrap();
    assert_eq!((v.last_check_ok, v.last_check_label.as_str()), (None, ""), "lưu xong về 'Chưa kiểm tra'");
}

#[tokio::test]
async fn late_check_result_does_not_overwrite_a_newer_config() {
    let Some(pool) = fresh_pool().await else { return };
    save(&pool, None, &input(FAKE_PASSWORD)).await.unwrap();
    let old_at = load_stamped(&pool).await.unwrap().unwrap().2;
    // the Admin saves a new config while the old one is still being checked
    let mut i = input("");
    i.host = "new.example.test".into();
    save(&pool, None, &i).await.unwrap();
    assert!(!record_check(&pool, true, "kết quả của cấu hình cũ", old_at).await, "kết quả cũ phải bị bỏ");
    let v = view(&pool).await.unwrap();
    assert_eq!((v.last_check_ok, v.last_check_label.as_str()), (None, ""), "cấu hình mới vẫn 'Chưa kiểm tra'");
    let new_at = load_stamped(&pool).await.unwrap().unwrap().2;
    assert!(record_check(&pool, true, "ok", new_at).await);
    assert_eq!(view(&pool).await.unwrap().last_check_ok, Some(true));
}

/// Scan + check go through the global pool, so they live in ONE test (one runtime).
#[tokio::test]
async fn scan_and_check_use_the_database_config() {
    let Some(pool) = fresh_pool().await else { return };
    crate::server::db::init_pool(pool.clone());
    let msg = |r: Result<crate::event_visual::api::ScanReport, leptos::prelude::ServerFnError>| r.err().map(|e| e.to_string()).unwrap_or_default();
    // no row => friendly error, no panic
    let e = msg(super::super::mail::scan(String::new(), None).await);
    assert!(e.contains("Chưa cấu hình mail — mở tab Cài đặt → E. Cài đặt server."), "{e}");
    assert_eq!(super::super::mail::check_connection().await, (false, "Chưa cấu hình mail.".to_string()));

    let (port, log) = fake_pop3(FAKE_PASSWORD);
    let mut i = input(FAKE_PASSWORD);
    i.host = "127.0.0.1".into();
    i.port = port as u32;
    i.tls = "none".into();
    save(&pool, None, &i).await.unwrap();
    let r = super::super::mail::scan(String::new(), None).await;
    assert_eq!(r.unwrap().mails_found, 0, "quét bằng cấu hình trong database");

    let (ok, m) = super::super::mail::check_connection().await;
    assert!(ok && m.starts_with("Kết nối được"), "{m}");
    assert_eq!(view(&pool).await.unwrap().last_check_ok, Some(true));
    assert!(!log.lock().unwrap().iter().any(|c| c.to_uppercase().starts_with("RETR") || c.to_uppercase().starts_with("DELE") || c.to_uppercase().starts_with("TOP")));

    // wrong password => failure saved, message has no password
    let mut wrong = i.clone();
    wrong.password = "MkGia-218-sai".into();
    save(&pool, None, &wrong).await.unwrap();
    let (ok, m) = super::super::mail::check_connection().await;
    assert!(!ok && m.starts_with("Đăng nhập mail thất bại"), "{m}");
    assert!(!m.contains("MkGia-218-sai"));
    let v = view(&pool).await.unwrap();
    assert_eq!(v.last_check_ok, Some(false));
    assert!(v.last_check_message.starts_with("Đăng nhập mail thất bại"));
}
