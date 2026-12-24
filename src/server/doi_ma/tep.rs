//! Đưa bảng ID bằng file Excel, tải bảng đang soạn và một lần đổi. Quyền `tool.doi_ma` do lớp `guard` kiểm theo đường dẫn.

use axum::body::Bytes;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use super::{chay, soan};
use crate::api::export::ExportParams;
use crate::server::chuyen_doi::nguon::{self, Doc};
use crate::server::chuyen_doi::xuat::{bang, nguoi, tra, Meta};
use crate::server::db::pool;
use crate::server::export::{audit::DATASET_TOOL, http as export};
use crate::tool::kieu::KetQua;

#[derive(Deserialize)]
struct TepMeta {
    file_name: String,
    #[serde(default)]
    tab: String,
}

/// Nhận một bảng đã đọc, hoặc trả các tab để chọn.
pub async fn nhan(me: sqlx::types::Uuid, d: Result<Doc, String>) -> Result<KetQua, sqlx::Error> {
    match d {
        Ok(Doc::Xong(n)) => soan::nhan(pool(), me, &n).await,
        Ok(Doc::ChonTab(tab)) => Ok(KetQua { tab, message: "File có nhiều tab. Chọn một tab.".into(), ..Default::default() }),
        Err(m) => Ok(KetQua::loi(m)),
    }
}

/// `POST /tool/doi-ma/tep?meta={file_name,tab}`, thân là file Excel.
pub async fn tep(Query(q): Query<Meta>, headers: HeaderMap, than: Bytes) -> Response {
    let Some(me) = nguoi(&headers).await else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    if !me.role.can_edit() {
        return export::text_error(StatusCode::FORBIDDEN, "Bạn không có quyền sửa.");
    }
    let Ok(m) = serde_json::from_str::<TepMeta>(&q.meta) else { return export::text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    let duoi = m.file_name.rsplit('.').next().unwrap_or_default().to_lowercase();
    if !["xlsx", "xlsm", "xls", "ods"].contains(&duoi.as_str()) {
        return tra(KetQua::loi("Chỉ nhận file Excel (.xlsx, .xls)."));
    }
    let d = nguon::doc_excel(m.file_name.chars().take(200).collect(), than.to_vec(), m.tab).await;
    tra(nhan(me.id, d).await.unwrap_or_else(|e| KetQua::loi(nguon::loi_db(e))))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Loc {
    format: String,
    /// Rỗng = bảng đang soạn
    lan: String,
}

/// `GET /tool/doi-ma/xuat?format=xlsx|csv[&lan=…]`
pub async fn xuat(headers: HeaderMap, Query(q): Query<Loc>) -> Response {
    let Some(me) = nguoi(&headers).await else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    let dau = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let t = if q.lan.is_empty() {
        soan::het_dong(pool(), me.id).await.map(|ds| {
            let dong = ds.into_iter().map(|d| vec![d.ma, d.ma_moi, d.ten_moi, d.ten, d.nhom, d.vi_tri, d.loi, d.nhac]).collect();
            ("bang-doi-id", bang("Đổi ID", dau(&["ID cũ", "ID mới", "Tên mới", "Tên đang dùng", "Nhóm", "Vị trí", "Lỗi", "Nhắc"]), dong))
        })
    } else {
        chay::mot_lan(pool(), &q.lan).await.map(|ds| {
            let dong = ds.into_iter().map(|d| vec![d.ma_cu, d.ma_moi, d.ten_cu, d.ten_moi]).collect();
            ("lan-doi-id", bang("Lần đổi ID", dau(&["ID cũ", "ID mới", "Tên cũ", "Tên mới"]), dong))
        })
    };
    let (ten, t) = match t {
        Ok(t) => t,
        Err(e) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, &nguon::loi_db(e)),
    };
    let log = ExportParams { search: q.lan, status: "doi-ma".into(), ..Default::default() };
    export::send(pool(), me.id, &me.username, DATASET_TOOL, ten, t, q.format != "csv", &log).await
}
