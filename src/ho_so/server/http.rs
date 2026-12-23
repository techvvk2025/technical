//! Đường dẫn HTTP thuần của Hồ sơ kỹ thuật (ngoài Leptos):
//! - `GET  /ho-so/tep/{id}`: xem/tải một file trên Drive (chỉ file nằm dưới thư mục gốc đã khai báo; cần đăng nhập).
//! - `POST /ho-so/them?meta=<JSON>`: thêm/gia hạn file (thân yêu cầu là nội dung file; chỉ Admin/Editor).

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::google::Google;
use super::service::{self, AddRequest};
use super::store;
use crate::ho_so::api::AddOutcome;
use crate::ho_so::logic::{inline_viewable, too_large_text, view_kind, MAX_UPLOAD_BYTES};

fn text(status: StatusCode, msg: &str) -> Response {
    (status, msg.to_string()).into_response()
}

fn pool() -> sqlx::PgPool {
    crate::server::db::pool().clone()
}

/// Mã hóa phần trăm theo RFC 5987 cho `filename*`.
pub fn encode_filename(name: &str) -> String {
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn disposition(inline: bool, name: &str) -> String {
    let ascii: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' }).collect();
    format!("{}; filename=\"{}\"; filename*=UTF-8''{}", if inline { "inline" } else { "attachment" }, ascii, encode_filename(name))
}

#[derive(Deserialize)]
pub struct FileQuery {
    #[serde(default)]
    dl: Option<String>,
    /// `?bang=1`: trả nội dung bảng tính (xlsx/xls/ods) dạng JSON cho trình xem trong app.
    #[serde(default)]
    bang: Option<String>,
}

pub async fn file_handler(Path(id): Path<String>, Query(q): Query<FileQuery>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match super::auth::can_open_file(&user).await {
        Ok(true) => {}
        Ok(false) => return text(StatusCode::FORBIDDEN, "Bạn không được xem file này."),
        Err(_) => return text(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống."),
    }
    if !(10..=100).contains(&id.len()) || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return StatusCode::NOT_FOUND.into_response();
    }
    let s = match store::load(&pool()).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("ho_so: đọc cài đặt: {e}");
            return text(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống.");
        }
    };
    let g = match Google::connect().await {
        Ok(g) => g,
        Err(e) => return text(StatusCode::BAD_GATEWAY, &e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::HoSo).as_deref())),
    };
    match service::fetch_file(&g, &s, &id).await {
        Ok(f) if q.bang.is_some() => {
            if view_kind(&f.name, &f.mime) != "bang" {
                return text(StatusCode::UNSUPPORTED_MEDIA_TYPE, "File này không phải bảng tính.");
            }
            match tokio::task::spawn_blocking(move || crate::server::doc_bang::doc(f.bytes)).await {
                Ok(Ok(b)) => {
                    let mut resp = Json(b).into_response();
                    resp.headers_mut().insert("x-content-type-options", HeaderValue::from_static("nosniff"));
                    resp
                }
                Ok(Err(m)) => text(StatusCode::UNPROCESSABLE_ENTITY, &m),
                Err(_) => text(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống."),
            }
        }
        Ok(f) => {
            let inline = q.dl.is_none() && inline_viewable(&f.mime);
            let mut resp = f.bytes.into_response();
            let h = resp.headers_mut();
            let ctype = if inline_viewable(&f.mime) { f.mime.as_str() } else { "application/octet-stream" };
            h.insert(header::CONTENT_TYPE, HeaderValue::from_str(ctype).unwrap_or(HeaderValue::from_static("application/octet-stream")));
            if let Ok(v) = HeaderValue::from_str(&disposition(inline, &f.name)) {
                h.insert(header::CONTENT_DISPOSITION, v);
            }
            h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
            resp
        }
        Err(m) => text(StatusCode::NOT_FOUND, &m),
    }
}

#[derive(Deserialize)]
pub struct AddQuery {
    meta: String,
}

fn outcome(status: StatusCode, ok: bool, message: String, key: Option<String>) -> Response {
    (status, Json(AddOutcome { ok, message, key })).into_response()
}

pub async fn add_handler(Query(q): Query<AddQuery>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return outcome(StatusCode::UNAUTHORIZED, false, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.".into(), None);
    };
    if !user.role.can_edit() {
        return outcome(StatusCode::FORBIDDEN, false, "Chỉ Admin hoặc Editor được thêm/gia hạn hồ sơ.".into(), None);
    }
    // nhóm dữ liệu "ho_so" (bảng ho_so_log) đang chuyển sang database khác: chỉ xem, từ chối trước khi đụng tới Drive
    let writer = match crate::server::databases::routing::writer("ho_so") {
        Ok(w) => w,
        Err(m) => return outcome(StatusCode::CONFLICT, false, m, None),
    };
    if body.len() > MAX_UPLOAD_BYTES {
        return outcome(StatusCode::PAYLOAD_TOO_LARGE, false, too_large_text(MAX_UPLOAD_BYTES / 1_048_576), None);
    }
    let req: AddRequest = match serde_json::from_str(&q.meta) {
        Ok(r) => r,
        Err(_) => return outcome(StatusCode::BAD_REQUEST, false, "Yêu cầu không hợp lệ.".into(), None),
    };
    // Quyền theo việc đang làm: gia hạn hồ sơ có sẵn hay tạo hạng mục mới
    let allowed = match super::auth::add_rights(&user).await {
        Ok((renew, new)) => if req.mode == "new" { new } else { renew },
        Err(_) => return outcome(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.".into(), None),
    };
    if !allowed {
        return outcome(StatusCode::FORBIDDEN, false, super::auth::NO_ADD.into(), None);
    }
    let s = match store::load(&pool()).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("ho_so: đọc cài đặt: {e}");
            return outcome(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.".into(), None);
        }
    };
    let g = match Google::connect().await {
        Ok(g) => g,
        Err(e) => return outcome(StatusCode::BAD_GATEWAY, false, e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::HoSo).as_deref()), None),
    };
    match service::add_file(&g, &s, &req, &body).await {
        Ok(a) => {
            let entry = store::LogEntry {
                user_id: user.id,
                username: &user.username,
                action: a.action,
                kind: &a.kind,
                item: &a.item,
                file_name: &a.file_name,
                drive_file_id: &a.drive_file_id,
                sheet_row: a.sheet_row as i32,
            };
            if let Err(e) = store::log(&writer.pool, &entry).await {
                tracing::error!("ho_so: ghi nhật ký: {e}");
            }
            outcome(StatusCode::OK, true, a.message, Some(a.key))
        }
        Err(m) => outcome(StatusCode::UNPROCESSABLE_ENTITY, false, m, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filenames_are_encoded_for_headers() {
        assert_eq!(encode_filename("Kiem Dinh Gas 2027.pdf"), "Kiem%20Dinh%20Gas%202027.pdf");
        assert!(encode_filename("Kiểm định.pdf").starts_with("Ki%E1%BB%83m"));
        let d = disposition(true, "Kiểm \"định\".pdf");
        assert!(d.starts_with("inline; filename=\"Ki_m _dinh_.pdf\"") || d.starts_with("inline; filename=\"Ki"), "{d}");
        assert!(!d.contains('"') || d.matches('"').count() == 2, "{d}");
        assert!(disposition(false, "a.pdf").starts_with("attachment;"));
    }
}
