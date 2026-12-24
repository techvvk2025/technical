//! Màn hình "Chờ duyệt ghi Sheet" (chỉ Admin): xem các dòng sửa / xóa đang chờ ghi lên Google Sheet, duyệt hoặc bỏ.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoaiViec {
    #[default]
    Sua,
    Xoa,
    /// Dòng mới đã gửi nhưng đọc lại không khớp (chỉ gặp ở tab Xung đột)
    Them,
}

/// Một dòng chờ duyệt.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChoDuyetItem {
    pub id: String,
    pub loai: LoaiViec,
    pub xung_dot: bool,
    pub ma: String,
    /// Thuộc Dữ liệu chung (không thì là Bảo trì)
    pub chung: bool,
    /// Thuộc Năng Lượng
    #[serde(default)]
    pub nang_luong: bool,
    /// "Bảo trì", "Năng Lượng · Điện" hoặc tên danh sách dùng chung
    pub nhom: String,
    /// Tên nguồn sẽ ghi vào
    pub nguon: String,
    /// Tên trường khi sửa ("Tần suất")
    pub truong: String,
    pub cu: String,
    pub moi: String,
    pub tren_sheet: String,
    pub loi: String,
    /// "Trần Minh · 14/12 10:40"
    pub nguoi_luc: String,
}

/// Số dòng mới app tự ghi mà chưa ghi được, theo loại nguồn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChoGhi {
    pub kind: String,
    pub so: i64,
    pub loi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChoDuyetData {
    pub items: Vec<ChoDuyetItem>,
    pub cho_ghi: Vec<ChoGhi>,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn doc_id(ids: &[String]) -> Vec<sqlx::types::Uuid> {
    ids.iter().filter_map(|s| s.trim().parse().ok()).collect()
}

/// Chạy trong tác vụ riêng: người dùng đóng trang giữa chừng thì lượt ghi lên Sheet vẫn chạy hết.
#[cfg(feature = "ssr")]
async fn chay_het<F>(viec: F) -> Result<MutationResult, ServerFnError>
where
    F: std::future::Future<Output = Result<MutationResult, sqlx::Error>> + Send + 'static,
{
    let loi = || ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.");
    match tokio::spawn(viec).await {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(e)) => {
            tracing::error!("chờ duyệt ghi Sheet: {e}");
            Err(loi())
        }
        Err(e) => {
            tracing::error!("chờ duyệt ghi Sheet: tác vụ dừng: {e}");
            Err(loi())
        }
    }
}

#[server]
pub async fn sheet_cho_duyet() -> Result<ChoDuyetData, ServerFnError> {
    use crate::api::auth::require_admin;

    require_admin().await?;
    crate::server::ghi_sheet::duyet::danh_sach(crate::server::db::pool()).await.map_err(|e| {
        tracing::error!("chờ duyệt ghi Sheet: {e}");
        ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
    })
}

/// Duyệt ghi lên Sheet. Dòng đang xung đột: "Giữ bản app".
#[server]
pub async fn sheet_duyet_ghi(#[server(default)] ids: Vec<String>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    chay_het(crate::server::ghi_sheet::duyet::duyet(crate::server::db::pool(), me.id, doc_id(&ids))).await
}

/// Bỏ thay đổi: Sheet để nguyên, app quay về nội dung của Sheet. Dòng đang xung đột: "Giữ bản Sheet".
#[server]
pub async fn sheet_bo_thay_doi(#[server(default)] ids: Vec<String>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    chay_het(crate::server::ghi_sheet::duyet::bo(crate::server::db::pool(), me.id, doc_id(&ids))).await
}

/// "Ghi lại": thử ghi ngay các dòng mới đang chờ, không đợi lượt đồng bộ sau.
#[server]
pub async fn sheet_ghi_lai() -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(_) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    chay_het(crate::server::ghi_sheet::duyet::ghi_lai(crate::server::db::pool())).await
}
