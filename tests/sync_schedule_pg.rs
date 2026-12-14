//! Đồng bộ định kỳ trên PostgreSQL thật: đặt chu kỳ, nguồn đến hạn, thời điểm kế tiếp, ghi kết quả, người ghi nhật ký tự động,
//! và việc bộ lập lịch KHÔNG làm gì khi chưa có lịch. Không gọi Google thật (chạy một nguồn khi chưa có khóa thì báo lỗi rõ ràng).
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. TỰ XÓA và tạo lại schema `public`: chỉ trỏ vào database thử.
#![cfg(feature = "ssr")]

use maintenance_dashboard::server::db;
use maintenance_dashboard::server::scheduler;
use maintenance_dashboard::server::sync_schedule as ss;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn source(pool: &PgPool, kind: &str, label: &str, n: u8) -> Uuid {
    sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(kind)
        .bind(label)
        .bind(format!("{:0>30}", n))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn schedule_flow() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    db::run_migrations(&pool).await.expect("chạy migration");
    // Chạy một nguồn thật phải không đụng tới Google thật: bỏ khóa nếu máy này có
    std::env::remove_var("GOOGLE_SA_KEY_JSON");
    std::env::remove_var("GOOGLE_SA_KEY_FILE");

    // Chưa có Admin: không có ai ghi nhật ký tự động
    assert!(ss::system_actor(&pool).await.unwrap().is_none());
    let boss: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('boss', 'boss', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let _ed: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('edi', 'edi', 'x', 'EDITOR') RETURNING id").fetch_one(&pool).await.unwrap();
    assert_eq!(ss::system_actor(&pool).await.unwrap(), Some(boss));

    let eq = source(&pool, "equipment", "Thiết bị", 1).await;
    let bq = source(&pool, "banquet", "Banquet", 2).await;
    let off = source(&pool, "repair_log", "Sửa chữa", 3).await;

    // Mặc định: không nguồn nào có lịch -> không có gì đến hạn, bộ lập lịch chờ lâu (10 phút)
    assert!(ss::due(&pool).await.unwrap().is_empty());
    assert_eq!(ss::secs_until_next(&pool).await.unwrap(), None);
    assert_eq!(ss::clamp_wait(None), std::time::Duration::from_secs(600));

    // Chu kỳ không hợp lệ bị từ chối, không ghi gì
    assert!(ss::set_interval(&pool, boss, eq, Some(3)).await.is_err());
    assert!(ss::set_interval(&pool, boss, eq, Some(20000)).await.is_err());
    assert!(ss::set_interval(&pool, boss, Uuid::max(), Some(30)).await.unwrap_err().contains("Không tìm thấy"));
    assert!(ss::info(&pool).await.unwrap()[&eq].interval.is_none());

    // Đặt chu kỳ: có nhật ký, nguồn chưa từng chạy thì đến hạn ngay
    ss::set_interval(&pool, boss, eq, Some(15)).await.unwrap();
    ss::set_interval(&pool, boss, bq, Some(60)).await.unwrap();
    let audit: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source' AND summary LIKE 'Đặt chu kỳ tự đồng bộ%'").fetch_one(&pool).await.unwrap();
    assert_eq!(audit, 2);
    let due = ss::due(&pool).await.unwrap();
    assert_eq!(due.len(), 2, "chỉ hai nguồn có lịch; nguồn không lịch ({off}) không đến hạn");
    assert!(due.iter().all(|(id, _, _)| *id != off));
    assert!(ss::secs_until_next(&pool).await.unwrap().unwrap() <= 0.5);

    // Ghi kết quả một lần chạy: hết hạn tới đúng chu kỳ sau đó
    ss::record(&pool, eq, true, "3 mới, 0 cập nhật, 10 giữ nguyên, 0 lỗi", true).await;
    let i = ss::info(&pool).await.unwrap();
    assert_eq!(i[&eq].last_ok, Some(true));
    assert!(i[&eq].last_auto && !i[&eq].last_at.is_empty() && !i[&eq].next_at.is_empty());
    assert_eq!(ss::due(&pool).await.unwrap().len(), 1, "nguồn thiết bị vừa chạy nên chưa đến hạn, còn Banquet thì có");
    let wait = ss::secs_until_next(&pool).await.unwrap().unwrap();
    assert!(wait <= 0.5, "Banquet vẫn quá hạn");
    ss::record(&pool, bq, false, &"x".repeat(1000), false).await;
    assert!(ss::due(&pool).await.unwrap().is_empty());
    let m: String = sqlx::query_scalar("SELECT last_sync_message FROM sheet_sources WHERE id = $1").bind(bq).fetch_one(&pool).await.unwrap();
    assert_eq!(m.chars().count(), 300, "câu lỗi dài bị cắt để khỏi phình database");
    let wait = ss::secs_until_next(&pool).await.unwrap().unwrap();
    assert!(wait > 600.0 && wait < 15.0 * 60.0 + 1.0, "nguồn kế tiếp đến hạn là thiết bị, sau khoảng 15 phút: {wait}");
    assert_eq!(ss::clamp_wait(Some(wait)), std::time::Duration::from_secs(600), "không bao giờ ngủ quá 10 phút");

    // Nguồn đang tắt thì không chạy dù có lịch; tắt lịch thì hết đến hạn
    sqlx::query("UPDATE sheet_sources SET last_sync_at = now() - interval '2 hours' WHERE id = $1").bind(eq).execute(&pool).await.unwrap();
    assert_eq!(ss::due(&pool).await.unwrap().len(), 1);
    sqlx::query("UPDATE sheet_sources SET is_active = false WHERE id = $1").bind(eq).execute(&pool).await.unwrap();
    assert!(ss::due(&pool).await.unwrap().is_empty());
    assert!(ss::info(&pool).await.unwrap()[&eq].next_at.is_empty(), "nguồn tắt không có lần tới");
    sqlx::query("UPDATE sheet_sources SET is_active = true WHERE id = $1").bind(eq).execute(&pool).await.unwrap();
    ss::set_interval(&pool, boss, eq, None).await.unwrap();
    assert!(ss::due(&pool).await.unwrap().is_empty());

    // Chạy một nguồn khi chưa có khóa Google: báo lỗi rõ, không panic, và được ghi lại
    let (ok, msg) = scheduler::run_one(&pool, boss, eq, "equipment").await.expect("not locked");
    assert!(!ok && !msg.is_empty(), "{msg}");
    let (ok, msg) = scheduler::run_one(&pool, boss, Uuid::max(), "equipment").await.expect("not locked");
    assert!(!ok && msg.contains("Không tìm thấy"), "{msg}");

    // Một lượt của bộ lập lịch: nguồn đến hạn nhưng không có khóa Google -> ghi lỗi (tự động), vẫn chờ tiếp, không treo
    ss::set_interval(&pool, boss, eq, Some(5)).await.unwrap();
    sqlx::query("UPDATE sheet_sources SET last_sync_at = NULL WHERE id = $1").bind(eq).execute(&pool).await.unwrap();
    let wait = scheduler::tick(&pool).await;
    assert!(wait >= std::time::Duration::from_secs(15) && wait <= std::time::Duration::from_secs(600));
    let i = ss::info(&pool).await.unwrap();
    assert_eq!(i[&eq].last_ok, Some(false));
    assert!(i[&eq].last_auto, "lượt do bộ lập lịch tự chạy");
    assert!(!i[&eq].last_message.is_empty());
    // Khóa tư vấn đã được nhả: lượt sau chạy được ngay
    let got: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(7310221)").fetch_one(&pool).await.unwrap();
    assert!(got, "khóa tư vấn phải được nhả sau mỗi lượt");
}
