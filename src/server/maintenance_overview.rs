//! Maintenance overview page (TASK-122): chart columns, group progress, late and upcoming lists.
//! Every number comes from `maintenance_summary::period_jobs`, the same job model as the home card.

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use sqlx::PgPool;

use crate::api::maintenance_overview::{Bar, DueRow, GroupProgress, LateRow, MaintenanceOverview};
use crate::components::ui::period::{Ky, Period};
use crate::server::auto_plan::{self, Device};
use crate::server::maintenance_summary::{self, Job, JobState};
use crate::server::weeks;

/// Late rows sent to the browser (the page shows 5, "Xem cả N" expands to all of these).
pub const LATE_ROWS_MAX: usize = 300;
/// Upcoming rows sent; late rows shown before "Xem cả".
pub const LIST_ROWS: usize = 5;
/// Upcoming window: tomorrow ..= today + 6 (the 7 days are today..today+6; a job due today is already late).
pub const UPCOMING_DAYS: i64 = 6;

fn range_label(start: NaiveDate, end: NaiveDate) -> String {
    format!("{} – {}", auto_plan::fmt_short(start), auto_plan::fmt_short(end))
}

/// Chart columns. Month period: weeks Mon-Sun clipped to the month ("Tuần 1".."Tuần N");
/// quarter: the 3 months ("Tháng 10"..). A job goes to the column whose range contains `job.date`.
pub fn bars(period: Period, months: &[(NaiveDate, NaiveDate)], jobs: &[Job]) -> Vec<Bar> {
    let mut out: Vec<(Bar, NaiveDate, NaiveDate)> = match period.ky {
        Ky::Month(m) => {
            let list = weeks::weeks_in_month(period.year, m);
            let ranges = auto_plan::week_ranges(&list, period.year, m);
            ranges
                .into_iter()
                .enumerate()
                .map(|(i, (s, e))| (Bar { label: format!("Tuần {}", i + 1), range: range_label(s, e), done: 0, upcoming: 0, late: 0 }, s, e))
                .collect()
        }
        Ky::Quarter(_) => period
            .months()
            .zip(months.iter())
            .map(|(m, (s, e))| (Bar { label: format!("Tháng {m}"), range: String::new(), done: 0, upcoming: 0, late: 0 }, *s, *e))
            .collect(),
    };
    for job in jobs {
        if let Some((bar, _, _)) = out.iter_mut().find(|(_, s, e)| job.date >= *s && job.date <= *e) {
            match job.state {
                JobState::Done => bar.done += 1,
                JobState::Upcoming => bar.upcoming += 1,
                JobState::Late => bar.late += 1,
            }
        }
    }
    out.into_iter().map(|(bar, _, _)| bar).collect()
}

/// Per device group: (name, done, plan); plan > 0 only; plan desc, then done desc, then name (byte order).
pub fn groups(devices: &[Device], jobs: &[Job]) -> Vec<GroupProgress> {
    let mut by_name: HashMap<&str, (i64, i64)> = HashMap::new();
    for job in jobs {
        let Some(device) = devices.get(job.device) else { continue };
        let entry = by_name.entry(device.group_name.as_str()).or_default();
        entry.1 += 1;
        if job.state == JobState::Done {
            entry.0 += 1;
        }
    }
    let mut out: Vec<GroupProgress> =
        by_name.into_iter().map(|(name, (done, plan))| GroupProgress { name: name.to_string(), done, plan }).collect();
    out.sort_by(|a, b| b.plan.cmp(&a.plan).then(b.done.cmp(&a.done)).then_with(|| a.name.cmp(&b.name)));
    out
}

/// Late jobs: days = today - date; most days first, then code asc, then date asc. At most `LATE_ROWS_MAX`.
pub fn late_rows(devices: &[Device], jobs: &[Job], today: NaiveDate) -> Vec<LateRow> {
    let mut late: Vec<(&Device, NaiveDate)> =
        jobs.iter().filter(|j| j.state == JobState::Late).filter_map(|j| devices.get(j.device).map(|d| (d, j.date))).collect();
    late.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.code.cmp(&b.0.code)));
    late.into_iter()
        .take(LATE_ROWS_MAX)
        .map(|(d, date)| LateRow { code: d.code.clone(), name: d.name.clone(), days: (today - date).num_days() })
        .collect()
}

fn month_range_of(d: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    auto_plan::month_ranges(d.year()).get(d.month0() as usize).copied()
}

/// Month ranges covering today+1 ..= today+UPCOMING_DAYS (1 or 2 months, may cross into next year).
pub fn upcoming_months(today: NaiveDate) -> Vec<(NaiveDate, NaiveDate)> {
    let mut out: Vec<(NaiveDate, NaiveDate)> = Vec::new();
    for d in [today + Duration::days(1), today + Duration::days(UPCOMING_DAYS)] {
        if let Some(r) = month_range_of(d) {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

/// Upcoming jobs with today < date <= today+UPCOMING_DAYS over `upcoming_months`: (total, first `LIST_ROWS` by date asc, code asc).
pub fn upcoming(devices: &[Device], today: NaiveDate) -> (i64, Vec<DueRow>) {
    let window = upcoming_months(today);
    let end = today + Duration::days(UPCOMING_DAYS);
    let jobs = maintenance_summary::period_jobs(devices, &window, today);
    let mut due: Vec<(&Device, NaiveDate)> = jobs
        .iter()
        .filter(|j| j.state == JobState::Upcoming && j.date > today && j.date <= end)
        .filter_map(|j| devices.get(j.device).map(|d| (d, j.date)))
        .collect();
    due.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.code.cmp(&b.0.code)));
    let total = due.len() as i64;
    let rows = due
        .into_iter()
        .take(LIST_ROWS)
        .map(|(d, date)| DueRow { code: d.code.clone(), name: d.name.clone(), due: auto_plan::fmt_short(date) })
        .collect();
    (total, rows)
}

/// Everything the page shows, in a few independent queries run together (no transaction).
pub async fn load(pool: &PgPool, period: Period, today: NaiveDate) -> Result<MaintenanceOverview, sqlx::Error> {
    let months = maintenance_summary::month_cells(period);
    let (Some(first), Some(last)) = (months.first().copied(), months.last().copied()) else {
        return Ok(empty(period));
    };
    let window = upcoming_months(today);
    // The 7-day window needs the log dates of its months: reuse the period load when it already covers them,
    // otherwise load just the window (never one range spanning from a past period to today).
    let window_inside = window.iter().all(|w| months.contains(w));
    let equipment_pool = crate::server::databases::routing::pool_or(crate::server::databases::lookup::THIET_BI, pool);
    let (devices_count, devices, window_devices) = tokio::try_join!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM equipment WHERE deleted_at IS NULL")
            .fetch_one(&equipment_pool),
        auto_plan::load_devices(pool, "", "", first.0, last.1),
        async {
            match (window_inside, window.first(), window.last()) {
                (false, Some(f), Some(l)) => auto_plan::load_devices(pool, "", "", f.0, l.1).await.map(Some),
                _ => Ok(None),
            }
        },
    )?;
    let jobs = maintenance_summary::period_jobs(&devices, &months, today);
    let counts = maintenance_summary::counts_of(&jobs);
    let (upcoming_total, upcoming_rows) = upcoming(window_devices.as_deref().unwrap_or(&devices), today);
    Ok(MaintenanceOverview {
        label: period.label(),
        quarter: matches!(period.ky, Ky::Quarter(_)),
        future: first.0 > today,
        done: counts.done,
        upcoming: counts.upcoming,
        late: counts.late,
        devices: devices_count,
        bars: bars(period, &months, &jobs),
        groups: groups(&devices, &jobs),
        late_rows: late_rows(&devices, &jobs, today),
        upcoming_total,
        upcoming_rows,
    })
}

fn empty(period: Period) -> MaintenanceOverview {
    MaintenanceOverview {
        label: period.label(),
        quarter: matches!(period.ky, Ky::Quarter(_)),
        future: false,
        done: 0,
        upcoming: 0,
        late: 0,
        devices: 0,
        bars: Vec::new(),
        groups: Vec::new(),
        late_rows: Vec::new(),
        upcoming_total: 0,
        upcoming_rows: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn device(code: &str, group: &str, freq: i32, last: Option<NaiveDate>, dates: Vec<NaiveDate>) -> Device {
        Device {
            id: code.into(),
            code: code.into(),
            name: format!("Thiết bị {code}"),
            group_name: group.into(),
            type_label: None,
            frequency_label: String::new(),
            frequency_months: freq,
            last,
            dates,
        }
    }

    /// Table 4.1 of the TDD with groups, today = 15/12/2026.
    fn table() -> Vec<Device> {
        vec![
            device("A", "Điện", 1, Some(d(2026, 12, 3)), vec![d(2026, 12, 3)]),
            device("B", "Điện", 1, Some(d(2026, 11, 14)), vec![]),
            device("C", "PCCC", 1, Some(d(2026, 11, 15)), vec![]),
            device("D", "PCCC", 1, Some(d(2026, 11, 16)), vec![]),
            device("E", "Điện", 3, Some(d(2026, 10, 1)), vec![]),
            device("F", "Nước", 1, Some(d(2026, 12, 20)), vec![d(2026, 12, 20)]),
            device("G", "Nước", 6, None, vec![]),
            device("H", "Nước", 1, Some(d(2026, 12, 18)), vec![d(2026, 12, 2), d(2026, 12, 18)]),
        ]
    }

    const TODAY: (i32, u32, u32) = (2026, 12, 15);

    fn today() -> NaiveDate {
        d(TODAY.0, TODAY.1, TODAY.2)
    }

    fn period(ky: Ky, year: i32) -> Period {
        Period { ky, year }
    }

    fn jobs_of(devices: &[Device], p: Period) -> (Vec<(NaiveDate, NaiveDate)>, Vec<Job>) {
        let months = maintenance_summary::month_cells(p);
        let jobs = maintenance_summary::period_jobs(devices, &months, today());
        (months, jobs)
    }

    fn shape(b: &[Bar]) -> Vec<(String, i64, i64)> {
        b.iter().map(|x| (x.label.clone(), x.plan(), x.done)).collect()
    }

    #[test]
    fn month_bars_follow_the_table() {
        let devices = table();
        let p = period(Ky::Month(12), 2026);
        let (months, jobs) = jobs_of(&devices, p);
        let b = bars(p, &months, &jobs);
        let want: Vec<(String, i64, i64)> = [("Tuần 1", 2, 2), ("Tuần 2", 0, 0), ("Tuần 3", 4, 1), ("Tuần 4", 0, 0), ("Tuần 5", 0, 0)]
            .iter()
            .map(|(l, p, dn)| (l.to_string(), *p, *dn))
            .collect();
        assert_eq!(shape(&b), want);
        assert_eq!(b[0].range, "01/12 – 06/12");
        assert_eq!(b[2].range, "14/12 – 20/12");
        assert_eq!(b[4].range, "28/12 – 31/12");
        let counts = maintenance_summary::counts_of(&jobs);
        assert_eq!(b.iter().map(|x| x.plan()).sum::<i64>(), counts.done + counts.upcoming + counts.late);
        assert_eq!(b.iter().map(|x| x.done).sum::<i64>(), counts.done);
        assert_eq!(b.iter().map(|x| x.upcoming).sum::<i64>(), counts.upcoming);
        assert_eq!(b.iter().map(|x| x.late).sum::<i64>(), counts.late);
    }

    #[test]
    fn week_columns_per_month_edge_cases() {
        let none: Vec<Job> = Vec::new();
        for (m, y, n) in [(12, 2026, 5), (2, 2027, 4), (2, 2026, 5), (3, 2026, 6)] {
            let p = period(Ky::Month(m), y);
            let b = bars(p, &maintenance_summary::month_cells(p), &none);
            assert_eq!(b.len(), n, "{m}/{y}");
        }
        // 02/2026: week 1 holds only Sunday 01/02
        let p = period(Ky::Month(2), 2026);
        let b = bars(p, &maintenance_summary::month_cells(p), &none);
        assert_eq!(b[0].range, "01/02 – 01/02");
    }

    #[test]
    fn quarter_bars_are_the_three_months() {
        let mut devices = table();
        devices.push(device("M", "Điện", 1, Some(d(2026, 9, 1)), vec![]));
        let p = period(Ky::Quarter(4), 2026);
        let (months, jobs) = jobs_of(&devices, p);
        let b = bars(p, &months, &jobs);
        assert_eq!(b.iter().map(|x| x.label.as_str()).collect::<Vec<_>>(), ["Tháng 10", "Tháng 11", "Tháng 12"]);
        assert!(b.iter().all(|x| x.range.is_empty()));
        let counts = maintenance_summary::counts_of(&jobs);
        assert_eq!(b.iter().map(|x| x.plan()).sum::<i64>(), counts.done + counts.upcoming + counts.late);
        assert_eq!(b.iter().map(|x| x.done).sum::<i64>(), counts.done);
        assert_eq!(b.iter().map(|x| x.upcoming).sum::<i64>(), counts.upcoming);
        assert_eq!(b.iter().map(|x| x.late).sum::<i64>(), counts.late);
    }

    #[test]
    fn groups_are_ordered_by_plan_done_name() {
        let devices = table();
        let (_, jobs) = jobs_of(&devices, period(Ky::Month(12), 2026));
        let g = groups(&devices, &jobs);
        let got: Vec<(&str, i64, i64)> = g.iter().map(|x| (x.name.as_str(), x.done, x.plan)).collect();
        assert_eq!(got, [("Nước", 2, 2), ("Điện", 1, 2), ("PCCC", 0, 2)]);
        assert_eq!(g.iter().map(|x| x.done).sum::<i64>(), 3);
        assert_eq!(g.iter().map(|x| x.plan).sum::<i64>(), 6);
        assert!(groups(&devices, &[]).is_empty());
    }

    #[test]
    fn late_rows_order_and_today_chip() {
        let devices = table();
        let (_, jobs) = jobs_of(&devices, period(Ky::Month(12), 2026));
        let rows = late_rows(&devices, &jobs, today());
        let got: Vec<(&str, i64)> = rows.iter().map(|r| (r.code.as_str(), r.days)).collect();
        assert_eq!(got, [("B", 1), ("C", 0)]);
    }

    #[test]
    fn late_rows_quarter_lists_each_overdue_month() {
        let devices = vec![device("M", "G", 1, Some(d(2026, 9, 1)), vec![])];
        let (_, jobs) = jobs_of(&devices, period(Ky::Quarter(4), 2026));
        let days: Vec<i64> = late_rows(&devices, &jobs, today()).iter().map(|r| r.days).collect();
        assert_eq!(days, [75, 44, 14]);
    }

    #[test]
    fn late_rows_ties_by_code_and_cap() {
        let devices: Vec<Device> =
            (0..305).map(|i| device(&format!("X{:03}", 304 - i), "G", 1, Some(d(2026, 11, 14)), vec![])).collect();
        let (_, jobs) = jobs_of(&devices, period(Ky::Month(12), 2026));
        let rows = late_rows(&devices, &jobs, today());
        assert_eq!(rows.len(), LATE_ROWS_MAX);
        assert_eq!(rows[0].code, "X000");
        assert_eq!(rows[1].code, "X001");
        assert!(rows.iter().all(|r| r.days == 1));
    }

    #[test]
    fn upcoming_months_cover_the_window() {
        assert_eq!(upcoming_months(d(2026, 12, 15)), vec![(d(2026, 12, 1), d(2026, 12, 31))]);
        assert_eq!(upcoming_months(d(2026, 12, 28)), vec![(d(2026, 12, 1), d(2026, 12, 31)), (d(2027, 1, 1), d(2027, 1, 31))]);
        assert_eq!(upcoming_months(d(2026, 2, 25)), vec![(d(2026, 2, 1), d(2026, 2, 28)), (d(2026, 3, 1), d(2026, 3, 31))]);
        assert_eq!(upcoming_months(d(2026, 12, 31)), vec![(d(2027, 1, 1), d(2027, 1, 31))]);
        // today+6 still inside this month -> only one month
        assert_eq!(upcoming_months(d(2026, 12, 25)), vec![(d(2026, 12, 1), d(2026, 12, 31))]);
        assert_eq!(upcoming_months(d(2026, 12, 26)), vec![(d(2026, 12, 1), d(2026, 12, 31)), (d(2027, 1, 1), d(2027, 1, 31))]);
        assert_eq!(upcoming_months(d(2026, 2, 22)), vec![(d(2026, 2, 1), d(2026, 2, 28))]);
    }

    #[test]
    fn upcoming_window_edges() {
        // due dates: tomorrow 16/12, today 15/12 (late), +6 = 21/12, +7 = 22/12 (outside), done-in-month device
        let devices = vec![
            device("T1", "G", 1, Some(d(2026, 11, 16)), vec![]),
            device("T0", "G", 1, Some(d(2026, 11, 15)), vec![]),
            device("P6", "G", 1, Some(d(2026, 11, 21)), vec![]),
            device("P7", "G", 1, Some(d(2026, 11, 22)), vec![]),
            device("DN", "G", 1, Some(d(2026, 12, 1)), vec![d(2026, 12, 1)]),
        ];
        let (total, rows) = upcoming(&devices, today());
        let codes: Vec<&str> = rows.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(codes, ["T1", "P6"]);
        assert_eq!(total, 2);
        assert_eq!(rows[0].due, "16/12");
    }

    #[test]
    fn upcoming_crosses_into_next_month_and_year_and_caps_rows() {
        let t = d(2026, 12, 28);
        let devices = vec![
            device("A", "G", 1, Some(d(2026, 12, 3)), vec![]),  // due 03/01/2027 (inside, +6)
            device("B", "G", 1, Some(d(2026, 12, 5)), vec![]),  // due 05/01/2027 (> 04/01)
            device("C", "G", 1, Some(d(2026, 11, 29)), vec![]), // due 29/12/2026
            device("D", "G", 1, Some(d(2026, 12, 4)), vec![]),  // due 04/01/2027 (+7, outside)
        ];
        let (total, rows) = upcoming(&devices, t);
        let got: Vec<(&str, &str)> = rows.iter().map(|r| (r.code.as_str(), r.due.as_str())).collect();
        assert_eq!(got, [("C", "29/12"), ("A", "03/01")]);
        assert_eq!(total, 2);
        let many: Vec<Device> = (0..9).map(|i| device(&format!("U{i}"), "G", 1, Some(d(2026, 11, 20)), vec![])).collect();
        let (total, rows) = upcoming(&many, d(2026, 12, 15));
        assert_eq!((total, rows.len()), (9, LIST_ROWS));
    }
}
