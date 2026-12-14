//! Migration behaviour when the database is ahead of the code, on a real PostgreSQL.
//! Skipped (passes) without TEST_DATABASE_URL. It DROPS and recreates schema `public`: point it at a scratch DB only.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::db;
use sqlx::postgres::PgPoolOptions;
use sqlx::migrate::MigrateError;

#[tokio::test]
async fn migration_ahead_flow() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await.expect("kết nối database thử");

    // TC-01: empty DB -> all migrations applied, nothing unknown
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    assert_eq!(db::run_migrations(&pool).await.unwrap(), Vec::<i64>::new());
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations").fetch_one(&pool).await.unwrap();
    assert!(total >= 22, "expected at least 22 migrations, got {total}");

    // TC-02: DB ahead of code -> reported, not an error
    sqlx::query("INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES (9999, 'future', true, '\\x00', 0)")
        .execute(&pool).await.unwrap();
    assert_eq!(db::run_migrations(&pool).await.unwrap(), vec![9999]);

    // TC-03: checksum mismatch still fails
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version = 9999").execute(&pool).await.unwrap();
    sqlx::query("UPDATE _sqlx_migrations SET checksum = '\\x01' WHERE version = 1").execute(&pool).await.unwrap();
    assert!(matches!(db::run_migrations(&pool).await, Err(MigrateError::VersionMismatch(1))));

    // sqlx leaves its advisory lock on the pooled connection after an error; use a fresh pool for the next phase.
    pool.close().await;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await.expect("kết nối database thử");

    // TC-04: dirty migration still fails
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.unwrap();
    sqlx::query("UPDATE _sqlx_migrations SET success = false WHERE version = 22").execute(&pool).await.unwrap();
    assert!(matches!(db::run_migrations(&pool).await, Err(MigrateError::Dirty(22))));
}
