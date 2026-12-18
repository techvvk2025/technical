//! Conditional Nhóm/Loại filter of the annual + monthly plan pages against a real PostgreSQL: the new path (load every
//! device, filter Nhóm/Loại in memory) must give the same numbers and rows as the old path (SQL filter), and the facets
//! must equal what a `SELECT DISTINCT` over the rows passing the other filters returns.
//! Skipped (pass) without TEST_DATABASE_URL. The test DROPs and recreates schema `public`: scratch database only.
#![cfg(feature = "ssr")]

use chrono::NaiveDate;
use maintenance_dashboard::api::plan::{PlanQuery, PlanStatus};
use maintenance_dashboard::server::auto_plan as plan;
use maintenance_dashboard::server::plan_page::{counts, facets, keep, matches_box};
use maintenance_dashboard::server::weeks::weeks_in_month;
use sqlx::postgres::PgPoolOptions;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[tokio::test]
async fn conditional_filter_matches_the_old_sql_filter() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("connect scratch db");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("migrations");

    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện'), ('Ánh sáng'), ('Nước'), ('Nhóm rỗng')")
        .execute(&pool)
        .await
        .unwrap();
    // (code, group, type, months): A1/A2 Điện+Điện lạnh, A3 Điện+Quạt, B1 Ánh sáng+Đèn, C1 Nước without type,
    // C2 Nước+Điện lạnh with "Không áp dụng" (no frequency), C3 hidden.
    let rows: [(&str, &str, Option<&str>, Option<i32>, bool); 7] = [
        ("A1", "Điện", Some("Điện lạnh"), Some(1), false),
        ("A2", "Điện", Some("Điện lạnh"), Some(3), false),
        ("A3", "Điện", Some("Quạt"), Some(1), false),
        ("B1", "Ánh sáng", Some("Đèn"), Some(1), false),
        ("C1", "Nước", None, Some(6), false),
        ("C2", "Nước", Some("Điện lạnh"), None, false),
        ("C3", "Nước", Some("Bơm"), Some(1), true),
    ];
    for (code, group, ty, months, hidden) in rows {
        sqlx::query(
            "INSERT INTO equipment (code, name, group_id, type_label, frequency_label, frequency_months, deleted_at) \
             VALUES ($1, $1, (SELECT id FROM equipment_groups WHERE name = $2), $3, 'x', $4, CASE WHEN $5 THEN now() END)",
        )
        .bind(code)
        .bind(group)
        .bind(ty)
        .bind(months)
        .bind(hidden)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (code, on, n) in [("A1", d(2026, 11, 14), 1), ("A3", d(2026, 12, 3), 2), ("B1", d(2026, 11, 10), 3), ("A2", d(2026, 9, 1), 4)] {
        sqlx::query("INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint) VALUES ($1, $2, $3)")
            .bind(code)
            .bind(on)
            .bind(format!("fp{n}"))
            .execute(&pool)
            .await
            .unwrap();
    }

    let today = d(2026, 12, 15);
    let (year, month) = (2026, 12);
    let info = weeks_in_month(year, month);
    let (first, last) = (info.first().unwrap().start, info.last().unwrap().end);
    let (from, to) = plan::year_bounds(year).unwrap();
    let month_range = plan::month_ranges(year)[(month - 1) as usize];

    let combos = [
        ("", "", PlanStatus::All),
        ("Điện", "", PlanStatus::All),
        ("", "Điện lạnh", PlanStatus::All),
        ("Điện", "Điện lạnh", PlanStatus::All),
        ("", "", PlanStatus::Overdue),
        ("Nước", "", PlanStatus::Plan),
        ("Nhóm rỗng", "", PlanStatus::All),
        ("", "Quạt", PlanStatus::Done),
    ];
    for (group, ty, status) in combos {
        let q = PlanQuery { group: group.into(), type_label: ty.into(), status, ..PlanQuery::default() };
        for monthly in [false, true] {
            let (lo, hi, ranges) = if monthly {
                (first, last, plan::week_ranges(&info, year, month))
            } else {
                (from, to, plan::month_ranges(year))
            };
            // Old path: SQL filter.
            let old_devices = plan::load_devices_by(&pool, "", group, ty, lo, hi).await.unwrap();
            let count_ranges = if monthly { vec![month_range] } else { plan::month_ranges(year) };
            let (old_counts, _) = counts(&old_devices, &count_ranges, today);
            let old_rows: Vec<_> = plan::compute(old_devices.clone(), &ranges, today)
                .into_iter()
                .filter(|c| keep(c, status, monthly))
                .map(|c| (c.device.code, c.cells))
                .collect();
            // New path: load all, filter in memory.
            let all_devices = plan::load_devices_by(&pool, "", "", "", lo, hi).await.unwrap();
            let all = plan::compute(all_devices, &ranges, today);
            let in_box: Vec<plan::Computed> = all.iter().filter(|c| matches_box(&c.device, group, ty)).cloned().collect();
            let devs: Vec<plan::Device> = in_box.iter().map(|c| c.device.clone()).collect();
            let (new_counts, _) = counts(&devs, &count_ranges, today);
            let new_rows: Vec<_> = in_box
                .into_iter()
                .filter(|c| keep(c, status, monthly))
                .map(|c| (c.device.code, c.cells))
                .collect();
            let tag = format!("monthly={monthly} group={group:?} type={ty:?} status={status:?}");
            assert_eq!(old_devices.len(), devs.len(), "{tag}");
            assert_eq!((old_counts.plan, old_counts.done, old_counts.overdue, old_counts.upcoming), (new_counts.plan, new_counts.done, new_counts.overdue, new_counts.upcoming), "{tag}");
            assert_eq!(old_rows, new_rows, "{tag}");

            // Facets vs SELECT DISTINCT over the rows that pass every other filter.
            let f = facets(&all, &q, monthly);
            let passing = |skip_group: bool, skip_type: bool| -> Vec<plan::Computed> {
                all.iter()
                    .filter(|c| matches_box(&c.device, if skip_group { "" } else { group }, if skip_type { "" } else { ty }))
                    .filter(|c| keep(c, status, monthly))
                    .cloned()
                    .collect()
            };
            let mut want_groups: Vec<String> = passing(true, false).iter().map(|c| c.device.group_name.clone()).collect();
            let mut want_types: Vec<String> = passing(false, true).iter().filter_map(|c| c.device.type_label.clone()).collect();
            for v in [&mut want_groups, &mut want_types] {
                v.sort_by_key(|x| (maintenance_dashboard::components::ui::text_fold::fold(x), x.clone()));
                v.dedup();
            }
            assert_eq!(f.groups, want_groups, "{tag}");
            assert_eq!(f.types, want_types, "{tag}");
            // AC-05: hidden / no-frequency devices and empty groups never show.
            assert!(!f.groups.contains(&"Nhóm rỗng".to_string()), "{tag}");
            assert!(!f.types.contains(&"Bơm".to_string()), "{tag}");
        }
    }

    // AC-01 / AC-02 on the annual page.
    let all_devices = plan::load_devices_by(&pool, "", "", "", from, to).await.unwrap();
    let all = plan::compute(all_devices, &plan::month_ranges(year), today);
    let f = facets(&all, &PlanQuery { type_label: "Điện lạnh".into(), ..PlanQuery::default() }, false);
    assert_eq!(f.groups, vec!["Điện".to_string()], "C2 has no frequency: Nước is not listed");
    let f = facets(&all, &PlanQuery { group: "Ánh sáng".into(), ..PlanQuery::default() }, false);
    assert_eq!(f.types, vec!["Đèn".to_string()]);
    assert_eq!(f.groups, vec!["Ánh sáng".to_string(), "Điện".to_string(), "Nước".to_string()]);
}
