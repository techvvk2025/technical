//! Lịch sử sửa chữa (Bảo trì): dòng từ Google Sheet, dòng nhập tay và phiếu MAINTENANCE REQUIRED đã hoàn thành có gắn
//! thiết bị (B9). Trang chỉ xem; lọc và trang nằm trên URL (cùng `PlanQuery` với Lịch sử bảo trì).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanOptions, PlanQuery};

/// Rows per page of the repair history page.
pub const REPAIR_PAGE_SIZE: i64 = 30;

/// Prefix of `RepairHistoryItem::id` for rows of `repair_log_entries` (sheet or typed by hand).
pub const ID_LOG: &str = "log:";
/// Prefix of `RepairHistoryItem::id` for finished MAINTENANCE REQUIRED tickets.
pub const ID_TICKET: &str = "mr:";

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
    let year = q.nam.unwrap_or(auto_plan::today_vn().year());
    let month = q.thang.unwrap_or(0);
    let filter = RepairFilter {
        month: month as i32,
        group: q.group.clone(),
        type_label: q.type_label.clone(),
        page: q.page,
        page_size: REPAIR_PAGE_SIZE,
    };
    let rows = repair_history::list(db::pool(), year, &filter).await.map_err(db_error)?;
    Ok(Some(RepairPageData {
        year,
        month,
        filter: PlanQuery { nam: Some(year), page: rows.page, ..q },
        items: rows.items,
        total: rows.total,
        page: rows.page,
        page_size: rows.page_size,
        missing: rows.missing,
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
