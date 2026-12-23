//! Đường dẫn HTTP thuần của Sửa chữa (ngoài Leptos):
//! - `POST /sua-chua/anh?repair=<id>&stage=REQUEST|RESULT|UPDATE`: thân là nội dung ảnh (JPEG/PNG/WebP, đã nén ở trình duyệt).
//! - `GET  /sua-chua/anh/{id}`: xem ảnh (cần đăng nhập và được phép xem yêu cầu chứa ảnh).
//!
//! Ảnh được lưu vào database NGAY; sau đó thử tải lên Google Drive. Drive trục trặc thì ảnh vẫn xem được và được
//! tải lên sau (chờ tải lên), phiếu không bị mất.

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

use super::google::Google;
use super::repo;
use crate::sua_chua::logic;

#[derive(Serialize, Deserialize)]
pub struct PhotoOutcome {
    pub ok: bool,
    pub message: String,
}

fn pool() -> sqlx::PgPool {
    crate::server::db::pool().clone()
}

fn reply(status: StatusCode, ok: bool, message: &str) -> Response {
    (status, Json(PhotoOutcome { ok, message: message.to_string() })).into_response()
}

#[derive(Deserialize)]
pub struct UploadQuery {
    repair: String,
    stage: String,
    /// Mã lần gửi của trình duyệt: mất mạng lúc chờ trả lời thì gửi lại cùng mã
    #[serde(default)]
    lan: String,
}

/// Các mã lần gửi vừa lưu xong (200 mã gần nhất, trong bộ nhớ). `them`: ghi nhận; trả về mã đã có chưa.
fn da_nhan(lan: &str, them: bool) -> bool {
    static GAN_DAY: std::sync::Mutex<std::collections::VecDeque<String>> = std::sync::Mutex::new(std::collections::VecDeque::new());
    let mut ds = GAN_DAY.lock().unwrap_or_else(|e| e.into_inner());
    let co = ds.iter().any(|x| x == lan);
    if them && !co {
        if ds.len() >= 200 {
            ds.pop_front();
        }
        ds.push_back(lan.chars().take(40).collect());
    }
    co
}

pub async fn upload_handler(Query(q): Query<UploadQuery>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return reply(StatusCode::UNAUTHORIZED, false, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.");
    };
    if body.is_empty() {
        return reply(StatusCode::BAD_REQUEST, false, "Ảnh trống.");
    }
    if body.len() > logic::MAX_PHOTO_BYTES {
        return reply(StatusCode::PAYLOAD_TOO_LARGE, false, &format!("Ảnh lớn hơn {} MB.", logic::MAX_PHOTO_BYTES / 1_048_576));
    }
    // Không tin Content-Type do trình duyệt gửi: xem vài byte đầu
    let Some((mime, ext)) = logic::sniff_image(&body) else {
        return reply(StatusCode::UNSUPPORTED_MEDIA_TYPE, false, "Chỉ nhận ảnh JPEG, PNG hoặc WebP.");
    };
    if !matches!(q.stage.as_str(), "REQUEST" | "RESULT" | "UPDATE") {
        return reply(StatusCode::BAD_REQUEST, false, "Yêu cầu không hợp lệ.");
    }
    let actor = match super::service::actor(&user).await {
        Ok(a) => a,
        Err(e) => {
            tracing::error!("sua_chua: đọc quyền: {e}");
            return reply(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.");
        }
    };
    if !q.lan.is_empty() && da_nhan(&q.lan, false) {
        return reply(StatusCode::OK, true, "Đã lưu ảnh.");
    }
    let p = pool();
    let target = match repo::photo_target(&p, &actor, &q.repair, &q.stage).await {
        Ok(t) => t,
        Err(repo::RepairError::Invalid(m)) => return reply(StatusCode::UNPROCESSABLE_ENTITY, false, &m),
        Err(repo::RepairError::Db(e)) => {
            tracing::error!("sua_chua: kiểm quyền ảnh: {e}");
            return reply(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.");
        }
    };
    let seq: i64 = sqlx::query_scalar("SELECT count(*) + 1 FROM facility_repair_photos WHERE repair_id = $1 AND stage = $2")
        .bind(target.repair_id)
        .bind(&q.stage)
        .fetch_one(&super::repo::data(&p))
        .await
        .unwrap_or(1);
    let file_name = format!("{}_{}_{}.{}", target.code, match q.stage.as_str() { "REQUEST" => "bao", "UPDATE" => "cap-nhat", _ => "ket-qua" }, seq, ext);
    match repo::photo_insert(&p, &actor, &target, &q.stage, &file_name, mime, &body).await {
        Ok(_) => {}
        Err(e) => {
            tracing::error!("sua_chua: lưu ảnh: {e}");
            return reply(StatusCode::INTERNAL_SERVER_ERROR, false, "Không lưu được ảnh, vui lòng thử lại.");
        }
    }

    // Ảnh đã nằm trong database: trả lời ngay, KHÔNG chờ Google (L038). Bộ lập lịch đưa lên Drive ở phía sau.
    if !q.lan.is_empty() {
        da_nhan(&q.lan, true);
    }
    crate::server::sync_schedule::wake();
    reply(StatusCode::OK, true, "Đã lưu ảnh.")
}

pub async fn photo_handler(Path(id): Path<String>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let p = pool();
    let actor = match super::service::actor(&user).await {
        Ok(a) => a,
        Err(e) => {
            tracing::error!("sua_chua: đọc quyền: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let photo = match repo::photo_get(&p, &actor, &id).await {
        Ok(Some(f)) => f,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!("sua_chua: đọc ảnh: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let bytes = match (photo.data, photo.drive_file_id) {
        (Some(d), _) => d,
        (None, Some(file_id)) => match Google::connect().await {
            Ok(g) => match g.download(&file_id).await {
                Ok(b) => b,
                Err(e) => return (StatusCode::BAD_GATEWAY, e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua).as_deref())).into_response(),
            },
            Err(e) => return (StatusCode::BAD_GATEWAY, e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua).as_deref())).into_response(),
        },
        (None, None) => return StatusCode::NOT_FOUND.into_response(),
    };
    // Chỉ phục vụ đúng loại ảnh đã lưu (kiểm lại bằng byte đầu, không tin dữ liệu cũ)
    let Some((mime, _)) = logic::sniff_image(&bytes) else { return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response() };
    let _ = photo.mime;
    let mut resp = bytes.into_response();
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=86400"));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("inline"));
    let _ = photo.name;
    resp
}
