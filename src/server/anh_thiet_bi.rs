//! Ảnh thiết bị: mỗi thiết bị một ảnh, app tự giữ trong database chính (không thêm cột vào Google Sheet).
//! - `POST /equipment/anh?ma=<mã>`: thân là ảnh JPEG đã nén ở trình duyệt. Quyền Sửa thiết bị.
//! - `GET  /equipment/anh/{id}`: xem ảnh. Quyền Danh sách thiết bị.

use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup::THIET_BI, routing};

pub const TOI_DA: usize = 2 * 1024 * 1024;

/// Ảnh đang dùng của các mã: mã viết hoa -> id ảnh.
pub async fn cua(main: &PgPool, ma: &[String]) -> Result<HashMap<String, String>, sqlx::Error> {
    if ma.is_empty() {
        return Ok(HashMap::new());
    }
    let hoa: Vec<String> = ma.iter().map(|m| m.to_uppercase()).collect();
    let rows: Vec<(String, Uuid)> = sqlx::query_as("SELECT upper(ma), id FROM anh_thiet_bi WHERE bo_luc IS NULL AND upper(ma) = ANY($1)").bind(&hoa).fetch_all(main).await?;
    Ok(rows.into_iter().map(|(m, id)| (m, id.to_string())).collect())
}

/// Đổi (`anh` có nội dung) hoặc bỏ ảnh. `None` = không có thiết bị này.
pub async fn dat(main: &PgPool, nguoi: Uuid, ma: &str, anh: Option<&[u8]>) -> Result<Option<()>, sqlx::Error> {
    let tb: Option<(Uuid, String)> = sqlx::query_as("SELECT id, code FROM equipment WHERE upper(code) = upper($1) AND deleted_at IS NULL")
        .bind(ma.trim())
        .fetch_optional(&routing::pool_or(THIET_BI, main))
        .await?;
    let Some((id, ma)) = tb else { return Ok(None) };
    let mut tx = main.begin().await?;
    // Hai người đổi cùng lúc: lần lượt, người sau thắng
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('anh_thiet_bi:' || upper($1), 0))").bind(&ma).execute(&mut *tx).await?;
    let cu = sqlx::query("UPDATE anh_thiet_bi SET bo_luc = now() WHERE upper(ma) = upper($1) AND bo_luc IS NULL").bind(&ma).execute(&mut *tx).await?.rows_affected() > 0;
    if let Some(d) = anh {
        sqlx::query("INSERT INTO anh_thiet_bi (ma, du_lieu, nguoi_id) VALUES ($1, $2, $3)").bind(&ma).bind(d).bind(nguoi).execute(&mut *tx).await?;
    }
    let viec = match (cu, anh.is_some()) {
        (false, false) => return Ok(Some(())),
        (false, true) => "Thêm ảnh",
        (true, true) => "Đổi ảnh",
        (true, false) => "Bỏ ảnh",
    };
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'equipment', $2, 'UPDATE', $3)")
        .bind(nguoi)
        .bind(id)
        .bind(format!("{viec} thiết bị {ma}"))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some(()))
}

async fn nguoi_dung(headers: &HeaderMap) -> Option<AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(crate::server::db::pool(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}

fn tra(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "ok": status == StatusCode::OK, "message": message }))).into_response()
}

#[derive(Deserialize)]
pub struct Hoi {
    ma: String,
}

pub async fn gui_len(Query(q): Query<Hoi>, headers: HeaderMap, than: Bytes) -> Response {
    let Some(user) = nguoi_dung(&headers).await else {
        return tra(StatusCode::UNAUTHORIZED, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.");
    };
    // Công tắc tính năng do lớp `guard` kiểm; ở đây kiểm vai trò
    if !user.role.can_edit() {
        return tra(StatusCode::FORBIDDEN, "Bạn không được dùng tính năng này.");
    }
    if than.len() > TOI_DA {
        return tra(StatusCode::PAYLOAD_TOO_LARGE, "Ảnh quá lớn.");
    }
    // Trình duyệt luôn nén thành JPEG; không tin tiêu đề gửi kèm, xem byte đầu
    if !than.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return tra(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Ảnh không đúng định dạng.");
    }
    match dat(crate::server::db::pool(), user.id, &q.ma, Some(&than)).await {
        Ok(Some(())) => tra(StatusCode::OK, "Đã lưu ảnh."),
        Ok(None) => tra(StatusCode::NOT_FOUND, "Không tìm thấy thiết bị."),
        Err(e) => {
            tracing::error!("ảnh thiết bị: lưu: {e}");
            tra(StatusCode::INTERNAL_SERVER_ERROR, "Không lưu được ảnh, vui lòng thử lại.")
        }
    }
}

pub async fn xem(Path(id): Path<String>, headers: HeaderMap) -> Response {
    if nguoi_dung(&headers).await.is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(id) = id.parse::<Uuid>() else { return StatusCode::NOT_FOUND.into_response() };
    match sqlx::query_scalar::<_, Vec<u8>>("SELECT du_lieu FROM anh_thiet_bi WHERE id = $1 AND bo_luc IS NULL").bind(id).fetch_optional(crate::server::db::pool()).await {
        // Đổi ảnh là đổi id, nên trình duyệt giữ lại được, rê chuột lần sau không tải lại
        Ok(Some(d)) => ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "private, max-age=604800, immutable"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], d).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!("ảnh thiết bị: đọc: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cần TEST_DATABASE_URL (XÓA SẠCH schema public: chỉ database thử, chạy `--test-threads=1`).
    #[tokio::test]
    async fn doi_va_bo_anh() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return;
        };
        let p = PgPool::connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
        crate::server::db::run_migrations(&p).await.unwrap();
        let me: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Thử', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO equipment_groups (name) VALUES ('Nhóm thử') ON CONFLICT DO NOTHING; \
             INSERT INTO equipment (code, name, group_id, frequency_label, frequency_months) SELECT 'ZT0001', 'Máy thử', id, '1 tháng', 1 FROM equipment_groups LIMIT 1;",
        )
        .execute(&p)
        .await
        .unwrap();
        let dang = || async { cua(&p, &["zt0001".into()]).await.unwrap().remove("ZT0001") };

        assert!(dat(&p, me, "KHONGCO", Some(b"x")).await.unwrap().is_none(), "không có thiết bị thì không lưu");
        assert_eq!(dang().await, None);
        dat(&p, me, " zt0001 ", Some(b"mot")).await.unwrap().unwrap();
        let a = dang().await.unwrap();
        dat(&p, me, "ZT0001", Some(b"hai")).await.unwrap().unwrap();
        let b = dang().await.unwrap();
        assert_ne!(a, b, "đổi ảnh là đổi id để trình duyệt không dùng ảnh cũ");
        dat(&p, me, "ZT0001", None).await.unwrap().unwrap();
        dat(&p, me, "ZT0001", None).await.unwrap().unwrap();
        assert_eq!(dang().await, None);
        let con: i64 = sqlx::query_scalar("SELECT count(*) FROM anh_thiet_bi").fetch_one(&p).await.unwrap();
        assert_eq!(con, 2, "bỏ ảnh chỉ đánh dấu, không xóa");
        let ls: Vec<String> = sqlx::query_scalar("SELECT summary FROM maintenance_history WHERE entity_type = 'equipment' ORDER BY summary").fetch_all(&p).await.unwrap();
        assert_eq!(ls, ["Bỏ ảnh thiết bị ZT0001", "Thêm ảnh thiết bị ZT0001", "Đổi ảnh thiết bị ZT0001"]);
    }
}
