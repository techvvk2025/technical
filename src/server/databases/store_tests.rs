//! PG tests of the database list. Need TEST_DATABASE_URL (they DROP SCHEMA public: throwaway database only, run with
//! `--test-threads=1`) and TEST_EXTRA_DATABASE_URL (a second database on a server that answers; it is only read).

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::*;

async fn fresh_pool() -> Option<(PgPool, String)> {
    let (Ok(url), Ok(extra)) = (std::env::var("TEST_DATABASE_URL"), std::env::var("TEST_EXTRA_DATABASE_URL")) else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL / TEST_EXTRA_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    crate::server::db::run_migrations(&pool).await.expect("chạy migration");
    std::env::set_var("DATABASE_URL", &url);
    Some((pool, extra))
}

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'Quản trị', 'x', 'ADMIN') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn add_rename_check_delete() {
    let Some((pool, extra)) = fresh_pool().await else { return };
    let me = admin(&pool).await;

    // the main database itself is refused
    let main = std::env::var("TEST_DATABASE_URL").unwrap();
    assert!(add(&pool, Some(me), "Chính lần 2", &main).await.unwrap_err().contains("database chính"));
    // a server that does not answer is not saved, and the message does not echo the address
    let dead = "postgresql://chu:matkhau-bi-mat@127.0.0.1:1/khong_co";
    let err = add(&pool, Some(me), "Chết", dead).await.unwrap_err();
    assert!(!err.contains("matkhau-bi-mat"), "{err}");
    assert!(list(&pool).await.unwrap().is_empty());

    let msg = add(&pool, Some(me), "  Neon phụ ", &extra).await.unwrap();
    assert!(msg.contains("Neon phụ"));
    let rows = list(&pool).await.unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.name, "Neon phụ");
    assert!(row.used_bytes.unwrap() > 0 && !row.last_ok_at.is_empty() && row.last_error.is_empty());
    assert_eq!(row.added_by_name, "Quản trị");

    // same address again (also with another password) is refused
    assert!(add(&pool, Some(me), "Lần 2", &extra).await.unwrap_err().contains("Neon phụ"));
    // same name is refused
    assert!(rename(&pool, Some(me), row.id, "neon PHỤ").await.is_ok());
    assert!(rename(&pool, Some(me), row.id, "  ").await.is_err());

    assert!(check(&pool, row.id).await.is_ok());
    // wait: default 15, range 5..=120, per database and for the main one
    assert_eq!(row.timeout_secs, 15);
    assert!(set_timeout(&pool, Some(me), Some(row.id), 4).await.is_err());
    assert!(set_timeout(&pool, Some(me), Some(row.id), 30).await.is_ok());
    assert_eq!(list(&pool).await.unwrap()[0].timeout_secs, 30);
    assert_eq!(main_timeout(&pool).await, 15);
    assert!(set_timeout(&pool, Some(me), None, 121).await.is_err());
    assert!(set_timeout(&pool, Some(me), None, 45).await.is_ok());
    assert_eq!(main_timeout(&pool).await, 45);
    assert!(set_timeout(&pool, Some(me), None, 45).await.unwrap().contains("không đổi"));
    // address goes bad: check stores the error, keeps the last good time
    sqlx::query("UPDATE data_databases SET url = $2 WHERE id = $1").bind(row.id).bind(dead).execute(&pool).await.unwrap();
    assert!(check(&pool, row.id).await.is_err());
    let r = &list(&pool).await.unwrap()[0];
    assert!(!r.last_error.is_empty() && !r.error_since.is_empty() && !r.last_ok_at.is_empty());
    assert!(!r.last_error.contains("matkhau-bi-mat"));

    // stale refresh runs without panicking and rescans
    sqlx::query("UPDATE data_databases SET scanned_at = now() - interval '2 hours'").execute(&pool).await.unwrap();
    refresh_stale(&pool).await;
    let fresh: bool = sqlx::query_scalar("SELECT scanned_at > now() - interval '1 minute' FROM data_databases").fetch_one(&pool).await.unwrap();
    assert!(fresh);

    assert!(delete(&pool, Some(me), row.id).await.is_ok());
    assert!(delete(&pool, Some(me), row.id).await.is_err());
    assert!(list(&pool).await.unwrap().is_empty());

    // audit: create, rename, 2 waits, delete; never the address or the password
    let audit: Vec<(String, String)> = sqlx::query_as(
        "SELECT action, summary || coalesce(before_data::text,'') || coalesce(after_data::text,'') FROM maintenance_history \
         WHERE entity_type = 'database' ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(audit.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(), ["CREATE", "UPDATE", "UPDATE", "UPDATE", "DELETE"]);
    assert!(audit.iter().all(|(_, t)| !t.contains("postgres") && !t.contains("matkhau")));
}

#[tokio::test]
async fn rename_groups() {
    use crate::server::databases::groups;
    let Some((pool, _)) = fresh_pool().await else { return };
    let me = admin(&pool).await;
    assert!(groups::rename(&pool, Some(me), "tiec", "Tiệc cưới").await.is_ok());
    assert_eq!(groups::names(&pool).await.unwrap().get("tiec").map(String::as_str), Some("Tiệc cưới"));
    assert!(groups::rename(&pool, Some(me), "ho_so", "tiệc CƯỚI").await.is_err());
    assert!(groups::rename(&pool, Some(me), "he_thong", "Khác").await.is_err());
    assert!(groups::rename(&pool, Some(me), "khong_co", "X").await.is_err());
    // back to the default name removes the row
    assert!(groups::rename(&pool, Some(me), "tiec", "Tiệc").await.unwrap().contains("tên gốc"));
    assert!(groups::names(&pool).await.unwrap().is_empty());
    let sizes = groups::table_sizes(&pool).await.unwrap();
    assert!(sizes["equipment"] > 0 && sizes["_sqlx_migrations"] > 0);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'data_group' AND action = 'UPDATE'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}
