//! Kiểm tra quyền cho hàm server và đường dẫn HTTP của Hồ sơ kỹ thuật (xem thêm: công tắc theo tính năng ở `apps.rs`).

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

/// Admin hoặc Editor: được thêm/gia hạn file.
pub async fn editor() -> Result<AuthUser, ServerFnError> {
    let u = viewer().await?;
    if !u.role.can_edit() {
        return Err(denied("Chỉ Admin hoặc Editor được thêm/gia hạn hồ sơ."));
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

/// Người dùng của một yêu cầu HTTP thuần (xem/tải file, tải lên). `None` = chưa đăng nhập hoặc phiên hết hạn,
/// hoặc còn mật khẩu tạm.
pub async fn http_user(headers: &HeaderMap) -> Option<AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(crate::server::db::pool(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}
