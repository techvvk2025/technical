//! Equipment list, filter options and writes (type = "Loại") against a real PostgreSQL.
//! Skipped (passes) without TEST_DATABASE_URL. This test DROPS and recreates schema `public` of that database,
//! so point it at a scratch database only, and run with `--test-threads=1`.
#![cfg(feature = "ssr")]

use maintenance_dashboard::api::equipment::{EquipmentFilter, EquipmentInput};
use maintenance_dashboard::api::export::ExportParams;
use maintenance_dashboard::server::equipment::{self, ServiceError};
use maintenance_dashboard::server::export::data;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn admin(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) VALUES ('eqpg', 'Tester', 'x', 'ADMIN') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn device(pool: &PgPool, code: &str, group: &str, type_label: Option<&str>, hidden: bool) {
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, type_label, location, frequency_label, frequency_months, deleted_at) \
         VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = $3), $4, 'Tầng 3', '6 tháng', 6, \
                 CASE WHEN $5 THEN now() END)",
    )
    .bind(code)
    .bind(format!("Thiết bị {code}"))
    .bind(group)
    .bind(type_label)
    .bind(hidden)
    .execute(pool)
    .await
    .unwrap();
}

fn input(code: &str, type_label: &str) -> EquipmentInput {
    EquipmentInput {
        code: code.into(),
        name: format!("Mới {code}"),
        group: "ÂM THANH".into(),
        type_label: type_label.into(),
        location: String::new(),
        model_code: String::new(),
        frequency_label: "6 tháng".into(),
    }
}

#[tokio::test]
async fn equipment_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("connect scratch database");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("run migrations");

    let actor = admin(&pool).await;
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH'), ('ĐIỆN')").execute(&pool).await.unwrap();
    // 31 visible AMPLY/LOA devices (2 pages of 30), plus NULL / blank / hidden-only types.
    for i in 1..=20 {
        device(&pool, &format!("T{i:04}"), "ÂM THANH", Some("LOA FULL"), false).await;
    }
    for i in 21..=31 {
        device(&pool, &format!("T{i:04}"), "ĐIỆN", Some("AMPLY"), false).await;
    }
    device(&pool, "T0032", "ÂM THANH", None, false).await;
    device(&pool, "T0033", "ÂM THANH", Some("  "), false).await;
    device(&pool, "T0034", "ÂM THANH", Some("ẨN-X"), true).await;

    // 1. Filter options: distinct, no NULL/blank, no hidden-only type, alphabetical.
    let options = equipment::filter_options(&pool).await.unwrap();
    assert_eq!(options.types, vec!["AMPLY".to_string(), "LOA FULL".to_string()]);

    // 2. List: type filter (+ group), counts, paging, clamping, sort by type.
    let all = equipment::list(&pool, &EquipmentFilter::default()).await.unwrap();
    assert_eq!(all.total, 33);
    assert_eq!(all.items.len(), 30);
    assert_eq!(all.filter.page_size, 30);
    let f = EquipmentFilter { type_label: "AMPLY".into(), ..Default::default() };
    let amply = equipment::list(&pool, &f).await.unwrap();
    assert_eq!(amply.total, 11);
    assert!(amply.items.iter().all(|r| r.type_label.as_deref() == Some("AMPLY")));
    let f = EquipmentFilter { type_label: "AMPLY".into(), group: "ÂM THANH".into(), ..Default::default() };
    assert_eq!(equipment::list(&pool, &f).await.unwrap().total, 0);
    let f = EquipmentFilter { page: 99, ..Default::default() };
    let last = equipment::list(&pool, &f).await.unwrap();
    assert_eq!((last.page, last.filter.page, last.items.len()), (2, 2, 3));
    let f = EquipmentFilter { sort: "type".into(), ..Default::default() };
    let sorted = equipment::list(&pool, &f).await.unwrap();
    let codes: Vec<&str> = sorted.items.iter().map(|r| r.code.as_str()).take(3).collect();
    // NULL and blank first (ordered by code), then AMPLY, then LOA FULL.
    assert_eq!(codes, vec!["T0032", "T0033", "T0021"]);
    let f = EquipmentFilter { sort: "type".into(), desc: true, ..Default::default() };
    assert_eq!(equipment::list(&pool, &f).await.unwrap().items[0].code, "T0001");

    // 3. Create: known type ok and logged; unknown/empty type rejected without a new row.
    let code = equipment::create(&pool, actor, &input("n0001", "AMPLY")).await.unwrap();
    assert_eq!(code, "N0001");
    let stored: Option<String> = sqlx::query_scalar("SELECT type_label FROM equipment WHERE code = 'N0001'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored.as_deref(), Some("AMPLY"));
    let logged: Option<String> = sqlx::query_scalar(
        "SELECT after_data->>'type_label' FROM maintenance_history WHERE action = 'CREATE' ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(logged.as_deref(), Some("AMPLY"));
    for bad in ["KHONG-CO", "ẨN-X", ""] {
        let err = equipment::create(&pool, actor, &input("N0002", bad)).await.unwrap_err();
        assert!(matches!(err, ServiceError::Invalid(_)), "type {bad:?}");
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM equipment WHERE code = 'N0002'").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0);

    // 4. Update: type change logged; unknown type rejected; stale version conflicts.
    let (id, version): (Uuid, i64) = sqlx::query_as(
        "SELECT id, (extract(epoch from updated_at) * 1000000)::bigint FROM equipment WHERE code = 'N0001'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let err = equipment::update(&pool, actor, id, version, &input("N0001", "KHONG-CO")).await.unwrap_err();
    assert!(matches!(err, ServiceError::Invalid(_)));
    let still: Option<String> = sqlx::query_scalar("SELECT type_label FROM equipment WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(still.as_deref(), Some("AMPLY"));
    equipment::update(&pool, actor, id, version, &input("N0001", "LOA FULL")).await.unwrap();
    let summary: String = sqlx::query_scalar(
        "SELECT summary FROM maintenance_history WHERE action = 'UPDATE' ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(summary.contains("loại"), "summary: {summary}");
    let err = equipment::update(&pool, actor, id, version, &input("N0001", "AMPLY")).await.unwrap_err();
    assert!(matches!(err, ServiceError::Conflict(_)));

    // 6. Export honours the type filter.
    let p = ExportParams { type_label: "LOA FULL".into(), ..Default::default() };
    let table = data::equipment(&pool, &p).await.unwrap();
    assert_eq!(table.rows.len(), 21);
    assert!(table.rows.iter().all(|r| r[5] == "LOA FULL"));

    // 5. Hiding the last device of a type removes it from the options.
    let id: Uuid = sqlx::query_scalar("SELECT id FROM equipment WHERE code = 'T0032'").fetch_one(&pool).await.unwrap();
    sqlx::query("UPDATE equipment SET type_label = 'SOLO' WHERE id = $1").bind(id).execute(&pool).await.unwrap();
    assert!(equipment::filter_options(&pool).await.unwrap().types.contains(&"SOLO".to_string()));
    let version: i64 = sqlx::query_scalar("SELECT (extract(epoch from updated_at) * 1000000)::bigint FROM equipment WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    equipment::hide(&pool, actor, id, version).await.unwrap();
    assert!(!equipment::filter_options(&pool).await.unwrap().types.contains(&"SOLO".to_string()));
}
