//! Lịch bảo trì THÁNG: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại. Mỗi cột là một tuần (thứ Hai đến Chủ nhật) có ngày thuộc tháng, tuần vắt qua hai tháng
//! chỉ tính các ngày của tháng đang xem. Mỗi lần mở trang chỉ gọi `monthly_page` (bảng hoặc lịch + số trên 4 nút) và
//! `monthly_filter_options` (lựa chọn lọc), bộ lọc lấy từ URL.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanCounts, PlanFacets, PlanOptions, PlanQuery};

#[cfg(feature = "ssr")]
const CALENDAR_LIMIT: usize = 400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayCell {
    pub day: u32,
    /// Ngày này có thuộc tháng đang xem không (tuần đầu/cuối có thể lấn sang tháng khác).
    pub in_month: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekDto {
    pub week: i16,
    /// Khoảng ngày cắt theo tháng, ví dụ "01–06/12", "28–31/12".
    pub range: String,
    /// Như `range` nhưng bỏ tháng ("01–06"), cho điện thoại.
    pub range_short: String,
    pub days: Vec<DayCell>,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Tháng hiện tại theo giờ Việt Nam (do database tính).
#[server]
pub async fn current_month() -> Result<i32, ServerFnError> {
    use crate::api::auth::require_user;
    use chrono::Datelike;

    require_user().await?;
    Ok(crate::server::auto_plan::today_vn().month() as i32)
}

/// One row of the monthly table: a device with one cell per week of the month.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyRow {
    pub code: String,
    pub name: String,
    pub type_label: Option<String>,
    pub group_name: String,
    /// One cell per week (same order as `MonthlyPageData::weeks`).
    pub cells: Vec<PlanCell>,
}

/// One device cell of the calendar view: "code . name", `tip` is the `title` of its plan cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarEntry {
    pub code: String,
    pub name: String,
    pub tip: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarWeek {
    pub week: WeekDto,
    pub entries: Vec<CalendarEntry>,
}

/// The part of the page that depends on the view mode (`xem`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MonthlyBody {
    Table { rows: Vec<MonthlyRow>, total: i64, page: i64, page_size: i64 },
    /// `truncated` = more than `CALENDAR_LIMIT` entries, the rest is not sent.
    Calendar { weeks: Vec<CalendarWeek>, truncated: bool },
}

/// Everything the monthly page shows for one URL.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyPageData {
    pub year: i32,
    pub month: u32,
    /// The filter the server used (year and month filled, page clamped).
    pub filter: PlanQuery,
    pub weeks: Vec<WeekDto>,
    pub counts: PlanCounts,
    pub body: MonthlyBody,
    /// The database has at least one device with a frequency (picks the empty message).
    pub any_device: bool,
    /// Values left in the Nhóm / Loại boxes (conditional filter).
    pub facets: PlanFacets,
}

/// Monthly plan page (table or calendar by `q.calendar`): one call gives the body and the numbers of the pills
/// (`None` = the user may not see it).
#[server(prefix = "/api/maintenance")]
pub async fn monthly_page(q: PlanQuery) -> Result<Option<MonthlyPageData>, ServerFnError> {
    use chrono::Datelike;

    use crate::api::auth::{feature_allowed, require_user};
    use crate::api::plan::PlanStatus;
    use crate::server::auto_plan as plan;
    use crate::server::{db, plan_page, weeks};

    let user = require_user().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !feature_allowed(&user, "maintenance.monthly_view").await? {
        return Ok(None);
    }
    let pool = db::pool();
    let today = plan::today_vn();
    let mut q = q.normalized();
    // The monthly page has no "Sắp đến hạn" pill: a link carrying it behaves like the first pill.
    if q.status == PlanStatus::Upcoming {
        q.status = PlanStatus::All;
    }
    let year = q.nam.unwrap_or(today.year());
    let month = q.thang.unwrap_or(today.month());
    let info = weeks::weeks_in_month(year, month);
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let month_range = plan::month_ranges(year)[(month - 1) as usize];
    // One query for every device of the month (Nhóm/Loại are applied in memory) so the boxes can list what is left.
    let all_devices = plan::load_devices_by(pool, "", "", "", first.start, last.end).await.map_err(db_error)?;
    // Every loaded device has a frequency, so "any device" does not depend on the Nhóm/Loại filter.
    let any_device = !all_devices.is_empty();
    let all = plan::compute(all_devices, &plan::week_ranges(&info, year, month), today);
    // "Has a job" = one non-empty week cell, the same test as the calendar `matches` below for every pill.
    let facets = plan_page::facets(&all, &q, true);
    let items: Vec<plan::Computed> =
        all.into_iter().filter(|c| plan_page::matches_box(&c.device, &q.group, &q.type_label)).collect();
    let devices: Vec<plan::Device> = items.iter().map(|c| c.device.clone()).collect();
    let (counts, _) = plan_page::counts(&devices, &[month_range], today);
    let week_dtos: Vec<WeekDto> = info.iter().map(|w| weeks::week_dto(w, year, month)).collect();

    let mut page = q.page;
    let body = if q.calendar {
        // Each week lists the devices whose cell of THAT week matches the pill.
        let matches = |cell: &PlanCell| match q.status {
            PlanStatus::All | PlanStatus::Plan => !cell.is_empty(),
            PlanStatus::Upcoming => matches!(cell, PlanCell::Due { overdue: false, .. }),
            PlanStatus::Overdue => matches!(cell, PlanCell::Due { overdue: true, .. }),
            PlanStatus::Done => matches!(cell, PlanCell::Done { .. }),
        };
        let mut count = 0usize;
        let mut truncated = false;
        let weeks_out = week_dtos
            .iter()
            .enumerate()
            .map(|(i, week)| {
                let mut entries = Vec::new();
                for c in &items {
                    let cell = &c.cells[i];
                    if !matches(cell) {
                        continue;
                    }
                    if count >= CALENDAR_LIMIT {
                        truncated = true;
                        break;
                    }
                    count += 1;
                    entries.push(CalendarEntry {
                        code: c.device.code.clone(),
                        name: c.device.name.clone(),
                        tip: cell.tip().to_string(),
                    });
                }
                CalendarWeek { week: week.clone(), entries }
            })
            .collect();
        MonthlyBody::Calendar { weeks: weeks_out, truncated }
    } else {
        let kept: Vec<plan::Computed> = items.into_iter().filter(|c| plan_page::keep(c, q.status, true)).collect();
        let (kept, total, clamped) = plan_page::page_of(kept, q.page);
        page = clamped;
        let rows = kept
            .into_iter()
            .map(|c| MonthlyRow {
                code: c.device.code,
                name: c.device.name,
                type_label: c.device.type_label,
                group_name: c.device.group_name,
                cells: c.cells,
            })
            .collect();
        MonthlyBody::Table { rows, total, page: clamped, page_size: crate::api::plan::PLAN_PAGE_SIZE }
    };
    Ok(Some(MonthlyPageData {
        year,
        month,
        filter: PlanQuery { nam: Some(year), thang: Some(month), page, ..q },
        weeks: week_dtos,
        counts,
        body,
        any_device,
        facets,
    }))
}

/// Choices of the boxes of the monthly page (groups, types, years, today). Gated by the page's own feature (D9).
#[server(prefix = "/api/maintenance")]
pub async fn monthly_filter_options() -> Result<PlanOptions, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::server::{auto_plan, db, plan_page};

    let user = require_user().await?;
    if !feature_allowed(&user, "maintenance.monthly_view").await? {
        return Err(ServerFnError::new("Bạn không có quyền xem lịch bảo trì tháng"));
    }
    plan_page::options(db::pool(), auto_plan::today_vn()).await.map_err(db_error)
}
