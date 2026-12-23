//! `GET /settings/du-lieu-chung/xuat?format=xlsx|csv&ds=…&tim=…`: xuất các mục đúng bộ lọc đang xem. Chỉ Admin.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;
use sqlx::types::Uuid;

use crate::api::du_lieu_chung::{DanhSach, Kieu, KieuSo, LocMuc, LocSoSanh, Muc, SoSanh, TinhTrang};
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

/// Kiểm phiên, quyền (`admin` = chỉ Admin), định dạng. Trả (id, tên đăng nhập, là Excel).
pub(crate) async fn kiem(headers: &HeaderMap, format: &str, admin: bool) -> Result<(Uuid, String, bool), Response> {
    let user = match auth_http::session_token(headers) {
        Some(t) => session::lookup(crate::server::db::pool(), &t).await.ok().flatten().filter(|u| !u.must_change_password),
        None => None,
    };
    let Some(user) = user else {
        return Err(export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu."));
    };
    if admin && !user.role.is_admin() {
        return Err(export::text_error(StatusCode::FORBIDDEN, "Chỉ quản trị viên được tải dữ liệu này."));
    }
    match format {
        "csv" => Ok((user.id, user.username, false)),
        "xlsx" => Ok((user.id, user.username, true)),
        _ => Err(export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx).")),
    }
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let (id, ten, xlsx) = match kiem(&headers, &q.format, true).await {
        Ok(v) => v,
        Err(r) => return r,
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
    export::send(pool, id, &ten, DATASET_COMMON, "du-lieu-chung", bang(&ds, muc), xlsx, &log).await
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SoSanhQuery {
    format: String,
    ds: String,
    a: String,
    b: String,
    kieu: KieuSo,
}

pub fn bang_so_sanh(s: SoSanh, kieu: KieuSo) -> Table {
    let khac = kieu == KieuSo::Khac;
    let headers = if khac { vec!["ID Hạng mục".into(), "Cột".into(), format!("{} (A)", s.ten_a), format!("{} (B)", s.ten_b)] } else { vec!["ID Hạng mục".into(), "Tên hạng mục".into()] };
    Table {
        sheet_name: "So sánh nguồn".into(),
        preamble: vec![vec![format!("{}: {} (A) so với {} (B) · {}", s.ten_ds, s.ten_a, s.ten_b, kieu.ten())]],
        headers,
        rows: s.dong.into_iter().map(|d| if khac { vec![d.ma, d.cot, d.a, d.b] } else { vec![d.ma, d.a] }).collect(),
        widths: if khac { vec![20.0, 20.0, 40.0, 40.0] } else { vec![20.0, 40.0] },
        centered_from: None,
        number_cols: Vec::new(),
    }
}

/// `GET /tool/du-lieu-chung/xuat?format=xlsx|csv&ds=…&a=…&b=…&kieu=…`. Quyền `tool.dlc` do lớp `guard` kiểm.
pub async fn xuat_so_sanh(Query(q): Query<SoSanhQuery>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let (id, ten, xlsx) = match kiem(&headers, &q.format, false).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let loc = LocSoSanh { ds: q.ds, a: q.a, b: q.b, kieu: q.kieu, trang: 1 };
    let s = match super::so_sanh::trang(pool, &loc, MAX_ROWS + 1).await {
        Ok(Some(v)) => v,
        Ok(None) => return export::text_error(StatusCode::NOT_FOUND, "Không tìm thấy danh sách hoặc nguồn."),
        Err(e) => return export::error_response(ExportError::Db(e)),
    };
    if s.dong.len() as i64 > MAX_ROWS {
        return export::error_response(ExportError::TooMany);
    }
    let log = ExportParams { group: s.ten_ds.clone(), search: format!("{} / {}", s.ten_a, s.ten_b), ..Default::default() };
    export::send(pool, id, &ten, DATASET_COMMON, "so-sanh-nguon", bang_so_sanh(s, q.kieu), xlsx, &log).await
}
