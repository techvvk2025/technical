use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};

use super::{http, session};
use crate::server::db;

fn is_public(path: &str) -> bool {
    path == "/login"
        || path == "/healthz"
        || path == "/favicon.ico"
        || path == "/event-visual.css"
        || path == "/ho-so.css"
        || path.starts_with("/pkg/")
        || path.starts_with("/xem/")
        || path.starts_with("/api/")
}

/// Chặn mọi trang nếu chưa đăng nhập. Tài khoản còn mật khẩu tạm chỉ được vào /change-password.
pub async fn require_login(mut request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    if is_public(&path) {
        return next.run(request).await;
    }

    let token = http::session_token(request.headers());
    let user = match token {
        Some(token) => match session::lookup(db::pool(), &token).await {
            Ok(user) => user,
            Err(e) => {
                eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                None
            }
        },
        None => None,
    };

    match user {
        // Quét mã QR khi chưa đăng nhập: đăng nhập xong vào thẳng danh sách form của mã
        None => match request.uri().path_and_query().and_then(|p| crate::browser::duong_quet(p.as_str())) {
            Some(p) => Redirect::to(&format!("/login?next={}", crate::api::export::urlencode(p))).into_response(),
            None => Redirect::to("/login").into_response(),
        },
        Some(u) if u.must_change_password && path != "/change-password" => {
            Redirect::to("/change-password").into_response()
        }
        Some(u) => {
            request.extensions_mut().insert(session::RequestUser(u));
            next.run(request).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_public;

    #[test]
    fn only_login_assets_and_server_functions_are_public() {
        for path in [
            "/login",
            "/favicon.ico",
            "/event-visual.css",
            "/ho-so.css",
            "/pkg/maintenance_dashboard.css",
            "/pkg/app.wasm",
            "/xem/xem.js",
            "/xem/pdfjs/pdf.worker.min.mjs",
            "/api/login12345",
            "/healthz",
        ] {
            assert!(is_public(path), "{path} phải công khai");
        }
        for path in [
            "/",
            "/bao-tri/tong-quan",
            "/dashboard",
            "/equipment/A0001",
            "/export/equipment",
            "/import-export",
            "/settings",
            "/q/K7M2QX",
            "/mau-giao-dien",
            "/events",
            "/events/admin",
            "/events/123",
            "/ho-so",
            "/ho-so/8",
            "/ho-so/tep/ABCDEFGHIJ",
            "/ho-so/them",
            "/maintenance/annual",
            "/pkg",
            "/pkgx/a",
            "/loginx",
            "/login/extra",
            "/api",
            "/healthz/x",
            "/health",
        ] {
            assert!(!is_public(path), "{path} KHÔNG được công khai");
        }
    }
}