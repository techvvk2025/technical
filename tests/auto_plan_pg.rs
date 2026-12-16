//! Kế hoạch bảo trì TỰ TÍNH với PostgreSQL thật: tần suất + Lịch sử bảo trì -> ô ngày / X.
//! Bỏ qua (pass) khi không có biến môi trường TEST_DATABASE_URL. Test này TỰ XÓA và tạo lại schema `public`
//! của database đó, nên chỉ trỏ vào database thử, không bao giờ trỏ vào database thật.
#![cfg(feature = "ssr")]

use chrono::NaiveDate;
use maintenance_dashboard::api::plan::PlanCell;
use maintenance_dashboard::server::auto_plan as plan;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

async fn add_equipment(pool: &PgPool, group: &str, code: &str, name: &str, label: &str, months: Option<i32>, hidden: bool) {
    sqlx::query(
        "INSERT INTO equipment (code, name, group_id, frequency_label, frequency_months, deleted_at) \
         VALUES ($1, $2, (SELECT id FROM equipment_groups WHERE name = $3), $4, $5, CASE WHEN $6 THEN now() END)",
    )
    .bind(code)
    .bind(name)
    .bind(group)
    .bind(label)
    .bind(months)
    .bind(hidden)
    .execute(pool)
    .await
    .unwrap();
}

async fn add_log(pool: &PgPool, code: &str, on: NaiveDate, n: i32) {
    sqlx::query(
        "INSERT INTO maintenance_log_entries (equipment_code, performed_on, fingerprint) VALUES ($1, $2, $3)",
    )
    .bind(code)
    .bind(on)
    .bind(format!("fp-{code}-{on}-{n}"))
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn auto_plan_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện'), ('Nước')").execute(&pool).await.unwrap();
    add_equipment(&pool, "Điện", "A0001", "Tủ điện tầng 1", "6 tháng", Some(6), false).await;
    add_equipment(&pool, "Điện", "A0002", "Đèn hành lang", "Không áp dụng", None, false).await;
    add_equipment(&pool, "Điện", "A0003", "Máy phát điện", "1 tháng", Some(1), false).await;
    add_equipment(&pool, "Nước", "A0004", "Bơm nước", "3 tháng", Some(3), false).await;
    add_equipment(&pool, "Nước", "A0005", "Thiết bị đã ẩn", "1 tháng", Some(1), true).await;

    // A0001: gần nhất 01/01/2026 (ID viết thường trong sheet: phải vẫn khớp), tần suất 6 tháng => đến hạn 01/07/2026
    add_log(&pool, "a0001", d(2026, 1, 1), 1).await;
    // A0003: làm 14/10 và 14/11 (hai dòng cùng ngày chỉ tính một), gần nhất 14/11 => đến hạn 14/12/2026
    add_log(&pool, "A0003", d(2026, 10, 14), 1).await;
    add_log(&pool, "A0003", d(2026, 11, 14), 1).await;
    add_log(&pool, "A0003", d(2026, 11, 14), 2).await;
    // Thiết bị không có tần suất: có lịch sử cũng không lên kế hoạch
    add_log(&pool, "A0002", d(2026, 3, 3), 1).await;
    // Thiết bị đã ẩn: không xuất hiện
    add_log(&pool, "A0005", d(2026, 3, 3), 1).await;

    let today = d(2026, 12, 12);
    let (from, to) = plan::year_bounds(2026).unwrap();
    let devices = plan::load_devices(&pool, "", "", from, to).await.unwrap();
    let codes: Vec<&str> = devices.iter().map(|x| x.code.as_str()).collect();
    assert_eq!(codes, vec!["A0001", "A0003", "A0004"], "chỉ thiết bị đang quản lý CÓ tần suất");

    let items = plan::compute(devices, &plan::month_ranges(2026), today);

    // A0001: T1 hiện ngày 01/01, T7 là X quá hạn (01/07 < hôm nay)
    let a1 = &items[0];
    assert_eq!(a1.device.last, Some(d(2026, 1, 1)));
    assert!(matches!(&a1.cells[0], PlanCell::Done { label, .. } if label == "01/01"));
    assert!(matches!(&a1.cells[6], PlanCell::Due { overdue: true, .. }));
    assert_eq!(a1.cells.iter().filter(|c| !c.is_empty()).count(), 2);

    // A0003: T10, T11 hiện ngày; T12 là X chưa quá hạn (14/12 > 12/12)
    let a3 = &items[1];
    assert!(matches!(&a3.cells[9], PlanCell::Done { label, .. } if label == "14/10"));
    assert!(matches!(&a3.cells[10], PlanCell::Done { label, tip } if label == "14/11" && tip.contains("14/11/2026") && !tip.contains("2 lần")));
    assert!(matches!(&a3.cells[11], PlanCell::Due { overdue: false, .. }));

    // A0004: chưa có lịch sử => không có ô nào
    let a4 = &items[2];
    assert!(a4.device.last.is_none());
    assert!(a4.cells.iter().all(|c| c.is_empty()));

    // The numbers of the plan pages (jobs = device x month, like the overview): A0001 done T1 + overdue T7,
    // A0003 done T10, T11 + upcoming T12, A0004 has no history.
    let devices_again = plan::load_devices(&pool, "", "", from, to).await.unwrap();
    let (counts, with_job) = maintenance_dashboard::server::plan_page::counts(&devices_again, &plan::month_ranges(2026), today);
    assert_eq!(counts.plan, 5);
    assert_eq!(counts.done, 3);
    assert_eq!(counts.overdue, 1);
    assert_eq!(counts.devices, 2);
    assert_eq!(with_job.len(), 2);

    // Lọc theo nhóm và tìm kiếm
    let nuoc = plan::load_devices(&pool, "", "Nước", from, to).await.unwrap();
    assert_eq!(nuoc.len(), 1);
    let found = plan::load_devices(&pool, "máy phát", "", from, to).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code, "A0003");

    // Năm khác: ngày bảo trì gần nhất vẫn là mốc tính (toàn bộ lịch sử), nhưng ô chỉ hiện trong năm đang xem
    let (f27, t27) = plan::year_bounds(2027).unwrap();
    let dev27 = plan::load_devices(&pool, "", "", f27, t27).await.unwrap();
    let items27 = plan::compute(dev27, &plan::month_ranges(2027), today);
    let a1_27 = items27.iter().find(|c| c.device.code == "A0001").unwrap();
    // 01/01/2027 = gần nhất 01/01/2026 + 12 tháng: là kỳ đến hạn, chưa quá hạn vì hôm nay là 12/12/2026
    assert!(matches!(&a1_27.cells[0], PlanCell::Due { overdue: false, .. }));
    // Ô 2027 không hiện lại các ngày bảo trì của 2026
    assert_eq!(a1_27.cells.iter().filter(|c| !c.is_empty()).count(), 2, "01/01/2027 và 01/07/2027");

    // Một thiết bị theo mã
    let one = plan::load_one(&pool, "a0003", from, to).await.unwrap().expect("có thiết bị");
    assert_eq!(one.last, Some(d(2026, 11, 14)));
    assert_eq!(one.dates, vec![d(2026, 10, 14), d(2026, 11, 14)]);
    assert!(plan::load_one(&pool, "A0002", from, to).await.unwrap().is_none(), "không có tần suất");
    assert!(plan::load_one(&pool, "A0005", from, to).await.unwrap().is_none(), "đã ẩn");

    // Dòng lịch sử có ngày SAU hôm nay vẫn được tính là đã bảo trì (yêu cầu của người dùng: có ngày là tính)
    let real_today = plan::today(&pool).await.unwrap();
    let future = real_today + chrono::Duration::days(40);
    add_log(&pool, "A0004", future, 1).await;
    let (ff, ft) = (real_today, future + chrono::Duration::days(1));
    let dev = plan::load_devices(&pool, "", "Nước", ff, ft).await.unwrap();
    assert_eq!(dev.len(), 1);
    assert_eq!(dev[0].last, Some(future), "ngày sau hôm nay vẫn là 'bảo trì gần nhất'");
    assert_eq!(dev[0].dates, vec![future], "ngày sau hôm nay hiện là đã làm");
    let one = plan::load_one(&pool, "A0004", ff, ft).await.unwrap().unwrap();
    assert_eq!(one.last, Some(future));
    assert_eq!(one.dates, vec![future]);
}

/// TASK-124: filter by Loại (`equipment.type_label`) and the choices of the two plan pages.
#[tokio::test]
async fn plan_filters_by_type_against_postgres() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");

    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH'), ('Nước')").execute(&pool).await.unwrap();
    add_equipment(&pool, "ÂM THANH", "L0001", "Loa 1", "1 tháng", Some(1), false).await;
    add_equipment(&pool, "ÂM THANH", "L0002", "Loa 2", "1 tháng", Some(1), false).await;
    add_equipment(&pool, "Nước", "L0003", "Loa nước", "1 tháng", Some(1), false).await;
    add_equipment(&pool, "Nước", "B0001", "Bơm", "1 tháng", Some(1), false).await;
    add_equipment(&pool, "Nước", "H0001", "Loa đã ẩn", "1 tháng", Some(1), true).await;
    add_equipment(&pool, "Nước", "N0001", "Không loại", "1 tháng", Some(1), false).await;
    for (code, kind) in [("L0001", "LOA FULL"), ("L0002", "LOA FULL"), ("L0003", "LOA FULL"), ("B0001", "BƠM"), ("H0001", "LOA FULL")] {
        sqlx::query("UPDATE equipment SET type_label = $1 WHERE code = $2").bind(kind).bind(code).execute(&pool).await.unwrap();
    }
    // A blank Loại is not a choice
    sqlx::query("UPDATE equipment SET type_label = '  ' WHERE code = 'N0001'").execute(&pool).await.unwrap();
    add_log(&pool, "L0001", d(2025, 3, 3), 1).await;

    let (from, to) = plan::year_bounds(2026).unwrap();
    let codes = |v: Vec<plan::Device>| v.into_iter().map(|x| x.code).collect::<Vec<_>>();
    let all = plan::load_devices_by(&pool, "", "", "", from, to).await.unwrap();
    assert_eq!(codes(all.clone()), vec!["B0001", "L0001", "L0002", "L0003", "N0001"], "hidden device never shows");
    assert_eq!(all.iter().find(|x| x.code == "L0001").unwrap().type_label.as_deref(), Some("LOA FULL"));
    let loa = plan::load_devices_by(&pool, "", "", "LOA FULL", from, to).await.unwrap();
    assert_eq!(codes(loa), vec!["L0001", "L0002", "L0003"], "the hidden LOA FULL device and the NULL/blank ones stay out");
    let loa_am = plan::load_devices_by(&pool, "", "ÂM THANH", "LOA FULL", from, to).await.unwrap();
    assert_eq!(codes(loa_am), vec!["L0001", "L0002"]);
    assert!(plan::load_devices_by(&pool, "", "", "KHONG-CO", from, to).await.unwrap().is_empty());
    // Old signature = no Loại filter
    assert_eq!(plan::load_devices(&pool, "", "", from, to).await.unwrap().len(), 5);
    // load_one carries the Loại too
    let one = plan::load_one(&pool, "b0001", from, to).await.unwrap().unwrap();
    assert_eq!(one.type_label.as_deref(), Some("BƠM"));

    // The two downloads follow the Loại filter and carry a "LOẠI THIẾT BỊ" column right after the group
    use maintenance_dashboard::api::export::ExportParams;
    use maintenance_dashboard::server::export::data;
    let params = ExportParams { type_label: "LOA FULL".into(), group: "ÂM THANH".into(), ..Default::default() };
    let annual = data::annual(&pool, 2026, &params).await.unwrap();
    assert_eq!(annual.headers[3], "LOẠI THIẾT BỊ");
    assert_eq!(annual.rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), vec!["L0001", "L0002"]);
    assert_eq!(annual.rows[0][3], "LOA FULL");
    assert_eq!(annual.rows[0].len(), annual.headers.len());
    let monthly = data::monthly(&pool, 2025, 3, &ExportParams { type_label: "LOA FULL".into(), ..Default::default() }).await.unwrap();
    assert_eq!(monthly.headers[2], "LOẠI THIẾT BỊ");
    // Only L0001 has a job in 03/2025 (done on 03/03)
    assert_eq!(monthly.rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), vec!["L0001"]);
    assert_eq!(monthly.rows[0].len(), monthly.headers.len());

    let today = d(2026, 12, 15);
    let o = maintenance_dashboard::server::plan_page::options(&pool, today).await.unwrap();
    assert!(o.groups.contains(&"ÂM THANH".to_string()) && o.groups.contains(&"Nước".to_string()));
    assert_eq!(o.types, vec!["BƠM".to_string(), "LOA FULL".to_string()]);
    assert_eq!((o.today_year, o.today_month), (2026, 12));
    // Earliest year with data = 2025 (the log of L0001) .. next year
    assert_eq!(o.years, vec![2025, 2026, 2027]);
}
