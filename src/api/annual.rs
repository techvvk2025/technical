//! Kế hoạch bảo trì NĂM: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại. Mỗi lần mở trang chỉ gọi `annual_page` (bảng + số trên 4 nút) và
//! `annual_filter_options` (lựa chọn lọc), bộ lọc lấy từ URL.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanCounts, PlanFacets, PlanOptions, PlanQuery};

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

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
    /// Values left in the Nhóm / Loại boxes (conditional filter).
    pub facets: PlanFacets,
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
    // One query for every device of the year (Nhóm/Loại are applied in memory) so the boxes can list what is left.
    let all_devices = plan::load_devices_by(pool, "", "", "", from, to).await.map_err(db_error)?;
    let months = plan::month_ranges(year);
    // Every loaded device has a frequency, so "any device" does not depend on the Nhóm/Loại filter.
    let any_device = !all_devices.is_empty();
    let all = plan::compute(all_devices, &months, today);
    let facets = plan_page::facets(&all, &q, false);
    let in_box: Vec<plan::Computed> =
        all.into_iter().filter(|c| plan_page::matches_box(&c.device, &q.group, &q.type_label)).collect();
    let devices: Vec<plan::Device> = in_box.iter().map(|c| c.device.clone()).collect();
    let (mut counts, _) = plan_page::counts(&devices, &months, today);
    counts.devices = devices.len() as i64;
    let kept: Vec<plan::Computed> = in_box.into_iter().filter(|c| plan_page::keep(c, q.status, false)).collect();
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
        facets,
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
