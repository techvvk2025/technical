//! `GET /settings/du-lieu-chung/xuat?format=xlsx|csv&ds=…&tim=…`: xuất các mục đúng bộ lọc đang xem. Chỉ Admin.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use crate::api::du_lieu_chung::{DanhSach, Kieu, LocMuc, Muc, TinhTrang};
use crate::api::export::ExportParams;
use crate::server::auth::{http as auth_http, session};
use crate::server::export::data::{ExportError, MAX_ROWS};
use crate::server::export::{audit::DATASET_COMMON, http as export, Table};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    ds: String,
    tim: String,
    nguon: String,
    loai: String,
    du_an: String,
    tinh_trang: TinhTrang,
}

pub fn bang(ds: &DanhSach, muc: Vec<Muc>) -> Table {
    let mut headers: Vec<String> = ds.cot.iter().map(|c| c.ten.clone()).collect();
    headers.extend(["Nguồn".into(), "Trạng thái".into()]);
    let mut widths: Vec<f64> = ds.cot.iter().map(|c| if c.key == "ten" { 40.0 } else if c.kieu == Kieu::Ngay { 14.0 } else { 20.0 }).collect();
    widths.extend([22.0, 14.0]);
    Table {
        sheet_name: "Dữ liệu chung".into(),
        preamble: vec![vec![ds.ten.clone()]],
        headers,
        rows: muc
            .into_iter()
            .map(|m| {
                let mut r = m.o;
                r.extend([m.nguon, m.tinh_trang.ten().to_string()]);
                r
            })
            .collect(),
        widths,
        centered_from: None,
        number_cols: Vec::new(),
    }
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let user = match auth_http::session_token(&headers) {
        Some(t) => session::lookup(pool, &t).await.ok().flatten().filter(|u| !u.must_change_password),
        None => None,
    };
    let Some(user) = user else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    if !user.role.is_admin() {
        return export::text_error(StatusCode::FORBIDDEN, "Chỉ quản trị viên được tải dữ liệu này.");
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let loc = LocMuc { ds: q.ds, tim: q.tim, nguon: q.nguon, loai: q.loai, du_an: q.du_an, tinh_trang: q.tinh_trang, trang: 1 };
    let (ds, muc) = match super::muc::tat_ca(pool, &loc, MAX_ROWS + 1).await {
        Ok(Some(v)) => v,
        Ok(None) => return export::text_error(StatusCode::NOT_FOUND, "Không tìm thấy danh sách."),
        Err(e) => return export::error_response(ExportError::Db(e)),
    };
    if muc.len() as i64 > MAX_ROWS {
        return export::error_response(ExportError::TooMany);
    }
    let log = ExportParams { group: ds.ten.clone(), type_label: loc.loai.clone(), search: loc.tim.clone(), ..Default::default() };
    export::send(pool, user.id, &user.username, DATASET_COMMON, "du-lieu-chung", bang(&ds, muc), xlsx, &log).await
}
