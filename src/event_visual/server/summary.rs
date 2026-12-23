//! Numbers of the home card "Lịch tiệc": parties today / in the next 7 days / rest of the month, and how many
//! parties of the next 7 days need a stage check. A "party" is one BEO of the weekly calendar (the user, 23/12/2026: the
//! weekly calendar is the standard), the same source as the Tổng quan page.
//! Pure helpers (`windows`, `needs_check`) are unit tested; `summary` loads the data.

use super::events::today_vn;
use super::parties::load_beos;
use super::stage_info::{self, StageInfo};
use super::{internal, pool};
use crate::event_visual::api::EventsSummary;
use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;

/// Counts in one query: today, today..today+6, today..end of month (rows are filtered per column).
const COUNT_SQL: &str = "SELECT count(*) FILTER (WHERE event_date = $1::date), \
       count(*) FILTER (WHERE event_date <= $2::date), count(*) FILTER (WHERE event_date <= $3::date) \
       FROM events WHERE event_date BETWEEN $1::date AND GREATEST($2::date, $3::date)";

/// (last day of the 7-day window = today + 6, last day of the month of `today`).
pub fn windows(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let week_end = today + Duration::days(6);
    let (y, m) = if today.month() == 12 { (today.year() + 1, 1) } else { (today.year(), today.month() + 1) };
    let month_end = NaiveDate::from_ymd_opt(y, m, 1).and_then(|d| d.pred_opt()).unwrap_or(today);
    (week_end, month_end)
}

/// Sân khấu lệch hoặc số đo trên BEO khác layout.
pub fn needs_check(info: &StageInfo) -> bool {
    info.skew.is_some() || !info.diffs.is_empty()
}

pub async fn summary() -> Result<EventsSummary, ServerFnError> {
    let today = today_vn();
    let (week_end, month_end) = windows(today);
    // Independent reads: run together so the card waits for the slowest one only.
    let counts = async {
        sqlx::query_as::<_, (i64, i64, i64)>(COUNT_SQL)
            .bind(today)
            .bind(week_end)
            .bind(month_end)
            .fetch_one(&pool())
            .await
            .map_err(internal)
    };
    let (counts, beos) = tokio::try_join!(counts, load_beos(today, week_end))?;
    let ids: Vec<i64> = beos.iter().map(|r| r.0).collect();
    let infos = stage_info::load(&ids).await?;
    Ok(EventsSummary {
        today: counts.0,
        next_7_days: counts.1,
        rest_of_month: counts.2,
        month: today.month(),
        stage_check: infos.values().filter(|i| needs_check(i)).count() as i64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use beo_parser::Skew;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn windows_cross_into_next_month_only_for_the_week() {
        assert_eq!(windows(d(2026, 12, 15)), (d(2026, 12, 21), d(2026, 12, 31)));
        assert_eq!(windows(d(2026, 12, 28)), (d(2027, 1, 3), d(2026, 12, 31)));
        assert_eq!(windows(d(2026, 12, 31)), (d(2027, 1, 6), d(2026, 12, 31)));
        assert_eq!(windows(d(2026, 2, 10)), (d(2026, 2, 16), d(2026, 2, 28)));
        assert_eq!(windows(d(2028, 2, 10)).1, d(2028, 2, 29));
    }

    #[test]
    fn only_a_skew_or_a_diff_needs_a_stage_check() {
        let skewed = StageInfo { skew: Some(Skew::Right), ..Default::default() };
        let differs = StageInfo { diffs: vec!["Sân khấu: BEO 6 × 3,6 m · Layout 7,2 × 3,6 m".into()], ..Default::default() };
        let both = StageInfo { skew: Some(Skew::Left), diffs: vec!["x".into()], ..Default::default() };
        let standard = StageInfo::default();
        assert_eq!([&skewed, &differs, &both, &standard].map(needs_check), [true, true, true, false]);
    }
}
