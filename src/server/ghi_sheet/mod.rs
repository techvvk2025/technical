//! Ghi ngược từ ứng dụng lên Google Sheet (Bảo trì: Danh sách thiết bị, Lịch sử bảo trì).
//!
//! Luật (docs/giao-dien/quan-tri.md mục 1): đối tượng MỚI tự thêm một dòng cuối Sheet; sửa / xóa chờ Admin duyệt từng dòng;
//! chỉ đổi đúng ô có thay đổi; đọc lại Sheet ngay trước khi ghi, đã đổi khác thì báo xung đột; ghi xong đọc lại để kiểm.
//! Không thêm cột nào trên Sheet. Lần sửa chữa thêm tay không ghi lên Sheet (bao-tri.md, chốt 2a 21/12/2026).

pub mod duyet;
pub mod ghi;
pub mod google;
pub mod hang_cho;
pub mod logic;

use std::time::Duration;

use sqlx::PgPool;
use tokio::sync::{Mutex, MutexGuard};

use crate::server::sheet_sources::SheetSourceRow;

pub const THIET_BI: &str = "equipment";
pub const BAO_TRI: &str = "maintenance_log";

/// Các loại nguồn có ghi ngược.
pub fn co_ghi(kind: &str) -> bool {
    matches!(kind, THIET_BI | BAO_TRI)
}

static KHOA: Mutex<()> = Mutex::const_new(());

/// Mỗi lúc chỉ một việc đụng tới Sheet của Bảo trì: lượt đồng bộ (đọc rồi lưu) và lượt ghi không xen vào nhau.
pub async fn khoa() -> MutexGuard<'static, ()> {
    KHOA.lock().await
}

/// Sau khi thêm mới trong app: ghi ngay, chạy nền để người dùng không phải đợi Google. Lỗi thì dòng vẫn ở trạng thái chờ ghi.
pub fn ghi_nen(pool: &PgPool, kind: &'static str) {
    let pool = pool.clone();
    tokio::spawn(async move {
        if tokio::time::timeout(Duration::from_secs(90), ghi_dang_cho(&pool, kind)).await.is_err() {
            tracing::warn!("ghi Sheet ({kind}): quá thời gian chờ, để lượt sau");
        }
    });
}

/// Ghi các dòng mới đang chờ của một loại nguồn.
pub async fn ghi_dang_cho(pool: &PgPool, kind: &str) {
    let _khoa = khoa().await;
    match hang_cho::nguon_bat(pool, kind).await {
        Ok(ds) => {
            for src in &ds {
                sau_dong_bo(pool, src).await;
            }
        }
        Err(e) => tracing::warn!("ghi Sheet ({kind}): không đọc được danh sách nguồn: {e}"),
    }
}

/// Lượt tự chạy của một nguồn (người gọi đang giữ `khoa()`): ghi dòng mới còn chờ, tìm xung đột của các dòng chờ duyệt.
pub async fn sau_dong_bo(pool: &PgPool, src: &SheetSourceRow) {
    if !co_ghi(&src.kind) {
        return;
    }
    match hang_cho::con_cho(pool, src).await {
        Ok(true) => {}
        Ok(false) => return,
        Err(e) => return tracing::warn!("ghi Sheet «{}»: không đọc được hàng chờ: {e}", src.label),
    }
    let kq = match google::SheetThat::mo(src).await {
        Ok(bang) => ghi::tu_chay(pool, src, &bang).await,
        Err(e) => hang_cho::ghi_loi_cho_ghi(pool, src, &google::cau_loi(&e, src)).await,
    };
    if let Err(e) = kq {
        tracing::warn!("ghi Sheet «{}»: {e}", src.label);
    }
}
