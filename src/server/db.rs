use std::sync::OnceLock;
use std::time::Duration;

use sqlx::postgres::{PgPool, PgPoolOptions};

static POOL: OnceLock<PgPool> = OnceLock::new();
/// Migration versions the database has but this build does not (set once at startup).
static UNKNOWN_MIGRATIONS: OnceLock<Vec<i64>> = OnceLock::new();

/// Kết nối rỗi từ ngần này giây trở lên thì ping kiểm tra trước khi giao (xem `connect`).
const PING_IF_IDLE_SECS: u64 = 15;

/// Tạo "pool" kết nối tới PostgreSQL (Neon).
/// Pool giữ sẵn vài kết nối để dùng lại, nhanh hơn mở kết nối mới cho mỗi yêu cầu.
pub async fn connect() -> Result<PgPool, sqlx::Error> {
    let url = std::env::var("DATABASE_URL")
        .map_err(|_| sqlx::Error::Configuration("Thiếu biến môi trường DATABASE_URL".into()))?;

    let idle_secs = IDLE_TIMEOUT_SECS;
    tracing::info!("Pool database: idle_timeout={idle_secs}s, min_connections=0, max_lifetime=1800s");

    PgPoolOptions::new()
        // 10: Trang chủ chạy nhiều câu cùng lúc (6 thẻ, mỗi thẻ 1-4 câu); 5 kết nối thì các câu phải xếp hàng (L043)
        .max_connections(10)
        // Neon (gói miễn phí) tắt compute sau ~5 phút rỗi và cắt kết nối: pool tự đóng kết nối rỗi trước thời hạn đó
        .idle_timeout(Duration::from_secs(idle_secs))
        // Không giữ sẵn kết nối nào để Neon được ngủ; yêu cầu đầu sau khi rỗi sẽ phải mở lại kết nối
        .min_connections(0)
        // Trước đây MỌI lần lấy kết nối đều ping trước (thêm một vòng đi-về tới Neon cho mỗi truy vấn, nên mỗi trang
        // chậm gấp đôi khi database ở xa). Nay chỉ ping khi kết nối đã rỗi lâu (từ PING_IF_IDLE_SECS giây): kết nối vừa
        // dùng xong thì chắc chắn còn sống, kết nối rỗi lâu mới có thể bị Neon/proxy cắt.
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for >= Duration::from_secs(PING_IF_IDLE_SECS) {
                    use sqlx::Connection;
                    return Ok(conn.ping().await.is_ok());
                }
                Ok(true)
            })
        })
        .max_lifetime(Duration::from_secs(1800))
        // Neon tự tạm nghỉ khi lâu không dùng; lần kết nối đầu có thể mất vài giây để "đánh thức"
        .acquire_timeout(Duration::from_secs(20))
        .connect(&url)
        .await
}

/// Seconds before the pool closes an idle connection (< the ~300 s Neon suspend threshold).
const IDLE_TIMEOUT_SECS: u64 = 240;

/// Runs pending migrations. Returns the versions the database has applied but this build lacks
/// (ascending; empty = in sync). Checksum mismatch and dirty migrations still return an error.
pub async fn run_migrations(pool: &PgPool) -> Result<Vec<i64>, sqlx::migrate::MigrateError> {
    let mut migrator = sqlx::migrate!("../../migrations");
    // DB may be ahead of this build (newer code already migrated a shared DB): keep running, caller warns.
    migrator.set_ignore_missing(true);
    migrator.run(pool).await?;
    // Phần 2: bản sao tra cứu thiết bị (VIEW) trên database chính khi 4 nhóm Bảo trì, MAINTENANCE REQUIRED còn ở đây
    crate::server::databases::lookup::ensure_on_fresh_main(pool).await.map_err(sqlx::migrate::MigrateError::Execute)?;
    let applied: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success ORDER BY version")
            .fetch_all(pool)
            .await?;
    Ok(applied.into_iter().filter(|v| !migrator.version_exists(*v)).collect())
}

/// Remember the versions found by `run_migrations` so the settings page can warn ADMIN.
pub fn set_unknown_migrations(versions: Vec<i64>) {
    let _ = UNKNOWN_MIGRATIONS.set(versions);
}

/// Versions the database has but this build lacks (empty before startup finished).
pub fn unknown_migrations() -> &'static [i64] {
    UNKNOWN_MIGRATIONS.get().map(|v| v.as_slice()).unwrap_or(&[])
}

/// Lưu pool để các hàm phía server (server function, middleware) dùng chung. Gọi một lần lúc khởi động.
pub fn init_pool(pool: PgPool) {
    let _ = POOL.set(pool);
}

pub fn pool() -> &'static PgPool {
    POOL.get()
        .expect("Database chưa được khởi tạo (thiếu init_pool)")
}
