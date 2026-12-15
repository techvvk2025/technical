//! Maintenance counts for a reporting period (month or quarter): "Đã hoàn thành / Sắp đến hạn / Trễ hạn".
//! Used by the home card "Bảo trì" (current month) and meant for the Maintenance overview page (TASK-122)
//! so both show the same numbers.
//!
//! One "job" = one device x one calendar month of the period (a quarter is up to 3 jobs per device).
//! - done     = the device has a maintenance date in that month (a date after today counts, like the plan grids);
//! - late     = no date in that month and its due date is today or earlier (T6: due TODAY is already late);
//! - upcoming = no date in that month and its due date is after today.
//!
//! `done + upcoming + late` = the plan. Devices without a frequency or without any history are not counted.

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::api::plan::PlanCell;
use crate::components::ui::period::Period;
use crate::server::auto_plan::{self, Device};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeriodCounts {
    pub done: i64,
    pub upcoming: i64,
    pub late: i64,
}

/// Month ranges (first day, last day) covered by a period: 1 for a month, 3 for a quarter.
pub fn month_cells(period: Period) -> Vec<(NaiveDate, NaiveDate)> {
    let all = auto_plan::month_ranges(period.year);
    period.months().filter_map(|m| all.get((m as usize).checked_sub(1)?).copied()).collect()
}

/// Counts jobs over the given month cells. `compute_cells` marks a cell `overdue` when due < today;
/// shifting today by one day makes it due <= today, which is the T6 rule ("late" includes due today).
pub fn period_counts(devices: Vec<Device>, months: &[(NaiveDate, NaiveDate)], today: NaiveDate) -> PeriodCounts {
    let cutoff = today.succ_opt().unwrap_or(today);
    let mut counts = PeriodCounts::default();
    for item in auto_plan::compute(devices, months, cutoff) {
        for cell in item.cells {
            match cell {
                PlanCell::Empty => {}
                PlanCell::Done { .. } => counts.done += 1,
                PlanCell::Due { overdue: true, .. } => counts.late += 1,
                PlanCell::Due { overdue: false, .. } => counts.upcoming += 1,
            }
        }
    }
    counts
}

/// Loads the devices (2 parallel queries) and counts the jobs of the period.
pub async fn load(pool: &PgPool, period: Period, today: NaiveDate) -> Result<PeriodCounts, sqlx::Error> {
    let months = month_cells(period);
    let (Some(first), Some(last)) = (months.first(), months.last()) else {
        return Ok(PeriodCounts::default());
    };
    let devices = auto_plan::load_devices(pool, "", "", first.0, last.1).await?;
    Ok(period_counts(devices, &months, today))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::ui::period::Ky;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn device(code: &str, freq: i32, last: Option<NaiveDate>, dates: Vec<NaiveDate>) -> Device {
        Device {
            id: code.into(),
            code: code.into(),
            name: code.into(),
            group_name: "G".into(),
            frequency_label: String::new(),
            frequency_months: freq,
            last,
            dates,
        }
    }

    /// Table 4.1 of the TDD, today = 15/12/2026.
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
    fn month_counts_follow_the_tdd_table() {
        let c = period_counts(table(), &december(), d(2026, 12, 15));
        assert_eq!(c, PeriodCounts { done: 3, upcoming: 1, late: 2 });
        assert_eq!(c.done + c.upcoming + c.late, 6);
    }

    #[test]
    fn due_today_is_late_and_due_tomorrow_is_upcoming() {
        let c = period_counts(
            vec![device("C", 1, Some(d(2026, 11, 15)), vec![]), device("D", 1, Some(d(2026, 11, 16)), vec![])],
            &december(),
            d(2026, 12, 15),
        );
        assert_eq!(c, PeriodCounts { done: 0, upcoming: 1, late: 1 });
    }

    #[test]
    fn two_maintenance_dates_in_one_month_count_as_one_job() {
        let c = period_counts(
            vec![device("H", 1, Some(d(2026, 12, 18)), vec![d(2026, 12, 2), d(2026, 12, 18)])],
            &december(),
            d(2026, 12, 15),
        );
        assert_eq!(c, PeriodCounts { done: 1, upcoming: 0, late: 0 });
    }

    #[test]
    fn quarter_has_three_month_cells_and_sums_to_the_non_empty_cells() {
        let q4 = month_cells(Period { ky: Ky::Quarter(4), year: 2026 });
        assert_eq!(q4.len(), 3);
        assert_eq!((q4[0].0, q4[2].1), (d(2026, 10, 1), d(2026, 12, 31)));
        // monthly device last done 01/09: due 01/10, 01/11, 01/12 (all past or today) => 3 late cells
        let c = period_counts(vec![device("M", 1, Some(d(2026, 9, 1)), vec![])], &q4, d(2026, 12, 15));
        assert_eq!(c, PeriodCounts { done: 0, upcoming: 0, late: 3 });
        // a device done 10/11: 1 done cell (Nov); its next due 10/12 is already past => 1 late cell
        let c = period_counts(vec![device("N", 1, Some(d(2026, 11, 10)), vec![d(2026, 11, 10)])], &q4, d(2026, 12, 15));
        assert_eq!(c, PeriodCounts { done: 1, upcoming: 0, late: 1 });
    }

    #[test]
    fn no_devices_means_zero() {
        assert_eq!(period_counts(vec![], &december(), d(2026, 12, 15)), PeriodCounts::default());
    }
}
