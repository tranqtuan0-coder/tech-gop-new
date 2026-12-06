use std::sync::OnceLock;
use std::time::Duration;

use sqlx::postgres::{PgPool, PgPoolOptions};

static POOL: OnceLock<PgPool> = OnceLock::new();

/// Tạo "pool" kết nối tới PostgreSQL (Neon).
/// Pool giữ sẵn vài kết nối để dùng lại, nhanh hơn mở kết nối mới cho mỗi yêu cầu.
pub async fn connect() -> Result<PgPool, sqlx::Error> {
    let url = std::env::var("DATABASE_URL")
        .map_err(|_| sqlx::Error::Configuration("Thiếu biến môi trường DATABASE_URL".into()))?;

    let idle_secs = idle_timeout_secs();
    tracing::info!("Pool database: idle_timeout={idle_secs}s, min_connections=0, max_lifetime=1800s");

    PgPoolOptions::new()
        .max_connections(5)
        // Neon (gói miễn phí) tắt compute sau ~5 phút rỗi và cắt kết nối: pool tự đóng kết nối rỗi trước thời hạn đó
        .idle_timeout(Duration::from_secs(idle_secs))
        // Không giữ sẵn kết nối nào để Neon được ngủ; yêu cầu đầu sau khi rỗi sẽ phải mở lại kết nối
        .min_connections(0)
        // Kiểm tra (ping) kết nối trước khi giao ra (mặc định của sqlx, ghi rõ cho khỏi bị đổi)
        .test_before_acquire(true)
        .max_lifetime(Duration::from_secs(1800))
        // Neon tự tạm nghỉ khi lâu không dùng; lần kết nối đầu có thể mất vài giây để "đánh thức"
        .acquire_timeout(Duration::from_secs(20))
        .connect(&url)
        .await
}

/// Thời gian (giây) trước khi pool đóng kết nối rỗi. Mặc định 240 (< ngưỡng ~300 của Neon).
/// Biến DB_IDLE_TIMEOUT_SECS (5..=3600) chỉ để kiểm thử.
fn idle_timeout_secs() -> u64 {
    std::env::var("DB_IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| (5..=3600).contains(v))
        .unwrap_or(240)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Lưu pool để các hàm phía server (server function, middleware) dùng chung. Gọi một lần lúc khởi động.
pub fn init_pool(pool: PgPool) {
    let _ = POOL.set(pool);
}

pub fn pool() -> &'static PgPool {
    POOL.get()
        .expect("Database chưa được khởi tạo (thiếu init_pool)")
}
