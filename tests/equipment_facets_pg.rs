//! Conditional filter boxes of the equipment list (TASK-211) against a real PostgreSQL.
//! Skipped (passes) without TEST_DATABASE_URL. DROPS and recreates schema `public`: scratch database only,
//! run with `--test-threads=1`.
#![cfg(feature = "ssr")]

use maintenance_dashboard::api::equipment::EquipmentFilter;
use maintenance_dashboard::server::equipment;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

async fn device(pool: &PgPool, code: &str, name: &str, group: &str, ty: Option<&str>, loc: Option<&str>, freq: &str, months: Option<i32>, hidden: bool) {
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, type_label, location, frequency_label, frequency_months, deleted_at) \
         VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = $3), $4, $5, $6, $7, CASE WHEN $8 THEN now() END)",
    )
    .bind(code)
    .bind(name)
    .bind(group)
    .bind(ty)
    .bind(loc)
    .bind(freq)
    .bind(months)
    .bind(hidden)
    .execute(pool)
    .await
    .unwrap();
}

fn srt(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[tokio::test]
async fn equipment_facets_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("connect scratch database");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("run migrations");
    // Migrations may seed groups: start from a known set (one group has no device, one only a hidden device)
    sqlx::raw_sql("DELETE FROM equipment_groups").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện'), ('Ánh sáng'), ('Nước'), ('Rỗng'), ('Ẩn')")
        .execute(&pool)
        .await
        .unwrap();

    device(&pool, "A1", "Máy lạnh", "Điện", Some("Điện lạnh"), Some("P1"), "6 tháng", Some(6), false).await;
    device(&pool, "A2", "Bơm chìm", "Điện", Some("Bơm"), Some("P2"), "3 tháng", Some(3), false).await;
    device(&pool, "A3", "Đèn sảnh", "Ánh sáng", Some("Đèn"), Some("P1"), "1 năm", Some(12), false).await;
    device(&pool, "A4", "Van", "Nước", None, None, "6 tháng", Some(6), false).await;
    device(&pool, "A5", "Cũ", "Ẩn", Some("Cũ"), Some("P9"), "1 năm", Some(12), true).await;

    // Valid "no number of months" frequency (sheet sync writes it for an empty cell): NULL months, NULL type/location
    device(&pool, "A6", "Chưa rõ", "Nước", None, None, "Chưa đặt", None, false).await;

    let f = |g: &str, t: &str, l: &str, q: &str, search: &str| EquipmentFilter {
        group: g.into(),
        type_label: t.into(),
        location: l.into(),
        frequency: q.into(),
        search: search.into(),
        ..Default::default()
    };

    // (5) no filter: every value that has a visible row; no empty group, no hidden-only group/type/location
    let r = equipment::list(&pool, &EquipmentFilter::default()).await.unwrap().facets;
    let mut want = s(&["Điện", "Ánh sáng", "Nước"]);
    want.sort();
    assert_eq!(srt(r.groups), want);
    assert_eq!(srt(r.types), srt(s(&["Bơm", "Điện lạnh", "Đèn"])));
    assert_eq!(r.locations, s(&["P1", "P2"]));
    assert_eq!(r.frequencies, s(&["3 tháng", "6 tháng", "1 năm", "Chưa đặt"]));

    // (1) type = Điện lạnh: groups/locations/frequencies shrink, the type box does not filter itself
    let r = equipment::list(&pool, &f("", "Điện lạnh", "", "", "")).await.unwrap().facets;
    assert_eq!(r.groups, s(&["Điện"]));
    assert_eq!(r.locations, s(&["P1"]));
    assert_eq!(r.frequencies, s(&["6 tháng"]));
    assert_eq!(srt(r.types), srt(s(&["Bơm", "Điện lạnh", "Đèn"])));

    // (2) reverse direction: group = Ánh sáng
    let r = equipment::list(&pool, &f("Ánh sáng", "", "", "", "")).await.unwrap().facets;
    assert_eq!(r.types, s(&["Đèn"]));
    assert_eq!(r.groups.len(), 3);

    // search applies to every box
    let r = equipment::list(&pool, &f("", "", "", "", "bơm")).await.unwrap().facets;
    assert_eq!(r.locations, s(&["P2"]));
    assert_eq!(r.groups, s(&["Điện"]));

    // (4) selected value with no rows is not in the list (the FilterBox appends it); rows empty
    let rows = equipment::list(&pool, &f("Nước", "", "", "", "zzz")).await.unwrap();
    assert_eq!(rows.total, 0);
    assert!(rows.facets.groups.is_empty());
    // 'Nước' has no type: type box empty when group = Nước
    let r = equipment::list(&pool, &f("Nước", "", "", "", "")).await.unwrap().facets;
    assert!(r.types.is_empty() && r.locations.is_empty());
    assert_eq!(r.frequencies, s(&["6 tháng", "Chưa đặt"]));

    // table result unchanged by facets: paging/total same as before
    let all = equipment::list(&pool, &EquipmentFilter::default()).await.unwrap();
    assert_eq!(all.total, 5);
    // total/paging come from the same statement as the facets: filtered totals agree with the rows
    let nuoc = equipment::list(&pool, &f("Nước", "", "", "", "")).await.unwrap();
    assert_eq!((nuoc.total, nuoc.items.len()), (2, 2));
}
