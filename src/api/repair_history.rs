//! Lịch sử sửa chữa (Bảo trì): dòng từ Google Sheet, dòng nhập tay và phiếu MAINTENANCE REQUIRED đã hoàn thành có gắn
//! thiết bị (B9). Lọc và trang nằm trên URL (cùng `PlanQuery` với Lịch sử bảo trì). Thêm tay / xóa dòng thêm tay theo
//! "Sửa chữa thiết bị" (`maintenance.repair_add`) và "Xóa lần sửa chữa" (`maintenance.repair_delete`), người dùng chọn 1b 2a 3a 4a.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;
use crate::api::plan::{HistoryFacets, PlanOptions, PlanQuery};

/// Rows per page of the repair history page.
pub const REPAIR_PAGE_SIZE: i64 = 30;

/// Prefix of `RepairHistoryItem::id` for rows of `repair_log_entries` (sheet or typed by hand).
pub const ID_LOG: &str = "log:";
/// Prefix of `RepairHistoryItem::id` for finished MAINTENANCE REQUIRED tickets.
pub const ID_TICKET: &str = "mr:";
/// `repair_log_entries.origin` of a row added by hand in the app (2a; Sheet rows are `'sheet'`).
pub const ORIGIN_MANUAL: &str = "manual";

/// One device of the "Sửa chữa thiết bị" form (4a): the name and the location are filled in read-only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairDeviceChoice {
    pub code: String,
    pub name: String,
    pub location: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairFilter {
    /// 0 = whole year; 1..=12 = one month
    pub month: i32,
    pub group: String,
    pub type_label: String,
    /// Starts at 1
    pub page: i64,
    pub page_size: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairHistoryItem {
    /// `log:<uuid>` (sheet / manual row) or `mr:<uuid>` (finished ticket)
    pub id: String,
    /// dd/mm/yyyy; empty when absent
    pub recorded_on: String,
    pub started_on: String,
    pub completed_on: String,
    /// May be empty: an incident that is not tied to a device.
    pub code: String,
    /// Device name, or the incident description when the row has no known device.
    pub name: String,
    pub location: String,
    pub type_label: String,
    pub group_name: String,
    /// Condition / error code
    pub status: String,
    pub cause: String,
    pub solution: String,
    pub status_after: String,
    pub entered_by: String,
    /// The code is in the device list (links to the device page)
    pub known: bool,
    /// Ticket code (`SC-…`) of a finished ticket; empty for sheet / manual rows.
    pub ticket: String,
    /// Added by hand in the app (3a): only these rows can be deleted.
    #[serde(default)]
    pub deletable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairRows {
    pub items: Vec<RepairHistoryItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Phần 2 (D3 a): tên nhóm dữ liệu chưa tải được (database không trả lời); trang hiện phần có được.
    #[serde(default)]
    pub missing: Vec<String>,
}

impl RepairRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

/// One page of the repair history for the page's URL filters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairPageData {
    pub year: i32,
    /// 0 = whole year.
    pub month: u32,
    /// Normalized filters (nam = Some(year)); status/calendar always default.
    pub filter: PlanQuery,
    pub items: Vec<RepairHistoryItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Phần 2 (D3 a): nhóm chưa tải được.
    #[serde(default)]
    pub missing: Vec<String>,
    /// Today (Vietnam, server clock), ISO yyyy-mm-dd: default date of the add form.
    #[serde(default)]
    pub today: String,
    /// "Sửa chữa thiết bị" is on for this user (shows the Add button; the server checks again on save).
    #[serde(default)]
    pub can_add: bool,
    /// "Xóa lần sửa chữa" is on for this user (Người quản trị trở lên): shows the Delete column.
    #[serde(default)]
    pub can_delete: bool,
    /// Values of the Loại, Nhóm, Tháng boxes that still have rows.
    #[serde(default)]
    pub facets: HistoryFacets,
}

impl RepairPageData {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Repair history page for the URL filters (`None` = the user may not see it). During SSR the HTTP guard does not run, so
/// the feature is checked here too.
#[server(prefix = "/api/maintenance")]
pub async fn repair_page(q: PlanQuery) -> Result<Option<RepairPageData>, ServerFnError> {
    use chrono::Datelike;

    use crate::api::auth::{feature_allowed, require_user};
    use crate::api::plan::PlanStatus;
    use crate::server::{auto_plan, db, repair_history};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.repairs").await? {
        return Ok(None);
    }
    let q = PlanQuery { status: PlanStatus::All, calendar: false, ..q.normalized() };
    let today = auto_plan::today_vn();
    let year = q.nam.unwrap_or(today.year());
    let month = q.thang.unwrap_or(0);
    let filter = RepairFilter {
        month: month as i32,
        group: q.group.clone(),
        type_label: q.type_label.clone(),
        page: q.page,
        page_size: REPAIR_PAGE_SIZE,
    };
    let (rows, facets) = tokio::join!(repair_history::list(db::pool(), year, &filter), repair_history::facets(db::pool(), year, &filter));
    let rows = rows.map_err(db_error)?;
    // 1b: Thêm theo đúng dòng "Sửa chữa thiết bị" (không cần ngoại lệ trên vai trò); 3a: Xóa từ Người quản trị trở lên.
    let can_add = feature_allowed(&user, "maintenance.repair_add").await?;
    let can_delete = user.role.can_edit() && feature_allowed(&user, "maintenance.repair_delete").await?;
    Ok(Some(RepairPageData {
        year,
        month,
        filter: PlanQuery { nam: Some(year), page: rows.page, ..q },
        items: rows.items,
        total: rows.total,
        page: rows.page,
        page_size: rows.page_size,
        missing: rows.missing,
        today: today.to_string(),
        can_add,
        can_delete,
        facets,
    }))
}

/// Choices of the filter boxes of the repair history page (groups, types, years). Gated by the page's own feature.
#[server(prefix = "/api/maintenance")]
pub async fn repair_filter_options() -> Result<PlanOptions, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{auto_plan, db, plan_page};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.repairs").await? {
        return Err(ServerFnError::new("Bạn không có quyền xem Lịch sử sửa chữa."));
    }
    plan_page::options(db::pool(), auto_plan::today_vn()).await.map_err(db_error)
}

/// Thiết bị chọn được ở form "Sửa chữa thiết bị" (ID, tên, vị trí). Ai được bật "Sửa chữa thiết bị" (1b, 4a).
#[server(prefix = "/api/maintenance")]
pub async fn repair_device_options() -> Result<Vec<RepairDeviceChoice>, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{db, repair_history};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.repair_add").await? {
        return Err(ServerFnError::new("Bạn không có quyền thêm lần sửa chữa."));
    }
    repair_history::device_options(db::pool()).await.map_err(db_error)
}

/// Thêm một lần sửa chữa (2a: chỉ lưu trong app, không ghi lên Google Sheet). Người nhập = người đang đăng nhập (B8).
/// Chuỗi rỗng = không có; ngày dạng dd/mm/yyyy hoặc yyyy-mm-dd.
#[server(prefix = "/api/maintenance")]
pub async fn add_repair_entry(
    code: String,
    recorded_on: String,
    status: String,
    cause: String,
    solution: String,
    status_after: String,
    started_on: String,
    completed_on: String,
) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::repair_history::{self, NewRepair, RepairError};
    use crate::server::{auto_plan, db};

    let Ok(user) = require_user().await else {
        return Ok(MutationResult::failure("Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại."));
    };
    if !feature_allowed(&user, "maintenance.repair_add").await? {
        return Ok(MutationResult::failure("Bạn không có quyền thêm lần sửa chữa."));
    }
    let entry = NewRepair { code, recorded_on, status, cause, solution, status_after, started_on, completed_on };
    match repair_history::add_entry(db::pool(), user.id, &user.full_name, entry, auto_plan::today_vn()).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(RepairError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

/// Xóa một dòng sửa chữa thêm tay (3a). Dòng từ Google Sheet và phiếu MAINTENANCE REQUIRED không xóa được.
#[server(prefix = "/api/maintenance")]
pub async fn delete_repair_entry(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_editor};
    use crate::server::db;
    use crate::server::repair_history::{self, RepairError};

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure("Bạn không có quyền xóa lịch sử sửa chữa, hoặc phiên đăng nhập đã hết hạn."));
    };
    if !feature_allowed(&user, "maintenance.repair_delete").await? {
        return Ok(MutationResult::failure("Bạn không có quyền xóa lịch sử sửa chữa."));
    }
    match repair_history::delete_entry(db::pool(), user.id, &id).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(RepairError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_count() {
        let rows = |total| RepairRows { items: vec![], total, page: 1, page_size: REPAIR_PAGE_SIZE, missing: vec![] };
        assert_eq!(rows(0).total_pages(), 1);
        assert_eq!(rows(30).total_pages(), 1);
        assert_eq!(rows(31).total_pages(), 2);
    }
}
