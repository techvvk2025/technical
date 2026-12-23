//! Số liệu trang Tổng quan Lịch tiệc. Ghép BEO và kiểm tra sân khấu dùng chung với thẻ ở Trang chủ (`summary.rs`).

use super::events::today_vn;
use super::parties::{build_parties, load_range};
use super::stage_info::{self, StageInfo};
use super::summary::{needs_check, stage_check_count, windows};
use super::{internal, pool};
use crate::components::ui::day::Day;
use crate::components::ui::{OverviewRow, Period, PeriodQuery, TodoItem, Tone};
use crate::event_visual::api::{EventsOverview, Party};
use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;
use std::collections::HashMap;

pub async fn load(query: PeriodQuery) -> Result<EventsOverview, ServerFnError> {
    let today = today_vn();
    let (week_end, _) = windows(today);
    let period = query.resolve(Day::from(today));
    let (from, to) = count_range(period, today);
    let count = async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM banquet_events WHERE event_date BETWEEN $1 AND $2")
            .bind(from)
            .bind(to)
            .fetch_one(&pool())
            .await
            .map_err(internal)
    };
    let (in_period, (bq, beos, links)) = tokio::try_join!(count, load_range(today, week_end))?;
    let parties = build_parties(&bq, &beos, &links);
    let ids: Vec<i64> = parties.iter().filter_map(|p| p.beo.as_ref().map(|b| b.id)).collect();
    let infos = stage_info::load(&ids).await?;
    Ok(EventsOverview { ky: period.ky.label(), in_period, ..build(&parties, &infos, today) })
}

/// Ô "Cần xử lý hôm nay": tiệc hôm nay và ngày mai (người dùng chọn 2a, 23/12/2026).
pub async fn viec_hom_nay(kinds: &[&str]) -> Result<Vec<TodoItem>, ServerFnError> {
    let today = today_vn();
    let (bq, beos, links) = load_range(today, today + Duration::days(1)).await?;
    let parties = build_parties(&bq, &beos, &links);
    let ids: Vec<i64> = parties.iter().filter_map(|p| p.beo.as_ref().map(|b| b.id)).collect();
    let infos = stage_info::load(&ids).await?;
    Ok(parties.iter().filter_map(|p| todo(p, &infos, kinds, today)).collect())
}

fn todo(p: &Party, infos: &HashMap<i64, StageInfo>, kinds: &[&str], today: NaiveDate) -> Option<TodoItem> {
    let r = row(p, infos, "");
    let (kind, suffix) = match (&p.beo, r.tone) {
        (None, _) => ("events.no_beo", ""),
        (Some(_), Tone::Warn) => ("events.stage", " – kiểm tra sân khấu"),
        _ => return None,
    };
    if !kinds.contains(&kind) {
        return None;
    }
    let start = &r.cells[0];
    let day = if p.date == today.to_string() { "Hôm nay" } else { "Ngày mai" };
    Some(TodoItem {
        at: format!("{} {start:0>5}", p.date),
        work: format!("{} · {}{suffix}", p.name, p.hall_label),
        due: format!("{day} {start}").trim().to_string(),
        status: r.cells[3].clone(),
        tone: r.tone,
        href: r.href.or(Some("/events/week".into())),
    })
}

/// Kỳ hiện tại đếm từ hôm nay (cùng phạm vi với thẻ ở Trang chủ); kỳ khác đếm cả kỳ.
fn count_range(p: Period, today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let (first, last) = p.range();
    let from = if p.contains(Day::from(today)) { today } else { first.to_naive().unwrap_or(today) };
    (from, last.to_naive().unwrap_or(today))
}

/// `parties` = tiệc từ hôm nay đến hôm nay + 6, đã sắp theo ngày và buổi.
fn build(parties: &[Party], infos: &HashMap<i64, StageInfo>, today: NaiveDate) -> EventsOverview {
    let on = |d: NaiveDate| {
        let iso = d.to_string();
        parties.iter().filter(move |p| p.date == iso)
    };
    let tomorrow = today + Duration::days(1);
    let near: Vec<OverviewRow> = on(today).map(|p| row(p, infos, "")).chain(on(tomorrow).map(|p| row(p, infos, weekday(tomorrow)))).collect();
    EventsOverview {
        today: on(today).count() as i64,
        next_7_days: parties.len() as i64,
        stage_check: stage_check_count(parties, infos),
        days: (0..7).map(|i| today + Duration::days(i)).map(|d| (format!("{} {}", weekday(d), d.day()), on(d).count() as i64)).collect(),
        near_total: near.len() as i64,
        near,
        ..Default::default()
    }
}

fn weekday(d: NaiveDate) -> &'static str {
    ["T2", "T3", "T4", "T5", "T6", "T7", "CN"][d.weekday().num_days_from_monday() as usize]
}

fn row(p: &Party, infos: &HashMap<i64, StageInfo>, prefix: &str) -> OverviewRow {
    let start = p.time_text.split(['-', '–']).next().unwrap_or("").trim();
    let (stage, tone) = match &p.beo {
        None => ("Chưa có BEO", Tone::Plain),
        Some(b) if infos.get(&b.id).is_some_and(needs_check) => ("Cần kiểm tra", Tone::Warn),
        Some(_) => ("Khớp BEO", Tone::Ok),
    };
    let href = p.beo.as_ref().and_then(|b| {
        let d: NaiveDate = p.date.parse().ok()?;
        Some(format!("/events/{}?from=month&y={}&m={}&d={}", b.id, d.year(), d.month(), d.day()))
    });
    OverviewRow { cells: vec![format!("{prefix} {start}").trim().to_string(), p.hall_label.clone(), p.name.clone(), stage.to_string()], tone, href }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_visual::api::PartyBeo;
    use beo_parser::Skew;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn party(date: &str, beo: Option<i64>) -> Party {
        Party {
            key: "k".into(),
            date: date.into(),
            day: 1,
            time_text: "11:00 – 14:00".into(),
            morning: true,
            name: "Tiệc".into(),
            planned_name: "Tiệc".into(),
            hall_label: "FELIX 3".into(),
            hall_detail: String::new(),
            guests: 0,
            beo: beo.map(|id| PartyBeo { id, score: 90, manual: false }),
            skew: None,
        }
    }

    #[test]
    fn hom_nay_ngay_mai_va_bay_ngay() {
        let infos: HashMap<i64, StageInfo> = [(1, StageInfo { skew: Some(Skew::Left), ..Default::default() }), (2, StageInfo::default())].into_iter().collect();
        let list = [party("2026-12-31", Some(1)), party("2026-12-31", None), party("2027-01-01", Some(2)), party("2027-01-04", Some(1))];
        let o = build(&list, &infos, d(2026, 12, 31));
        assert_eq!((o.today, o.next_7_days, o.near_total, o.stage_check), (2, 4, 3, 2));
        assert_eq!(o.near.iter().map(|r| (r.cells[0].as_str(), r.cells[3].as_str())).collect::<Vec<_>>(), [("11:00", "Cần kiểm tra"), ("11:00", "Chưa có BEO"), ("T6 11:00", "Khớp BEO")]);
        assert_eq!(o.near[2].href.as_deref(), Some("/events/2?from=month&y=2027&m=1&d=1"));
        assert_eq!(o.near[1].href, None);
        assert_eq!(o.days.len(), 7);
        assert_eq!((o.days[0].clone(), o.days[4].clone()), (("T5 31".to_string(), 2), ("T2 4".to_string(), 1)));
    }

    #[test]
    fn viec_can_xu_ly_hom_nay_ngay_mai() {
        let infos: HashMap<i64, StageInfo> = [(1, StageInfo { skew: Some(Skew::Left), ..Default::default() }), (2, StageInfo::default())].into_iter().collect();
        let today = d(2026, 12, 31);
        let run = |p: Party, k: &[&str]| todo(&p, &infos, k, today).map(|t| (t.at, t.due, t.status));
        assert_eq!(run(party("2026-12-31", Some(1)), &["events.stage"]), Some(("2026-12-31 11:00".into(), "Hôm nay 11:00".into(), "Cần kiểm tra".into())));
        assert_eq!(run(party("2027-01-01", None), &["events.no_beo"]), Some(("2027-01-01 11:00".into(), "Ngày mai 11:00".into(), "Chưa có BEO".into())));
        assert_eq!(run(party("2027-01-01", None), &["events.stage"]), None);
        assert_eq!(run(party("2026-12-31", Some(2)), &["events.stage", "events.no_beo"]), None);
    }

    #[test]
    fn ky_hien_tai_dem_tu_hom_nay() {
        let today = d(2026, 12, 15);
        let r = |ky: Option<&str>, nam| count_range(PeriodQuery::from_raw(ky, nam).resolve(Day::from(today)), today);
        assert_eq!(r(None, None), (today, d(2026, 12, 31)));
        assert_eq!(r(Some("q4"), Some(2026)), (today, d(2026, 12, 31)));
        assert_eq!(r(Some("t11"), Some(2026)), (d(2026, 11, 1), d(2026, 11, 30)));
    }
}
