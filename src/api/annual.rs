//! Kế hoạch bảo trì NĂM: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanCounts, PlanOptions, PlanQuery, PlanStats, StatusCounts};

pub const DEFAULT_ANNUAL_PAGE_SIZE: i64 = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualFilter {
    pub search: String,
    /// Tên nhóm; rỗng = tất cả
    pub group: String,
    /// "" | "planned" | "overdue" | "done" | "pending" | "no_history" (xem `api::plan`)
    pub status: String,
    /// 1..=12 = chỉ xét tháng đó; 0 = cả năm.
    pub month: i32,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for AnnualFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: String::new(),
            status: String::new(),
            month: 0,
            page: 1,
            page_size: DEFAULT_ANNUAL_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualItem {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub frequency_label: String,
    /// Ngày bảo trì gần nhất (dd/mm/yyyy) trong Lịch sử bảo trì; None = chưa có dòng nào.
    pub last_done: Option<String>,
    /// 12 ô T1..T12.
    pub cells: Vec<PlanCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualRows {
    pub year: i32,
    pub items: Vec<AnnualItem>,
    /// Số thiết bị khớp bộ lọc.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Thống kê trên các thiết bị khớp tìm kiếm/nhóm (không phụ thuộc bộ lọc trạng thái và trang).
    pub stats: PlanStats,
}

impl AnnualRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }

    /// Thứ tự (từ, đến) của các dòng đang hiển thị; (0, 0) nếu rỗng.
    pub fn range(&self) -> (i64, i64) {
        if self.items.is_empty() {
            (0, 0)
        } else {
            let first = (self.page - 1) * self.page_size + 1;
            (first, first + self.items.len() as i64 - 1)
        }
    }
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Chỉ số ô (0..12) của tháng được chọn; `None` = cả năm.
#[cfg(feature = "ssr")]
fn month_index(month: i32) -> Option<usize> {
    (1..=12).contains(&month).then(|| (month - 1) as usize)
}

/// Số lượt theo trạng thái cho các nút lọc: trên các thiết bị khớp nhóm, trong tháng chọn (0 = cả năm).
/// Không phụ thuộc nút trạng thái đang chọn. Mọi vai trò đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn annual_status_counts(year: i32, month: i32, group: String) -> Result<StatusCounts, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::db;

    require_user().await?;
    let Some((from, to)) = plan::year_bounds(year).filter(|_| (2000..=2100).contains(&year)) else {
        return Err(ServerFnError::new("Năm không hợp lệ"));
    };
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;
    let devices = plan::load_devices(pool, "", &group, from, to).await.map_err(db_error)?;
    let all = plan::compute(devices, &plan::month_ranges(year), today);
    Ok(plan::status_counts(&all, month_index(month)))
}

/// Lưới kế hoạch năm tự tính: mỗi thiết bị CÓ tần suất một dòng, 12 ô tháng (ngày đã bảo trì, "X" hoặc trống).
/// Mọi vai trò đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn list_annual_plan(year: i32, filter: AnnualFilter) -> Result<AnnualRows, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::db;

    require_user().await?;
    let Some((from, to)) = plan::year_bounds(year).filter(|_| (2000..=2100).contains(&year)) else {
        return Err(ServerFnError::new("Năm không hợp lệ"));
    };
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &filter.search, &filter.group, from, to)
        .await
        .map_err(db_error)?;
    let all = plan::compute(devices, &plan::month_ranges(year), today);
    let stats = plan::stats(&all);
    let only = month_index(filter.month);

    let matching: Vec<plan::Computed> = all
        .into_iter()
        .filter(|c| plan::matches_status_in(c, &filter.status, only))
        .collect();
    let total = matching.len() as i64;
    let page_size = filter.page_size.clamp(10, 100);
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = filter.page.clamp(1, total_pages);

    let items = matching
        .into_iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(|c| AnnualItem {
            id: c.device.id,
            code: c.device.code,
            name: c.device.name,
            group_name: c.device.group_name,
            frequency_label: c.device.frequency_label,
            last_done: c.device.last.map(plan::fmt_full),
            cells: c.cells,
        })
        .collect();

    Ok(AnnualRows { year, items, total, page, page_size, stats })
}

// ---------------------------------------------------------------------------
// TASK-124: one function per page load (rows + numbers of the 4 pills), filters from the URL
// ---------------------------------------------------------------------------

/// One row of the annual grid (a device with 12 month cells).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualRow {
    pub code: String,
    pub name: String,
    pub type_label: Option<String>,
    pub group_name: String,
    /// Latest maintenance date (dd/mm/yyyy); None = no history yet.
    pub last_done: Option<String>,
    /// 12 cells T1..T12.
    pub cells: Vec<PlanCell>,
}

/// Everything the annual page shows for one URL.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualPageData {
    pub year: i32,
    /// Some(month 1..=12) when `year` is this year (server clock): that column gets a background.
    pub current_month: Option<u32>,
    /// The filter the server used (year filled, page clamped).
    pub filter: PlanQuery,
    pub counts: PlanCounts,
    pub rows: Vec<AnnualRow>,
    /// Devices left after the pill filter.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// The database has at least one device with a frequency (picks the empty message).
    pub any_device: bool,
}

/// Annual plan page: one call gives the rows of the page and the numbers of the pills (`None` = the user may not see it).
#[server(prefix = "/api/maintenance")]
pub async fn annual_page(q: PlanQuery) -> Result<Option<AnnualPageData>, ServerFnError> {
    use chrono::Datelike;

    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::auto_plan as plan;
    use crate::server::{db, plan_page};

    let user = require_user().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !feature_allowed(&user, "maintenance.annual_view").await? {
        return Ok(None);
    }
    let pool = db::pool();
    let today = plan::today_vn();
    let q = q.normalized();
    let year = q.nam.unwrap_or(today.year());
    let Some((from, to)) = plan::year_bounds(year) else {
        return Err(ServerFnError::new("Năm không hợp lệ"));
    };
    let devices = plan::load_devices_by(pool, "", &q.group, &q.type_label, from, to).await.map_err(db_error)?;
    let months = plan::month_ranges(year);
    let (mut counts, _) = plan_page::counts(&devices, &months, today);
    counts.devices = devices.len() as i64;
    let any_device = if q.group.is_empty() && q.type_label.is_empty() {
        !devices.is_empty()
    } else {
        plan_page::any_device(pool).await.map_err(db_error)?
    };
    let kept: Vec<plan::Computed> = plan::compute(devices, &months, today)
        .into_iter()
        .filter(|c| plan_page::keep(c, q.status, false))
        .collect();
    let (kept, total, page) = plan_page::page_of(kept, q.page);
    let rows = kept
        .into_iter()
        .map(|c| AnnualRow {
            code: c.device.code,
            name: c.device.name,
            type_label: c.device.type_label,
            group_name: c.device.group_name,
            last_done: c.device.last.map(plan::fmt_full),
            cells: c.cells,
        })
        .collect();
    Ok(Some(AnnualPageData {
        year,
        current_month: (year == today.year()).then(|| today.month()),
        filter: PlanQuery { nam: Some(year), page, ..q },
        counts,
        rows,
        total,
        page,
        page_size: crate::api::plan::PLAN_PAGE_SIZE,
        any_device,
    }))
}

/// Choices of the boxes of the annual page (groups, types, years, today). Gated by the page's own feature, so a user
/// without `maintenance.equipment_view` still gets them (D9).
#[server(prefix = "/api/maintenance")]
pub async fn annual_filter_options() -> Result<PlanOptions, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{auto_plan, db, plan_page};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.annual_view").await? {
        return Err(ServerFnError::new("Bạn không có quyền xem kế hoạch năm"));
    }
    plan_page::options(db::pool(), auto_plan::today_vn()).await.map_err(db_error)
}
