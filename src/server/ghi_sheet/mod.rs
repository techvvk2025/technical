//! Ghi ngược từ ứng dụng lên Google Sheet: Bảo trì (Danh sách thiết bị, Lịch sử bảo trì) và Dữ liệu chung (nguồn Hai chiều;
//! phần đối chiếu của Dữ liệu chung ở `du_lieu_chung::ghi`), Năng Lượng (`nang_luong::server::ghi`, khối thẻ, nối qua `noi_nang_luong`).
//!
//! Luật (docs/giao-dien/quan-tri.md mục 1): đối tượng MỚI tự thêm một dòng cuối Sheet; sửa / xóa chờ Admin duyệt từng dòng;
//! chỉ đổi đúng ô có thay đổi; đọc lại Sheet ngay trước khi ghi, đã đổi khác thì báo xung đột; ghi xong đọc lại để kiểm.
//! Không thêm cột nào trên Sheet. Lần sửa chữa thêm tay không ghi lên Sheet (bao-tri.md, chốt 2a 21/12/2026).

pub mod duyet;
pub mod ghi;
pub mod google;
pub mod hang_cho;
pub mod logic;

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::Duration;

use sqlx::types::Uuid;
use sqlx::PgPool;
use tokio::sync::{Mutex, MutexGuard};

use crate::nang_luong::cot::la_nang_luong;
use crate::server::sheet_sources::SheetSourceRow;

pub const THIET_BI: &str = "equipment";
pub const BAO_TRI: &str = "maintenance_log";
pub const DU_LIEU_CHUNG: &str = crate::api::du_lieu_chung::KIND;

/// Các loại nguồn có ghi ngược.
pub fn co_ghi(kind: &str) -> bool {
    matches!(kind, THIET_BI | BAO_TRI | DU_LIEU_CHUNG) || la_nang_luong(kind)
}

/// Việc ghi Sheet của Năng Lượng nằm ở khối thẻ, khối nền không gọi lên được: `main.rs` nối vào lúc khởi động.
pub type HamGhi =
    for<'a> fn(&'a PgPool, &'a SheetSourceRow, Vec<hang_cho::Viec>, Option<Uuid>) -> Pin<Box<dyn Future<Output = Result<ghi::KetQua, ghi::LoiGhi>> + Send + 'a>>;
static NANG_LUONG: OnceLock<HamGhi> = OnceLock::new();

pub fn noi_nang_luong(f: HamGhi) {
    let _ = NANG_LUONG.set(f);
}

async fn chay_nang_luong(pool: &PgPool, src: &SheetSourceRow, viec: Vec<hang_cho::Viec>, admin: Option<Uuid>) -> Result<ghi::KetQua, ghi::LoiGhi> {
    match NANG_LUONG.get() {
        Some(f) => f(pool, src, viec, admin).await,
        None => Err(ghi::LoiGhi::Dung("Chưa ghi được Sheet Năng Lượng: máy chủ chưa sẵn sàng.".into())),
    }
}

static KHOA: Mutex<()> = Mutex::const_new(());

/// Mỗi lúc chỉ một việc đụng tới Sheet có ghi ngược: lượt đồng bộ (đọc rồi lưu) và lượt ghi không xen vào nhau.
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
    if la_nang_luong(&src.kind) {
        let kq = match hang_cho::cua_nguon(pool, src).await {
            Ok(viec) => match chay_nang_luong(pool, src, viec, None).await {
                Err(ghi::LoiGhi::Dung(m)) => hang_cho::ghi_loi_cho_ghi(pool, src, &m).await,
                Err(ghi::LoiGhi::Db(e)) => Err(e),
                Ok(_) => Ok(()),
            },
            Err(e) => Err(e),
        };
        if let Err(e) = kq {
            tracing::warn!("ghi Sheet «{}»: {e}", src.label);
        }
        return;
    }
    let kq = match google::SheetThat::mo(src).await {
        Ok(bang) => ghi::tu_chay(pool, src, &bang).await,
        Err(e) => hang_cho::ghi_loi_cho_ghi(pool, src, &google::cau_loi(&e, src)).await,
    };
    if let Err(e) = kq {
        tracing::warn!("ghi Sheet «{}»: {e}", src.label);
    }
}
