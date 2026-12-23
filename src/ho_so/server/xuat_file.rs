//! `GET /ho-so/xuat?format=xlsx|csv&tinh_trang=…&loai=…&tim=…`: xuất Danh sách hồ sơ đúng bộ lọc đang xem.
//! Quyền: `hoso.export` (lớp chặn theo đường dẫn, `apps.rs`) và `hoso.view` (kiểm ở đây: xuất đi kèm quyền xem).

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use crate::api::export::ExportParams;
use crate::ho_so::api::ItemRow;
use crate::server::export::{audit::DATASET_RECORDS, http as export, Table};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    tinh_trang: String,
    loai: String,
    tim: String,
}

/// Bảng xuất: STT đánh lại theo danh sách đang lọc, như trên màn hình.
pub fn table(rows: &[ItemRow], status: &str, kind: &str, search: &str) -> Table {
    let status = if status.is_empty() { "all" } else { status };
    let heads = [
        ("STT", 7.0),
        ("DANH MỤC", 44.0),
        ("LOẠI", 20.0),
        ("MỨC ĐỘ", 14.0),
        ("TẦN SUẤT", 14.0),
        ("HIỆU LỰC TỪ", 14.0),
        ("HIỆU LỰC ĐẾN", 14.0),
        ("TÌNH TRẠNG", 22.0),
        ("ĐƠN GIÁ", 16.0),
        ("GHI CHÚ", 40.0),
    ];
    let rows = rows
        .iter()
        .filter(|r| r.matches(status, kind, search))
        .enumerate()
        .map(|(i, r)| {
            vec![
                (i + 1).to_string(),
                r.name.clone(),
                r.kind.clone(),
                r.priority.clone(),
                r.freq.clone(),
                r.start.clone(),
                r.end.clone(),
                r.label.clone(),
                r.price.clone(),
                r.note.clone(),
            ]
        })
        .collect();
    Table {
        sheet_name: "Danh sách hồ sơ".into(),
        preamble: vec![vec!["Danh sách hồ sơ".into()]],
        headers: heads.iter().map(|h| h.0.to_string()).collect(),
        rows,
        widths: heads.iter().map(|h| h.1).collect(),
        centered_from: None,
        number_cols: Vec::new(),
    }
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    match crate::api::auth::feature_allowed(&user, "hoso.view").await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem danh sách này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let list = match super::service::list_view(&user).await {
        Ok(v) if !v.configured => return export::text_error(StatusCode::CONFLICT, "Chưa khai báo nguồn dữ liệu cho Hồ sơ."),
        Ok(v) => v,
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    };
    // Không đọc được Google Sheet: báo lỗi, không trả file trống
    if list.problem.is_some() {
        return export::text_error(StatusCode::BAD_GATEWAY, "Chưa đọc được Google Sheet của Hồ sơ, thử lại sau.");
    }
    let t = table(&list.rows, &q.tinh_trang, &q.loai, &q.tim);
    let status = list.rows.iter().find(|r| r.status == q.tinh_trang).map(|r| r.label.clone()).unwrap_or_default();
    let log = ExportParams { status, type_label: q.loai.clone(), search: q.tim.clone(), ..Default::default() };
    export::send(crate::server::db::pool(), user.id, &user.username, DATASET_RECORDS, "danh-sach-ho-so", t, xlsx, &log).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, kind: &str, status: &str) -> ItemRow {
        ItemRow {
            key: name.into(), stt: "9".into(), name: name.into(), kind: kind.into(), priority: String::new(), priority_class: String::new(),
            freq: "1 năm".into(), start: "01/01/2026".into(), end: "31/12/2026".into(), status: status.into(), label: "Còn hiệu lực".into(),
            days: 1, has_file: true, price: "3.200.000".into(), note: String::new(),
        }
    }

    #[test]
    fn bang_theo_bo_loc_va_danh_lai_stt() {
        let rows = [row("Hệ thống gaz", "Kiểm định", "g"), row("Hệ thống PCCC", "Kiểm định", "r"), row("Bảo hiểm xe", "Bảo hiểm", "g")];
        assert_eq!(table(&rows, "", "", "").rows.len(), 3);
        let t = table(&rows, "g", "", "");
        assert_eq!(t.rows.iter().map(|r| (r[0].as_str(), r[1].as_str())).collect::<Vec<_>>(), [("1", "Hệ thống gaz"), ("2", "Bảo hiểm xe")]);
        assert_eq!(table(&rows, "", "Kiểm định", "pccc").rows.len(), 1);
        assert_eq!((t.headers.len(), t.widths.len(), t.rows[0].len()), (10, 10, 10));
        assert_eq!(crate::ho_so::api::export_query("all", "", ""), "");
        assert_eq!(crate::ho_so::api::export_query("g", "", "a b"), "tinh_trang=g&tim=a%20b");
    }
}
