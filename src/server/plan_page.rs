//! Shared logic of the annual plan page and the monthly calendar page: the numbers of the status pills, the status
//! filter, paging and the filter-box choices. The pure functions need no database.
//!
//! Counting model (same as the overview and the home card): one "job" = one device x one calendar month
//! (`maintenance_summary::period_jobs`). The rows of the grids come from `auto_plan::compute_cells`, which follows the
//! same rule (due today or earlier and not done = overdue), so a pill number and the cells it filters agree.

use chrono::{Datelike, NaiveDate};
use sqlx::PgPool;

use crate::api::plan::{PlanCounts, PlanFacets, PlanOptions, PlanQuery, PlanStatus};
use crate::components::ui::period::year_range;
use crate::server::auto_plan::{Computed, Device};
use crate::server::databases::{lookup, routing};
use crate::server::maintenance_summary::{period_jobs, JobState};

/// Pill numbers over `months` (12 months for the annual page, 1 month for the monthly page) and the indexes of the
/// devices that have at least one job. `devices` of the result = how many devices have a job (the annual page
/// replaces it by the number of devices in the filter).
pub fn counts(devices: &[Device], months: &[(NaiveDate, NaiveDate)], today: NaiveDate) -> (PlanCounts, Vec<usize>) {
    let jobs = period_jobs(devices, months, today);
    let mut counts = PlanCounts { plan: jobs.len() as i64, ..PlanCounts::default() };
    let mut with_job: Vec<usize> = Vec::new();
    for job in &jobs {
        match job.state {
            JobState::Late => counts.overdue += 1,
            JobState::Done => counts.done += 1,
            JobState::Upcoming => counts.upcoming += 1,
        }
        // jobs come in device order, so a repeated index is always the last one pushed
        if with_job.last() != Some(&job.device) {
            with_job.push(job.device);
        }
    }
    counts.devices = with_job.len() as i64;
    (counts, with_job)
}

/// Does the row stay when the pill `status` is on? `need_job` = the page only lists devices that have a job
/// (monthly page): "all" then still needs one non-empty cell.
pub fn keep(c: &Computed, status: PlanStatus, need_job: bool) -> bool {
    use crate::api::plan::PlanCell;
    match status {
        PlanStatus::All => !need_job || c.cells.iter().any(|x| !x.is_empty()),
        PlanStatus::Plan => c.cells.iter().any(|x| !x.is_empty()),
        PlanStatus::Upcoming => c.cells.iter().any(|x| matches!(x, PlanCell::Due { overdue: false, .. })),
        PlanStatus::Overdue => c.cells.iter().any(|x| matches!(x, PlanCell::Due { overdue: true, .. })),
        PlanStatus::Done => c.cells.iter().any(|x| matches!(x, PlanCell::Done { .. })),
    }
}

/// One page of `items`: (items of the page, total, page after clamping). A page past the end gives the last page.
pub fn page_of<T>(items: Vec<T>, page: i64) -> (Vec<T>, i64, i64) {
    let size = crate::api::plan::PLAN_PAGE_SIZE;
    let total = items.len() as i64;
    let pages = ((total + size - 1) / size).max(1);
    let page = page.clamp(1, pages);
    let rows = items.into_iter().skip(((page - 1) * size) as usize).take(size as usize).collect();
    (rows, total, page)
}

/// Same test as the SQL filter it replaced (`g.name = $1`, `e.type_label = $1`): exact, case-sensitive, "" = any.
pub fn matches_box(d: &Device, group: &str, type_label: &str) -> bool {
    (group.is_empty() || d.group_name == group) && (type_label.is_empty() || d.type_label.as_deref() == Some(type_label))
}

/// Values left in the Nhóm / Loại boxes: each box lists the values of the rows that pass every OTHER filter (the status
/// pill and the other box), never its own box. `need_job` as in `keep`. Sorted, no duplicates, blank types dropped.
pub fn facets(items: &[Computed], q: &PlanQuery, need_job: bool) -> PlanFacets {
    let base = || items.iter().filter(|c| keep(c, q.status, need_job));
    let mut groups: Vec<String> = base()
        .filter(|c| matches_box(&c.device, "", &q.type_label))
        .map(|c| c.device.group_name.clone())
        .collect();
    let mut types: Vec<String> = base()
        .filter(|c| matches_box(&c.device, &q.group, ""))
        .filter_map(|c| c.device.type_label.clone())
        .filter(|t| !t.trim().is_empty())
        .collect();
    // Alphabetical like a locale-aware database sort: accents and case ignored first, the exact text breaks ties.
    let key = |v: &String| (crate::components::ui::text_fold::fold(v), v.clone());
    groups.sort_by_cached_key(key);
    groups.dedup();
    types.sort_by_cached_key(key);
    types.dedup();
    PlanFacets { groups, types }
}

/// Năm sớm nhất có lịch sử bảo trì hoặc sửa chữa (None = chưa có): mỗi nhóm hỏi database của nhóm, lấy năm nhỏ hơn.
pub async fn earliest_year(pool: &PgPool) -> Result<Option<i32>, sqlx::Error> {
    let bt = routing::pool_or(lookup::BAO_TRI, pool);
    let sc = routing::pool_or(lookup::SUA_CHUA, pool);
    let (a, b) = tokio::try_join!(
        sqlx::query_scalar::<_, Option<NaiveDate>>("SELECT min(performed_on) FROM maintenance_log_entries").fetch_one(&bt),
        sqlx::query_scalar::<_, Option<NaiveDate>>("SELECT min(recorded_on) FROM repair_log_entries").fetch_one(&sc),
    )?;
    Ok([a, b].into_iter().flatten().min().map(|d| d.year()))
}

/// Choices of the filter boxes, the year list (earliest year with data .. next year) and today.
pub async fn options(pool: &PgPool, today: NaiveDate) -> Result<PlanOptions, sqlx::Error> {
    // Independent queries: run them together so the page waits for one round trip to the database only.
    // Phần 2: Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa có thể ở 3 database: hỏi song song (D1 a)
    let equipment = routing::pool_or(lookup::THIET_BI, pool);
    let (groups, types, earliest) = tokio::try_join!(
        sqlx::query_scalar::<_, String>("SELECT name FROM equipment_groups ORDER BY name").fetch_all(&equipment),
        sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT type_label FROM equipment \
             WHERE deleted_at IS NULL AND type_label IS NOT NULL AND btrim(type_label) <> '' ORDER BY type_label",
        )
        .fetch_all(&equipment),
        earliest_year(pool),
    )?;
    Ok(PlanOptions {
        groups,
        types,
        years: year_range(earliest, today.year()),
        today_year: today.year(),
        today_month: today.month(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::plan::PlanCell;
    use crate::components::ui::period::{Ky, Period};
    use crate::server::auto_plan::{self, compute};
    use crate::server::maintenance_summary::{month_cells, period_counts};
    use crate::server::weeks::weeks_in_month;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn device(code: &str, freq: i32, last: Option<NaiveDate>, dates: Vec<NaiveDate>) -> Device {
        Device {
            id: code.into(),
            code: code.into(),
            name: code.into(),
            group_name: "G".into(),
            type_label: None,
            frequency_label: String::new(),
            frequency_months: freq,
            last,
            dates,
        }
    }

    const TODAY: (i32, u32, u32) = (2026, 12, 15);

    fn today() -> NaiveDate {
        d(TODAY.0, TODAY.1, TODAY.2)
    }

    /// Table 4.1 of TDD 122 (today = 15/12/2026) plus a device with two maintenance dates in two weeks of December.
    fn table() -> Vec<Device> {
        vec![
            device("A", 1, Some(d(2026, 12, 3)), vec![d(2026, 12, 3)]),
            device("B", 1, Some(d(2026, 11, 14)), vec![]),
            device("C", 1, Some(d(2026, 11, 15)), vec![]),
            device("D", 1, Some(d(2026, 11, 16)), vec![]),
            device("E", 3, Some(d(2026, 10, 1)), vec![]),
            device("F", 1, Some(d(2026, 12, 20)), vec![d(2026, 12, 20)]),
            device("G", 6, None, vec![]),
            device("H", 1, Some(d(2026, 12, 18)), vec![d(2026, 12, 2), d(2026, 12, 18)]),
        ]
    }

    fn december() -> Vec<(NaiveDate, NaiveDate)> {
        month_cells(Period { ky: Ky::Month(12), year: 2026 })
    }

    #[test]
    fn december_counts_equal_the_overview_counts() {
        let devices = table();
        let (c, _) = counts(&devices, &december(), today());
        let overview = period_counts(devices.clone(), &december(), today());
        assert_eq!((c.done, c.overdue, c.upcoming), (overview.done, overview.late, overview.upcoming));
        assert_eq!(c.plan, c.done + c.upcoming + c.overdue);
        assert_eq!(c.plan, overview.done + overview.upcoming + overview.late);
        assert_eq!((c.plan, c.done, c.overdue, c.upcoming), (6, 3, 2, 1));
    }

    #[test]
    fn year_counts_are_the_sum_of_the_four_quarters() {
        let devices = table();
        let (c, _) = counts(&devices, &auto_plan::month_ranges(2026), today());
        let (mut done, mut late, mut upcoming) = (0, 0, 0);
        for q in 1..=4 {
            let p = period_counts(devices.clone(), &month_cells(Period { ky: Ky::Quarter(q), year: 2026 }), today());
            (done, late, upcoming) = (done + p.done, late + p.late, upcoming + p.upcoming);
        }
        assert_eq!((c.done, c.overdue, c.upcoming, c.plan), (done, late, upcoming, done + late + upcoming));
        assert_eq!(c.plan, c.done + c.upcoming + c.overdue);
    }

    #[test]
    fn monthly_devices_equal_plan_and_the_devices_with_a_week_cell() {
        let devices = table();
        let (c, with_job) = counts(&devices, &december(), today());
        assert_eq!(c.devices, c.plan, "D10: at most one job per device per month");
        assert_eq!(with_job.len() as i64, c.devices);
        let info = weeks_in_month(2026, 12);
        let ranges = auto_plan::week_ranges(&info, 2026, 12);
        let items = compute(devices, &ranges, today());
        let shown = items.iter().filter(|x| x.cells.iter().any(|y| !y.is_empty())).count();
        assert_eq!(shown as i64, c.devices);
    }

    #[test]
    fn two_maintenance_dates_are_one_job_and_two_week_cells() {
        let h = vec![device("H", 1, Some(d(2026, 12, 18)), vec![d(2026, 12, 2), d(2026, 12, 18)])];
        let (c, with_job) = counts(&h, &december(), today());
        assert_eq!((c.plan, c.done, c.devices, with_job.len()), (1, 1, 1, 1));
        let info = weeks_in_month(2026, 12);
        let cells = compute(h, &auto_plan::week_ranges(&info, 2026, 12), today())[0].cells.clone();
        assert_eq!(cells.iter().filter(|x| matches!(x, PlanCell::Done { .. })).count(), 2);
    }

    #[test]
    fn overdue_filter_never_shows_more_devices_than_the_pill_counts_jobs() {
        let devices = table();
        let months = auto_plan::month_ranges(2026);
        let (c, _) = counts(&devices, &months, today());
        let items = compute(devices, &months, today());
        let shown = items.iter().filter(|x| keep(x, PlanStatus::Overdue, false)).count() as i64;
        assert!(shown <= c.overdue, "{shown} devices vs {} jobs", c.overdue);
        assert!(shown > 0);
    }

    #[test]
    fn upcoming_filter_never_shows_more_devices_than_the_pill_counts_jobs() {
        let devices = table();
        let months = auto_plan::month_ranges(2026);
        let (c, _) = counts(&devices, &months, today());
        let items = compute(devices, &months, today());
        let shown = items.iter().filter(|x| keep(x, PlanStatus::Upcoming, false)).count() as i64;
        assert!(shown <= c.upcoming, "{shown} devices vs {} jobs", c.upcoming);
        assert!(shown > 0);
    }

    #[test]
    fn past_year_has_no_upcoming_and_next_year_no_overdue() {
        let devices = table();
        let (past, _) = counts(&devices, &auto_plan::month_ranges(2025), today());
        assert_eq!(past.upcoming, 0);
        assert_eq!(past.plan, past.done + past.overdue);
        let (next, _) = counts(&devices, &auto_plan::month_ranges(2027), today());
        assert_eq!(next.overdue, 0);
        assert_eq!(next.plan, next.upcoming + next.done);
    }

    #[test]
    fn due_today_is_overdue_in_the_status_filter() {
        // C: last 15/11, monthly: due 15/12 = today, not done
        let c = device("C", 1, Some(d(2026, 11, 15)), vec![]);
        let items = compute(vec![c], &december(), today());
        assert!(keep(&items[0], PlanStatus::Overdue, true));
        assert!(!keep(&items[0], PlanStatus::Done, true));
        assert!(keep(&items[0], PlanStatus::Plan, true));
        // D: due tomorrow, a plan but not overdue
        let dd = compute(vec![device("D", 1, Some(d(2026, 11, 16)), vec![])], &december(), today());
        assert!(keep(&dd[0], PlanStatus::Plan, true));
        assert!(!keep(&dd[0], PlanStatus::Overdue, true));
        assert!(keep(&dd[0], PlanStatus::Upcoming, true));
        assert!(!keep(&items[0], PlanStatus::Upcoming, true));
        // G: no history, never has a job
        let g = compute(vec![device("G", 6, None, vec![])], &december(), today());
        assert!(!keep(&g[0], PlanStatus::All, true));
        assert!(keep(&g[0], PlanStatus::All, false));
    }

    /// Four devices: (Điện, Điện lạnh) overdue, (Điện, Quạt) done, (Ánh sáng, Đèn) overdue, (Kho, no type) nothing.
    fn facet_items() -> Vec<auto_plan::Computed> {
        let mk = |code: &str, group: &str, ty: Option<&str>, last: Option<NaiveDate>, dates: Vec<NaiveDate>| {
            let mut dev = device(code, 1, last, dates);
            dev.group_name = group.into();
            dev.type_label = ty.map(str::to_string);
            dev
        };
        let devices = vec![
            mk("A", "Điện", Some("Điện lạnh"), Some(d(2026, 11, 14)), vec![]),
            mk("B", "Điện", Some("Quạt"), Some(d(2026, 12, 3)), vec![d(2026, 12, 3)]),
            mk("C", "Ánh sáng", Some("Đèn"), Some(d(2026, 11, 14)), vec![]),
            mk("D", "Kho", None, None, vec![]),
        ];
        compute(devices, &december(), today())
    }

    fn q(group: &str, ty: &str, status: PlanStatus) -> PlanQuery {
        PlanQuery { group: group.into(), type_label: ty.into(), status, ..PlanQuery::default() }
    }

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn facets_without_filter_list_every_value_with_a_row() {
        let f = facets(&facet_items(), &q("", "", PlanStatus::All), false);
        assert_eq!(f.groups, s(&["Ánh sáng", "Điện", "Kho"]));
        assert_eq!(f.types, s(&["Đèn", "Điện lạnh", "Quạt"]));
    }

    #[test]
    fn facets_type_narrows_groups_and_group_narrows_types() {
        let items = facet_items();
        assert_eq!(facets(&items, &q("", "Điện lạnh", PlanStatus::All), false).groups, s(&["Điện"]));
        assert_eq!(facets(&items, &q("Ánh sáng", "", PlanStatus::All), false).types, s(&["Đèn"]));
    }

    #[test]
    fn facets_box_does_not_filter_itself() {
        let items = facet_items();
        // Loại = Điện lạnh: the Loại box still lists the other types of the rows that pass the (empty) Nhóm box.
        assert_eq!(facets(&items, &q("", "Điện lạnh", PlanStatus::All), false).types, s(&["Đèn", "Điện lạnh", "Quạt"]));
        // Nhóm = Điện: the Nhóm box still lists the groups of every row.
        assert_eq!(facets(&items, &q("Điện", "", PlanStatus::All), false).groups, s(&["Ánh sáng", "Điện", "Kho"]));
        // Both set: each box follows only the other one.
        let f = facets(&items, &q("Điện", "Đèn", PlanStatus::All), false);
        assert_eq!(f.groups, s(&["Ánh sáng"]));
        assert_eq!(f.types, s(&["Điện lạnh", "Quạt"]));
    }

    #[test]
    fn facets_follow_the_status_pill() {
        let items = facet_items();
        let f = facets(&items, &q("", "", PlanStatus::Overdue), false);
        assert_eq!(f.groups, s(&["Ánh sáng", "Điện"]));
        assert_eq!(f.types, s(&["Đèn", "Điện lạnh"]));
        let f = facets(&items, &q("", "", PlanStatus::Done), false);
        assert_eq!((f.groups, f.types), (s(&["Điện"]), s(&["Quạt"])));
    }

    #[test]
    fn facets_monthly_skip_devices_without_a_job() {
        // Monthly page: D has no cell in the month (never maintained, 1-month cycle but no history => no job).
        let info = weeks_in_month(2026, 12);
        let ranges = auto_plan::week_ranges(&info, 2026, 12);
        let mut items = facet_items();
        for it in &mut items {
            it.cells = compute(vec![it.device.clone()], &ranges, today())[0].cells.clone();
        }
        let f = facets(&items, &q("", "", PlanStatus::All), true);
        assert!(!f.groups.contains(&"Kho".to_string()));
        // Annual style (need_job = false) keeps D's group.
        assert!(facets(&items, &q("", "", PlanStatus::All), false).groups.contains(&"Kho".to_string()));
    }

    #[test]
    fn facets_no_row_gives_empty_lists_and_selected_value_is_not_added_here() {
        // F2 (selected value stays) is done by FilterBox; facets itself only lists values that have rows.
        let f = facets(&facet_items(), &q("Nhóm lạ", "", PlanStatus::All), false);
        assert_eq!(f.types, Vec::<String>::new());
    }

    #[test]
    fn matches_box_is_exact_like_the_old_sql() {
        let items = facet_items();
        let a = &items[0].device;
        assert!(matches_box(a, "", ""));
        assert!(matches_box(a, "Điện", "Điện lạnh"));
        assert!(!matches_box(a, "điện", ""));
        assert!(!matches_box(a, "", "Điện lạnh "));
        assert!(!matches_box(&items[3].device, "", "Đèn"));
    }

    #[test]
    fn paging_clamps_and_keeps_thirty_per_page() {
        let (rows, total, page) = page_of(Vec::<i32>::new(), 5);
        assert_eq!((rows.len(), total, page), (0, 0, 1));
        let (rows, total, page) = page_of((0..30).collect::<Vec<_>>(), 1);
        assert_eq!((rows.len(), total, page), (30, 30, 1));
        let (rows, total, page) = page_of((0..31).collect::<Vec<_>>(), 2);
        assert_eq!((rows, total, page), (vec![30], 31, 2));
        let (rows, _, page) = page_of((0..31).collect::<Vec<_>>(), 99);
        assert_eq!((rows, page), (vec![30], 2));
        let (rows, _, page) = page_of((0..31).collect::<Vec<_>>(), -3);
        assert_eq!((rows.len(), page), (30, 1));
    }
}
