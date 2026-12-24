//! Ô "Mã QR" ở trang Chi tiết thiết bị.
use leptos::prelude::*;

use crate::tool::kieu_qr::QrThietBi;

/// Mã QR của thiết bị trong mẫu mới sửa gần nhất có thiết bị này. `None` = chưa mẫu nào có.
#[server(prefix = "/api/maintenance")]
pub async fn equipment_qr(code: String) -> Result<Option<QrThietBi>, ServerFnError> {
    use crate::server::ma_qr::{tai::dia_chi, thiet_bi};
    crate::api::auth::require_user().await?;
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    let dc = dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))?;
    thiet_bi::cua(crate::server::db::pool(), &code, &dc).await.map_err(|e| {
        leptos::logging::error!("mã QR thiết bị: {e}");
        ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
    })
}
