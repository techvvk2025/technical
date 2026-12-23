//! `GET /sua-chua/xuat?format=xlsx|csv&tab=…`: xuất danh sách phiếu ra Excel / CSV.
//!
//! Quyền: `suachua.export` (lớp chặn theo đường dẫn, `apps.rs`) và `suachua.view` (kiểm ở đây: xuất đi kèm quyền xem).
//! File chỉ có phiếu người tải được xem, theo đúng tab và bộ lọc của trang.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use super::repo::{self, Actor};
use crate::api::export::ExportParams;
use crate::server::export::{audit::DATASET_TICKETS, data::{ExportError, MAX_ROWS}, http as export, Table};
use crate::sua_chua::api::*;
use crate::sua_chua::logic;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    tab: String,
    hang_muc: String,
    thiet_bi: String,
    tim: String,
    ky: Option<String>,
    nam: Option<i32>,
}

impl ExportQuery {
    fn filter(&self) -> RepairFilter {
        RepairFilter {
            tab: self.tab.clone(),
            category_id: self.hang_muc.clone(),
            equipment_id: self.thiet_bi.clone(),
            search: self.tim.clone(),
            ky: self.ky.clone(),
            nam: self.nam,
            ..Default::default()
        }
    }
}

/// Tên phần đang xuất, dùng cho tiêu đề file và nhật ký: "Đang sửa", "Đã đóng · Tháng 12/2026".
fn scope_label(f: &RepairFilter) -> String {
    match f.tab.as_str() {
        "ALL" => "Mọi trạng thái".to_string(),
        TAB_IN_PROGRESS => "Đang sửa".to_string(),
        TAB_WAITING => "Đang chờ duyệt".to_string(),
        TAB_CLOSED => match repo::period_of(f) {
            Some(p) => format!("Đã đóng · {}", p.label()),
            None => "Đã đóng".to_string(),
        },
        _ => "Chờ xử lý".to_string(),
    }
}

fn file_name(f: &RepairFilter) -> &'static str {
    match f.tab.as_str() {
        "ALL" => "maintenance-required",
        TAB_IN_PROGRESS => "maintenance-required-dang-sua",
        TAB_WAITING => "maintenance-required-dang-cho-duyet",
        TAB_CLOSED => "maintenance-required-da-dong",
        _ => "maintenance-required-cho-xu-ly",
    }
}

fn row(i: RepairItem) -> Vec<String> {
    let text = |v: Option<String>| v.unwrap_or_default();
    vec![
        i.code,
        i.reported_at,
        logic::priority_label(&i.priority).to_string(),
        logic::status_text(&i.status, i.confirm_status.as_deref(), i.pending.as_deref()),
        i.target,
        text(i.equipment_code),
        i.category,
        i.location,
        i.description,
        i.quantity.to_string(),
        i.unit,
        i.department,
        i.requester,
        text(i.claimer),
        text(i.claimed_at),
        text(i.closed_at),
        i.reply.map(|r| r.text).unwrap_or_default(),
    ]
}

pub async fn table(pool: &sqlx::PgPool, a: &Actor, f: &RepairFilter) -> Result<Table, ExportError> {
    let items = repo::export_items(pool, a, f, MAX_ROWS + 1).await?;
    if items.len() as i64 > MAX_ROWS {
        return Err(ExportError::TooMany);
    }
    let heads = [
        ("MÃ PHIẾU", 16.0),
        ("NGÀY BÁO", 17.0),
        ("MỨC ĐỘ", 16.0),
        ("TRẠNG THÁI", 24.0),
        ("ĐỐI TƯỢNG", 34.0),
        ("ID THIẾT BỊ", 14.0),
        ("HẠNG MỤC", 20.0),
        ("VỊ TRÍ", 26.0),
        ("MÔ TẢ", 46.0),
        ("SỐ LƯỢNG", 11.0),
        ("ĐƠN VỊ", 10.0),
        ("BỘ PHẬN", 18.0),
        ("NGƯỜI BÁO", 22.0),
        ("NGƯỜI SỬA", 22.0),
        ("NGÀY NHẬN SỬA", 17.0),
        ("NGÀY ĐÓNG", 17.0),
        ("PHẢN HỒI KỸ THUẬT", 46.0),
    ];
    Ok(Table {
        sheet_name: crate::apps::SUACHUA_NAME.to_string(),
        preamble: vec![vec![format!("{} · {}", crate::apps::SUACHUA_NAME, scope_label(f))]],
        headers: heads.iter().map(|h| h.0.to_string()).collect(),
        rows: items.into_iter().map(row).collect(),
        widths: heads.iter().map(|h| h.1).collect(),
        centered_from: None,
        number_cols: Vec::new(),
    })
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    match crate::api::auth::feature_allowed(&user, "suachua.view").await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem danh sách này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let pool = crate::server::db::pool();
    let f = q.filter();
    let made = async {
        let actor = super::service::actor(&user).await?;
        let category = repo::category_name(pool, &f.category_id).await?;
        Ok::<_, ExportError>((table(pool, &actor, &f).await?, category))
    };
    let (table, category) = match made.await {
        Ok(v) => v,
        Err(e) => return export::error_response(e),
    };
    // Bộ lọc ghi vào nhật ký tải dữ liệu
    let mut scope = vec![scope_label(&f)];
    scope.extend(category.map(|c| format!("Hạng mục: {c}")));
    let log = ExportParams { status: scope.join(" · "), search: f.search.clone(), ..Default::default() };
    export::send(pool, user.id, &user.username, DATASET_TICKETS, file_name(&f), table, xlsx, &log).await
}
