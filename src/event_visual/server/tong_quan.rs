//! Số liệu trang Tổng quan Lịch tiệc: phiếu BEO của kỳ đang chọn, cùng nguồn với Lịch tuần và thẻ ở Trang chủ (`summary.rs`).

use super::events::{iso, today_vn};
use super::parties::{build_parties, load_beos, load_range, the_cua_ngay, EvRow};
use super::stage_info::{self, StageInfo};
use super::summary::needs_check;
use crate::components::ui::day::Day;
use crate::components::ui::period::Ky;
use crate::components::ui::{OverviewRow, Period, PeriodQuery, TodoItem, Tone, ROWS_MAX};
use crate::event_visual::api::{BeoCard, EventsOverview, Party, PartyCell};
use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;
use std::collections::{BTreeMap, HashMap};

/// Mọi số của kỳ đang chọn, đếm trên phiếu BEO (cùng nguồn và cách xếp với Lịch tuần).
pub async fn load(query: PeriodQuery) -> Result<EventsOverview, ServerFnError> {
    let today = today_vn();
    let period = query.resolve(Day::from(today));
    let (first, last) = period.range();
    let (from, to) = (first.to_naive().unwrap_or(today), last.to_naive().unwrap_or(today));
    let beos = load_beos(from, to).await?;
    let ids: Vec<i64> = beos.iter().map(|r| r.0).collect();
    let infos = stage_info::load(&ids).await?;
    Ok(build(period, &beos, &infos, today))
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

/// Bong bóng thông báo: phiếu BEO mới hoặc bản sửa, của tiệc từ hôm nay trở đi, sau `tu`.
pub async fn bong_bong(tu: chrono::DateTime<chrono::Utc>) -> Result<i64, ServerFnError> {
    sqlx::query_scalar("SELECT count(*) FROM events WHERE updated_at > $1 AND event_date >= $2")
        .bind(tu)
        .bind(today_vn())
        .fetch_one(&super::pool())
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

fn todo(p: &Party, infos: &HashMap<i64, StageInfo>, kinds: &[&str], today: NaiveDate) -> Option<TodoItem> {
    let r = row(p, infos);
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

fn build(p: Period, beos: &[EvRow], infos: &HashMap<i64, StageInfo>, today: NaiveDate) -> EventsOverview {
    let mut moi_ngay: BTreeMap<NaiveDate, i64> = BTreeMap::new();
    for r in beos {
        *moi_ngay.entry(r.1).or_default() += 1;
    }
    let dem = |f: &dyn Fn(&NaiveDate) -> bool| moi_ngay.iter().filter(|(d, _)| f(d)).map(|(_, n)| n).sum::<i64>();
    let dang_chay = p.contains(Day::from(today));

    // Kỳ đang chạy: hôm nay và các ngày tới lên đầu, ngày đã qua (mới nhất trước) ở dưới. Kỳ khác: theo ngày tăng dần.
    let (mut ngay, mut da_qua): (Vec<NaiveDate>, Vec<NaiveDate>) = moi_ngay.keys().partition(|d| !dang_chay || **d >= today);
    da_qua.reverse();
    ngay.append(&mut da_qua);
    let rows = ngay
        .iter()
        .flat_map(|d| the_cua_ngay(beos, *d, infos).into_iter().map(|c| dong_beo(*d, c, infos)))
        .take(ROWS_MAX as usize)
        .collect();

    let (o_trong, cells) = match p.ky {
        Ky::Month(m) => {
            let days = (1..=31).filter_map(|n| NaiveDate::from_ymd_opt(p.year, m, n));
            let cells = days.map(|d| PartyCell { nhan: d.day().to_string(), so: moi_ngay.get(&d).copied().unwrap_or(0), hom_nay: d == today }).collect();
            (NaiveDate::from_ymd_opt(p.year, m, 1).map(|d| d.weekday().num_days_from_monday()), cells)
        }
        Ky::Quarter(_) => {
            let cells = p.months().map(|m| PartyCell { nhan: format!("Tháng {m}"), so: dem(&|d| d.month() == m), hom_nay: dang_chay && today.month() == m });
            (None, cells.collect())
        }
    };
    EventsOverview {
        ky: p.label(),
        tong: beos.len() as i64,
        da_dien_ra: dem(&|d| *d < today),
        hom_nay: dang_chay.then(|| dem(&|d| *d == today)),
        sap_toi: dem(&|d| *d > today),
        stage_check: beos.iter().filter(|r| infos.get(&r.0).is_some_and(needs_check)).count() as i64,
        o_trong,
        cells,
        rows,
    }
}

fn dong_beo(d: NaiveDate, c: BeoCard, infos: &HashMap<i64, StageInfo>) -> OverviewRow {
    let start = c.time.split(['-', '–']).next().unwrap_or("").trim();
    let (stage, tone) = if infos.get(&c.id).is_some_and(needs_check) { ("Cần kiểm tra", Tone::Warn) } else { ("Bình thường", Tone::Ok) };
    let (y, w) = iso(d);
    OverviewRow {
        cells: vec![format!("{} {} {start}", weekday(d), d.format("%d/%m")).trim().to_string(), c.hall_label, c.title, stage.to_string()],
        tone,
        href: Some(format!("/events/{}?from=week&y={y}&w={w}", c.id)),
    }
}

fn weekday(d: NaiveDate) -> &'static str {
    ["T2", "T3", "T4", "T5", "T6", "T7", "CN"][d.weekday().num_days_from_monday() as usize]
}

fn row(p: &Party, infos: &HashMap<i64, StageInfo>) -> OverviewRow {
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
    OverviewRow { cells: vec![start.to_string(), p.hall_label.clone(), p.name.clone(), stage.to_string()], tone, href }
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

    fn beo(id: i64, date: NaiveDate) -> EvRow {
        (id, date, 11, "Happy Wedding".into(), format!("Tiệc {id}"), "FELIX 3".into(), None, None, "11:00 - 14:00".into())
    }

    fn ky(ky: &str, nam: i32, today: NaiveDate) -> Period {
        PeriodQuery::from_raw(Some(ky), Some(nam)).resolve(Day::from(today))
    }

    #[test]
    fn so_lieu_dung_ky_dang_chon() {
        let today = d(2026, 12, 15);
        let infos: HashMap<i64, StageInfo> = [(1, StageInfo { skew: Some(Skew::Left), ..Default::default() })].into_iter().collect();
        let t12 = [beo(1, d(2026, 12, 1)), beo(2, d(2026, 12, 2)), beo(3, today), beo(4, today), beo(5, d(2026, 12, 20))];
        let o = build(ky("t12", 2026, today), &t12, &infos, today);
        assert_eq!((o.ky.as_str(), o.tong, o.da_dien_ra, o.hom_nay, o.sap_toi, o.stage_check), ("Tháng 12/2026", 5, 2, Some(2), 1, 1));
        // 01/12/2026 là thứ 3: một ô trống trước ngày 1
        assert_eq!((o.o_trong, o.cells.len(), o.cells[14].clone()), (Some(1), 31, PartyCell { nhan: "15".into(), so: 2, hom_nay: true }));
        let ngay: Vec<&str> = o.rows.iter().map(|r| r.cells[0].as_str()).collect();
        assert_eq!(ngay, ["T3 15/12 11:00", "T3 15/12 11:00", "CN 20/12 11:00", "T4 02/12 11:00", "T3 01/12 11:00"]);
        assert_eq!((o.rows[4].cells[3].as_str(), o.rows[4].href.as_deref()), ("Cần kiểm tra", Some("/events/1?from=week&y=2026&w=49")));

        // Kỳ đã qua: không có "Hôm nay", danh sách theo ngày tăng dần
        let t11 = [beo(6, d(2026, 11, 3)), beo(7, d(2026, 11, 30))];
        let o = build(ky("t11", 2026, today), &t11, &infos, today);
        assert_eq!((o.tong, o.da_dien_ra, o.hom_nay, o.sap_toi, o.cells.len()), (2, 2, None, 0, 30));
        assert_eq!(o.rows[0].cells[0], "T3 03/11 11:00");

        // Quý: 3 ô tháng, cộng lại bằng tổng
        let q4: Vec<EvRow> = t11.iter().chain(&t12).cloned().collect();
        let o = build(ky("q4", 2026, today), &q4, &infos, today);
        assert_eq!((o.tong, o.o_trong), (7, None));
        assert_eq!(o.cells.iter().map(|c| (c.nhan.as_str(), c.so, c.hom_nay)).collect::<Vec<_>>(), [("Tháng 10", 0, false), ("Tháng 11", 2, false), ("Tháng 12", 5, true)]);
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
}
