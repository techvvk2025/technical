//! Kiểm tra quyền cho hàm server và đường dẫn HTTP của Sửa chữa (xem thêm: công tắc theo tính năng ở `apps.rs`).

use crate::server::auth::users::AuthUser;
use axum::http::HeaderMap;
use leptos::prelude::ServerFnError;

fn denied(msg: &str) -> ServerFnError {
    ServerFnError::new(msg)
}

/// Người đã đăng nhập (mọi vai trò).
pub async fn viewer() -> Result<AuthUser, ServerFnError> {
    crate::api::auth::require_user().await
}

/// Admin hoặc Editor: xử lý yêu cầu.
pub async fn editor() -> Result<AuthUser, ServerFnError> {
    let u = viewer().await?;
    if !u.role.can_edit() {
        return Err(denied("Chỉ Admin hoặc Editor (bộ phận kỹ thuật) được thực hiện thao tác này."));
    }
    Ok(u)
}

/// Ghi kết quả / trả lại hàng đợi. Người quản trị trở lên theo công tắc "Nhận sửa và ghi kết quả" (`suachua.handle`);
/// Người theo dõi qua được vì có thể là người được giao phiếu: `repo.rs` chỉ cho người đang giữ phiếu.
pub async fn worker() -> Result<AuthUser, ServerFnError> {
    let u = viewer().await?;
    if u.role.can_edit() && !crate::api::auth::feature_allowed(&u, "suachua.handle").await? {
        return Err(denied("Bạn không được dùng tính năng này."));
    }
    Ok(u)
}

pub async fn admin() -> Result<AuthUser, ServerFnError> {
    let u = viewer().await?;
    if !u.role.is_admin() {
        return Err(denied("Chỉ quản trị viên được thực hiện thao tác này."));
    }
    Ok(u)
}

/// Người dùng của một yêu cầu HTTP thuần (xem ảnh, tải ảnh lên). `None` = chưa đăng nhập, phiên hết hạn hoặc còn mật khẩu tạm.
pub async fn http_user(headers: &HeaderMap) -> Option<AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(crate::server::db::pool(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}
