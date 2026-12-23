//! Lịch sử bảo trì: các lần bảo trì đã thực hiện (đồng bộ từ Google Sheet, nhập từ file CSV hoặc thêm tay).
//! Kế hoạch năm/tháng và Tổng quan tự tính từ dữ liệu này (xem `server/auto_plan.rs`).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;
use crate::api::plan::{HistoryFacets, PlanOptions, PlanQuery};
use crate::components::ui::DeviceChoice;

/// Rows per page of the history page (D6).
pub const HISTORY_PAGE_SIZE: i64 = 30;
pub const DEFAULT_PAGE_SIZE: i64 = 50;

/// Nguồn của một dòng lịch sử. Mã khớp cột `maintenance_log_entries.origin`.
pub const ORIGIN_SHEET: &str = "sheet";
pub const ORIGIN_FILE: &str = "file";
pub const ORIGIN_MANUAL: &str = "manual";
pub const ORIGINS: [&str; 3] = [ORIGIN_SHEET, ORIGIN_FILE, ORIGIN_MANUAL];

pub fn origin_label(code: &str) -> &'static str {
    match code {
        ORIGIN_SHEET => "Google Sheet",
        ORIGIN_FILE => "File nhập",
        ORIGIN_MANUAL => "Nhập tay",
        _ => "Không rõ",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryFilter {
    /// 0 = cả năm; 1..=12 = một tháng
    pub month: i32,
    pub group: String,
    /// Loại thiết bị ("" = tất cả); dòng của ID chưa có trong danh sách so với cột LOẠI ghi trên Sheet.
    pub type_label: String,
    /// "" = tất cả, hoặc một trong `ORIGINS`
    pub origin: String,
    pub search: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for HistoryFilter {
    fn default() -> Self {
        Self {
            month: 0,
            group: String::new(),
            type_label: String::new(),
            origin: String::new(),
            search: String::new(),
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    /// dd/mm/yyyy
    pub date: String,
    pub code: String,
    /// Tên trong danh sách thiết bị; nếu ID chưa có thì lấy tên ghi trong sheet.
    pub name: String,
    /// Loại của thiết bị; ID chưa có trong danh sách thì lấy cột LOẠI ghi trên Sheet.
    pub type_label: String,
    pub group_name: String,
    pub form: String,
    pub content: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
    pub origin: String,
    /// ID có trong danh sách thiết bị đang quản lý?
    pub known: bool,
    /// Chỉ ở dòng gần nhất của thiết bị có tần suất: ngày bảo trì gần nhất + tần suất (dd/mm/yyyy). Rỗng = không có.
    pub next_due: String,
    pub next_overdue: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryStats {
    pub entries: i64,
    pub devices: i64,
    pub sheet: i64,
    pub file: i64,
    pub manual: i64,
    /// Số ID khác nhau chưa có trong danh sách thiết bị.
    pub unknown_devices: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryRows {
    pub year: i32,
    /// Hôm nay (giờ Việt Nam), dạng YYYY-MM-DD.
    pub today: String,
    pub items: Vec<HistoryItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub stats: HistoryStats,
}

impl HistoryRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

/// One page of the history list for the page's URL filters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryPageData {
    pub year: i32,
    /// 0 = whole year.
    pub month: u32,
    /// Normalized filters (nam = Some(year)); status/calendar always default.
    pub filter: PlanQuery,
    /// Today (Vietnam, server clock), ISO yyyy-mm-dd — default date of the add form.
    pub today: String,
    pub items: Vec<HistoryItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// The user may add (feature `maintenance.history_add`). Display only; writes check again.
    pub can_add: bool,
    /// The user may delete (role EDITOR+ and feature `maintenance.history_delete`). Display only; writes check again.
    pub can_delete: bool,
    /// Values of the Loại, Nhóm, Tháng boxes that still have rows.
    pub facets: HistoryFacets,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// History page for the URL filters (`None` = the user may not see it). Called during SSR the HTTP guard does not run,
/// so the feature is checked here too.
#[server(prefix = "/api/maintenance")]
pub async fn history_page(q: PlanQuery) -> Result<Option<HistoryPageData>, ServerFnError> {
    use chrono::Datelike;

    use crate::api::auth::{feature_allowed, require_user};
    use crate::api::plan::PlanStatus;
    use crate::server::{auto_plan, db, history};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.history_view").await? {
        return Ok(None);
    }
    let q = PlanQuery { status: PlanStatus::All, calendar: false, ..q.normalized() };
    let today = auto_plan::today_vn();
    let year = q.nam.unwrap_or(today.year());
    let month = q.thang.unwrap_or(0);
    let filter = HistoryFilter {
        month: month as i32,
        group: q.group.clone(),
        type_label: q.type_label.clone(),
        origin: String::new(),
        search: String::new(),
        page: q.page,
        page_size: HISTORY_PAGE_SIZE,
    };
    let (rows, facets) = tokio::try_join!(history::list(db::pool(), year, &filter, today), history::facets(db::pool(), year, &filter)).map_err(db_error)?;
    let can_add = feature_allowed(&user, "maintenance.history_add").await?;
    let can_delete = user.role.can_edit() && feature_allowed(&user, "maintenance.history_delete").await?;
    Ok(Some(HistoryPageData {
        year,
        month,
        filter: PlanQuery { nam: Some(year), page: rows.page, ..q },
        today: today.to_string(),
        items: rows.items,
        total: rows.total,
        page: rows.page,
        page_size: rows.page_size,
        can_add,
        can_delete,
        facets,
    }))
}

/// Choices of the filter boxes of the history page (groups, types, years, today). Gated by the page's own feature, so a
/// user without `maintenance.equipment_view` still gets them (D9).
#[server(prefix = "/api/maintenance")]
pub async fn history_filter_options() -> Result<PlanOptions, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{auto_plan, db, plan_page};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.history_view").await? {
        return Err(ServerFnError::new("Bạn không có quyền xem Lịch sử bảo trì."));
    }
    plan_page::options(db::pool(), auto_plan::today_vn()).await.map_err(db_error)
}

/// Dữ liệu của form "Bảo trì thiết bị".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryFormOptions {
    pub devices: Vec<DeviceChoice>,
    /// Người đang đăng nhập = "Người thực hiện" mặc định.
    pub me: String,
    /// Người chọn được ở "Người hỗ trợ" (bộ phận chọn ở Cài đặt ứng dụng › Bảo trì); `None` = chưa có bộ phận.
    pub helpers: Option<Vec<String>>,
}

/// Danh sách ID + tên thiết bị đang quản lý, để chọn khi thêm một lần bảo trì. Ai được bật
/// "Thêm lần bảo trì" ở Cài đặt ứng dụng thì dùng được (read.md L041).
#[server(prefix = "/api/maintenance")]
pub async fn history_device_options() -> Result<HistoryFormOptions, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{db, history};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.history_add").await? {
        return Err(ServerFnError::new("Bạn không có quyền thêm lần bảo trì."));
    }
    let (devices, helpers) = tokio::try_join!(history::device_options(db::pool()), crate::server::nguoi_ho_tro::support_people(db::pool())).map_err(db_error)?;
    Ok(HistoryFormOptions { devices, me: user.full_name, helpers })
}

/// Thêm một lần bảo trì (nhập tay). Chuỗi rỗng = không có. `date` dạng dd/mm/yyyy hoặc yyyy-mm-dd.
#[server(prefix = "/api/maintenance")]
pub async fn add_history_entry(
    code: String,
    date: String,
    form: String,
    content: String,
    performed_by: String,
    helper: String,
    note: String,
) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::history::{self, HistoryError, NewEntry};
    use crate::server::{auto_plan, db};

    // Theo dòng "Thêm lần bảo trì" ở Cài đặt ứng dụng, gồm cả Người theo dõi (L041); Xóa vẫn chỉ Người quản trị trở lên.
    let Ok(user) = require_user().await else {
        return Ok(MutationResult::failure("Phiên đăng nhập đã hết hạn."));
    };
    if !feature_allowed(&user, "maintenance.history_add").await? {
        return Ok(MutationResult::failure("Bạn không có quyền thêm lịch sử bảo trì."));
    }
    let pool = db::pool();
    let today = auto_plan::today(pool).await.map_err(db_error)?;
    // Để trống "Người thực hiện" = người tạo; "Người hỗ trợ" chỉ nhận người của bộ phận đã chọn ở Cài đặt ứng dụng
    let performed_by = if performed_by.trim().is_empty() { user.full_name.clone() } else { performed_by };
    if !helper.trim().is_empty() {
        let list = crate::server::nguoi_ho_tro::support_people(pool).await.map_err(db_error)?.unwrap_or_default();
        if let Some(la) = helper.split(", ").find(|h| !list.iter().any(|x| x.trim() == h.trim())) {
            return Ok(MutationResult::failure(format!("\"{}\" không có trong danh sách người hỗ trợ. Đóng form, mở lại rồi chọn lại.", la.trim())));
        }
    }
    let entry = NewEntry { code, date, form, content, performed_by, helper, note };
    match history::add_entry(pool, user.id, entry, today).await {
        Ok(message) => {
            crate::server::ghi_sheet::ghi_nen(pool, crate::server::ghi_sheet::BAO_TRI);
            Ok(MutationResult { ok: true, message, code: String::new() })
        }
        Err(HistoryError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(HistoryError::Db(e)) => Err(db_error(e)),
    }
}

/// Xóa một lần bảo trì (B6: mọi dòng). Dòng có trên Google Sheet thì chờ Admin duyệt mới xóa trên Sheet.
#[server(prefix = "/api/maintenance")]
pub async fn delete_history_entry(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::history::{self, HistoryError};
    use crate::server::db;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure("Bạn không có quyền xóa lịch sử bảo trì, hoặc phiên đăng nhập đã hết hạn."));
    };
    match history::delete_entry(db::pool(), user.id, &id).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(HistoryError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(HistoryError::Db(e)) => Err(db_error(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_count() {
        let rows = |total, size| HistoryRows {
            year: 2026,
            today: String::new(),
            items: vec![],
            total,
            page: 1,
            page_size: size,
            stats: HistoryStats::default(),
        };
        assert_eq!(rows(0, 50).total_pages(), 1);
        assert_eq!(rows(50, 50).total_pages(), 1);
        assert_eq!(rows(51, 50).total_pages(), 2);
    }
}
