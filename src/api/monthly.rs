//! Lịch bảo trì THÁNG: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại. Mỗi cột là một tuần ISO của tháng (tuần thuộc tháng chứa ngày thứ Năm của nó).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanCounts, PlanOptions, PlanQuery, PlanStats, StatusCounts};

pub const DEFAULT_MONTHLY_PAGE_SIZE: i64 = 30;
#[cfg(feature = "ssr")]
const CALENDAR_LIMIT: usize = 400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyFilter {
    pub search: String,
    /// Tên nhóm; rỗng = tất cả
    pub group: String,
    /// "" | "planned" | "overdue" | "done" | "pending" (xem `api::plan`)
    pub status: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for MonthlyFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: String::new(),
            status: String::new(),
            page: 1,
            page_size: DEFAULT_MONTHLY_PAGE_SIZE,
        }
    }
}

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldMonthlyRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub frequency_label: String,
    /// Một ô cho mỗi tuần của tháng (cùng thứ tự với `MonthlyGrid::weeks`).
    pub cells: Vec<PlanCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyGrid {
    pub year: i32,
    pub month: i32,
    pub weeks: Vec<WeekDto>,
    pub items: Vec<OldMonthlyRow>,
    /// Số thiết bị khớp bộ lọc.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Thống kê trên các thiết bị khớp tìm kiếm/nhóm (không phụ thuộc bộ lọc trạng thái và trang).
    pub stats: PlanStats,
}

impl MonthlyGrid {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldCalendarEntry {
    pub code: String,
    pub name: String,
    pub group_name: String,
    /// Ngày đã bảo trì hoặc "X" của thiết bị trong tuần này.
    pub cell: PlanCell,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldCalendarWeek {
    pub week: WeekDto,
    pub entries: Vec<OldCalendarEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarData {
    pub year: i32,
    pub month: i32,
    pub weeks: Vec<OldCalendarWeek>,
    /// Có nhiều dòng hơn mức hiển thị được không.
    pub truncated: bool,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Kiểm tra năm/tháng và trả về các tuần ISO của tháng đó.
#[cfg(feature = "ssr")]
fn month_weeks(year: i32, month: i32) -> Result<Vec<crate::server::weeks::WeekInfo>, ServerFnError> {
    if !(2000..=2100).contains(&year) || !(1..=12).contains(&month) {
        return Err(ServerFnError::new("Năm hoặc tháng không hợp lệ"));
    }
    Ok(crate::server::weeks::weeks_in_month(year, month as u32))
}

/// Tháng hiện tại theo giờ Việt Nam (do database tính).
#[server]
pub async fn current_month() -> Result<i32, ServerFnError> {
    use crate::api::auth::require_user;
    use chrono::Datelike;

    require_user().await?;
    Ok(crate::server::auto_plan::today_vn().month() as i32)
}

/// Số lượt theo trạng thái cho các nút lọc của Lịch tháng (theo nhóm; không phụ thuộc nút trạng thái đang chọn).
#[server(prefix = "/api/maintenance")]
pub async fn monthly_status_counts(year: i32, month: i32, group: String) -> Result<StatusCounts, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::db;

    require_user().await?;
    let info = month_weeks(year, month)?;
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;
    let devices = plan::load_devices(pool, "", &group, first.start, last.end).await.map_err(db_error)?;
    let all = plan::compute(devices, &plan::week_ranges(&info, year, month as u32), today);
    Ok(plan::status_counts(&all, None))
}

/// Lưới lịch tháng tự tính: mỗi thiết bị đến kỳ (hoặc đã bảo trì) trong tháng một dòng, mỗi tuần một ô.
/// Mọi vai trò đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn list_monthly_grid(
    year: i32,
    month: i32,
    filter: MonthlyFilter,
) -> Result<MonthlyGrid, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::{db, weeks};

    require_user().await?;
    let info = month_weeks(year, month)?;
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let (from, to) = (first.start, last.end);
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &filter.search, &filter.group, from, to)
        .await
        .map_err(db_error)?;
    let all = plan::compute(devices, &plan::week_ranges(&info, year, month as u32), today);
    let stats = plan::stats(&all);

    let matching: Vec<plan::Computed> = all
        .into_iter()
        .filter(|c| c.cells.iter().any(|x| !x.is_empty()) && plan::matches_status(c, &filter.status))
        .collect();
    let total = matching.len() as i64;
    let page_size = filter.page_size.clamp(10, 100);
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = filter.page.clamp(1, total_pages);

    let items = matching
        .into_iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(|c| OldMonthlyRow {
            id: c.device.id,
            code: c.device.code,
            name: c.device.name,
            group_name: c.device.group_name,
            frequency_label: c.device.frequency_label,
            cells: c.cells,
        })
        .collect();

    Ok(MonthlyGrid {
        year,
        month,
        weeks: info.iter().map(|w| weeks::week_dto(w, year, month as u32)).collect(),
        items,
        total,
        page,
        page_size,
        stats,
    })
}

/// Lịch tháng dạng "lịch": mỗi tuần một thẻ, liệt kê các thiết bị có ngày đã bảo trì hoặc đến kỳ trong tuần đó.
#[server(prefix = "/api/maintenance")]
pub async fn month_calendar(
    year: i32,
    month: i32,
    search: String,
    group: String,
) -> Result<CalendarData, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::{db, weeks};

    require_user().await?;
    let info = month_weeks(year, month)?;
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let (from, to) = (first.start, last.end);
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &search, &group, from, to).await.map_err(db_error)?;
    let all = plan::compute(devices, &plan::week_ranges(&info, year, month as u32), today);

    let mut count = 0usize;
    let mut truncated = false;
    let weeks_out = info
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let mut entries = Vec::new();
            for c in &all {
                let cell = &c.cells[i];
                if cell.is_empty() {
                    continue;
                }
                if count >= CALENDAR_LIMIT {
                    truncated = true;
                    break;
                }
                count += 1;
                entries.push(OldCalendarEntry {
                    code: c.device.code.clone(),
                    name: c.device.name.clone(),
                    group_name: c.device.group_name.clone(),
                    cell: cell.clone(),
                });
            }
            OldCalendarWeek { week: weeks::week_dto(w, year, month as u32), entries }
        })
        .collect();

    Ok(CalendarData { year, month, weeks: weeks_out, truncated })
}

// ---------------------------------------------------------------------------
// TASK-124: one function per page load (table or calendar + numbers of the 4 pills), filters from the URL
// ---------------------------------------------------------------------------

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
    let q = q.normalized();
    let year = q.nam.unwrap_or(today.year());
    let month = q.thang.unwrap_or(today.month());
    let info = weeks::weeks_in_month(year, month);
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let month_range = plan::month_ranges(year)[(month - 1) as usize];
    let devices = plan::load_devices_by(pool, "", &q.group, &q.type_label, first.start, last.end)
        .await
        .map_err(db_error)?;
    let (counts, _) = plan_page::counts(&devices, &[month_range], today);
    let any_device = if q.group.is_empty() && q.type_label.is_empty() {
        !devices.is_empty()
    } else {
        plan_page::any_device(pool).await.map_err(db_error)?
    };
    let items = plan::compute(devices, &plan::week_ranges(&info, year, month), today);
    let week_dtos: Vec<WeekDto> = info.iter().map(|w| weeks::week_dto(w, year, month)).collect();

    let mut page = q.page;
    let body = if q.calendar {
        // Each week lists the devices whose cell of THAT week matches the pill.
        let matches = |cell: &PlanCell| match q.status {
            PlanStatus::All | PlanStatus::Plan => !cell.is_empty(),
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
