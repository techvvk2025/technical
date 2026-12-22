//! Numbers of the home card "Lịch tiệc": parties today / in the next 7 days / rest of the month, and how many
//! parties of the next 7 days need a stage check. A "party" is one row of the Banquet calendar (every source).
//! Pure helpers (`windows`, `stage_check_count`) are unit tested; `summary` loads the data.

use super::events::today_vn;
use super::parties::{build_parties, load_range};
use super::stage_info::{self, StageInfo};
use super::{internal, pool};
use crate::event_visual::api::{EventsSummary, Party};
use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;
use std::collections::HashMap;

/// Counts in one query: today, today..today+6, today..end of month (rows are filtered per column).
const COUNT_SQL: &str = "SELECT count(*) FILTER (WHERE event_date = $1::date), \
       count(*) FILTER (WHERE event_date <= $2::date), count(*) FILTER (WHERE event_date <= $3::date) \
       FROM banquet_events WHERE event_date BETWEEN $1::date AND GREATEST($2::date, $3::date)";

/// (last day of the 7-day window = today + 6, last day of the month of `today`).
pub fn windows(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let week_end = today + Duration::days(6);
    let (y, m) = if today.month() == 12 { (today.year() + 1, 1) } else { (today.year(), today.month() + 1) };
    let month_end = NaiveDate::from_ymd_opt(y, m, 1).and_then(|d| d.pred_opt()).unwrap_or(today);
    (week_end, month_end)
}

/// Parties that have a matched BEO whose stage is skewed or whose BEO sizes differ from the layout.
/// A party without a BEO (or whose BEO has no stage info) never counts.
pub fn stage_check_count(parties: &[Party], infos: &HashMap<i64, StageInfo>) -> i64 {
    parties
        .iter()
        .filter_map(|p| p.beo.as_ref())
        .filter_map(|b| infos.get(&b.id))
        .filter(|info| needs_check(info))
        .count() as i64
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
    let (counts, (bq, beos, links)) = tokio::try_join!(counts, load_range(today, week_end))?;
    let parties = build_parties(&bq, &beos, &links);
    let ids: Vec<i64> = parties.iter().filter_map(|p| p.beo.as_ref().map(|b| b.id)).collect();
    let infos = stage_info::load(&ids).await?;
    Ok(EventsSummary {
        today: counts.0,
        next_7_days: counts.1,
        rest_of_month: counts.2,
        month: today.month(),
        stage_check: stage_check_count(&parties, &infos),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_visual::api::PartyBeo;
    use beo_parser::Skew;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn party(beo: Option<i64>) -> Party {
        Party {
            key: "k".into(),
            date: "2026-12-15".into(),
            day: 15,
            time_text: "11:00 – 14:00".into(),
            morning: true,
            name: "n".into(),
            planned_name: "n".into(),
            hall_label: "FELIX 3".into(),
            hall_detail: String::new(),
            guests: 100,
            beo: beo.map(|id| PartyBeo { id, score: 90, manual: true }),
            skew: None,
        }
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
    fn only_parties_with_a_beo_and_a_skew_or_diff_need_a_stage_check() {
        let skewed = StageInfo { skew: Some(Skew::Right), ..Default::default() };
        let differs = StageInfo { diffs: vec!["Sân khấu: BEO 6 × 3,6 m · Layout 7,2 × 3,6 m".into()], ..Default::default() };
        let both = StageInfo { skew: Some(Skew::Left), diffs: vec!["x".into()], ..Default::default() };
        let standard = StageInfo::default();
        let infos: HashMap<i64, StageInfo> =
            [(1, skewed), (2, differs), (3, both), (4, standard)].into_iter().collect();
        let parties = vec![
            party(Some(1)),
            party(Some(2)),
            party(Some(3)),
            party(Some(4)),
            party(Some(99)), // BEO id without stage info
            party(None),     // no BEO: never counts
        ];
        assert_eq!(stage_check_count(&parties, &infos), 3);
        assert_eq!(stage_check_count(&[], &infos), 0);
    }
}
