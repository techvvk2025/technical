//! Dữ liệu cho mục LỊCH TIỆC: Lịch Tháng (tiệc Banquet kèm phiếu BEO đã ghép), Lịch Tuần (phiếu BEO từ mail,
//! 30 ngày trước đến 30 ngày sau hôm nay) và thao tác ghép thủ công của quản trị viên.
//!
//! Việc tính điểm khớp nằm ở `matching.rs`; ở đây chỉ nạp dữ liệu, gọi ghép rồi dựng kiểu dữ liệu cho giao diện.
//! Các hàm `build_*` là hàm thuần để kiểm thử.

use super::banquet::{month_view, parse_guests};
use super::events::{clamp_week, iso, today_vn};
use super::stage_info::{self, StageInfo};
use super::matching::{assign, banquet_key, hall_order, parse_hall, score, Side};
use super::{internal, pool};
use crate::event_visual::api::*;
use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Timelike, Weekday};
use leptos::prelude::ServerFnError;
use std::collections::HashMap;

/// Tiệc bắt đầu trước 14:30 là SÁNG (cùng quy tắc của lịch tháng Banquet).
const MORNING_BEFORE_MINUTES: i32 = 14 * 60 + 30;
/// Lịch Tuần chỉ hiện phiếu trong khoảng này quanh hôm nay.
pub const WINDOW_DAYS: i64 = 30;

/// event_date, time_text, start_minutes, event_name, hall, guests
pub type BqRow = (NaiveDate, String, i32, String, String, String);
/// id, event_date, slot, event_type, event_name, location, event_start, event_end, event_time
pub type EvRow = (i64, NaiveDate, i32, String, String, String, Option<NaiveTime>, Option<NaiveTime>, String);

const BQ_SQL: &str = "SELECT event_date, time_text, start_minutes, event_name, hall, guests FROM banquet_events \
                      WHERE event_date BETWEEN $1 AND $2 ORDER BY event_date, start_minutes, id";
const EV_COLS: &str = "id, event_date, slot, event_type, event_name, location, event_start, event_end, event_time";

fn minutes(t: NaiveTime) -> i32 {
    (t.hour() * 60 + t.minute()) as i32
}

/// "11:00 - 14:00" -> 660
fn text_start(s: &str) -> Option<i32> {
    let first = s.trim().split(['-', '–']).next()?;
    let mut it = first.trim().split(':');
    let h: i32 = it.next()?.trim().parse().ok()?;
    let m: i32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    Some(h * 60 + m)
}

fn hhmm(m: i32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

fn ev_start(r: &EvRow) -> Option<i32> {
    r.6.map(minutes).or_else(|| text_start(&r.8))
}

fn ev_side(r: &EvRow) -> Side {
    Side { date: r.1, start: ev_start(r), hall: r.5.clone(), name: r.4.clone() }
}

fn bq_side(r: &BqRow) -> Side {
    Side { date: r.0, start: Some(r.2), hall: r.4.clone(), name: r.3.clone() }
}

fn bq_key(r: &BqRow) -> String {
    banquet_key(r.0, r.2, &r.4, &r.3)
}

/// "Happy Wedding · Hữu Tài & Thanh Xuân" (cùng cách ghép tiêu đề với trang chi tiết phiếu).
fn ev_title(r: &EvRow) -> String {
    let (ty, name) = (r.3.trim(), r.4.trim());
    match (ty.is_empty(), name.is_empty()) {
        (_, true) => ty.to_string(),
        (true, false) => name.to_string(),
        (false, false) => format!("{ty} · {name}"),
    }
}

fn ev_time(r: &EvRow) -> String {
    match (r.6, r.7) {
        (Some(a), Some(b)) => format!("{}–{}", a.format("%H:%M"), b.format("%H:%M")),
        _ => r.8.trim().to_string(),
    }
}

/// Ghép các tiệc Banquet với phiếu BEO rồi dựng danh sách hiển thị đã sắp:
/// ngày, buổi (sáng trước), Felix trước Nora sau (rồi sảnh khác), giờ bắt đầu.
pub fn build_parties(bq: &[BqRow], beos: &[EvRow], links: &HashMap<String, i64>) -> Vec<Party> {
    let sides: Vec<Side> = bq.iter().map(bq_side).collect();
    let beo_sides: Vec<(i64, Side)> = beos.iter().map(|r| (r.0, ev_side(r))).collect();
    let manual: HashMap<usize, i64> =
        bq.iter().enumerate().filter_map(|(i, r)| links.get(&bq_key(r)).map(|e| (i, *e))).collect();
    let assigned = assign(&sides, &beo_sides, &manual);
    let mut out: Vec<_> = bq
        .iter()
        .zip(assigned)
        .map(|(r, a)| {
            let hall = parse_hall(&r.4);
            let beo_row = a.and_then(|a| beos.iter().find(|e| e.0 == a.event_id));
            let beo_title = beo_row.map(ev_title).filter(|t| !t.is_empty());
            let morning = r.2 < MORNING_BEFORE_MINUTES;
            let sort_key = (r.0, !morning, hall_order(&hall), r.2, r.3.clone());
            let party = Party {
                key: bq_key(r),
                date: r.0.format("%Y-%m-%d").to_string(),
                day: r.0.day(),
                time_text: r.1.replace(" - ", " – "),
                morning,
                name: beo_title.unwrap_or_else(|| r.3.clone()),
                planned_name: r.3.clone(),
                hall_label: hall.label,
                hall_detail: hall.detail,
                guests: parse_guests(&r.5),
                beo: a.map(|a| PartyBeo { id: a.event_id, score: a.score.total, manual: a.manual }),
                skew: None,
            };
            (sort_key, party)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|(_, p)| p).collect()
}

const WEEKDAY_LABELS: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];

/// Gom phiếu BEO theo ngày. Chỉ giữ ngày có phiếu và ngày hôm nay (nếu nằm trong tuần).
pub fn build_week_days(
    today: NaiveDate,
    monday: NaiveDate,
    rows: &[EvRow],
    infos: &HashMap<i64, StageInfo>,
) -> (Vec<BeoDay>, i64) {
    let mut days: Vec<BeoDay> = Vec::new();
    for i in 0..7 {
        let d = monday + Duration::days(i);
        let mut cards: Vec<(_, BeoCard)> = rows
            .iter()
            .filter(|r| r.1 == d)
            .map(|r| {
                let hall = parse_hall(&r.5);
                let morning = r.2 <= 11;
                let key = (!morning, hall_order(&hall), ev_start(r), r.0);
                let card = BeoCard {
                    id: r.0,
                    time: ev_time(r),
                    title: ev_title(r),
                    hall_label: hall.label,
                    hall_detail: hall.detail,
                    morning,
                    skew: infos.get(&r.0).and_then(StageInfo::skew_key),
                    tiles: infos.get(&r.0).map(|i| i.tiles.clone()).unwrap_or_default(),
                };
                (key, card)
            })
            .collect();
        if cards.is_empty() && d != today {
            continue;
        }
        cards.sort_by(|a, b| a.0.cmp(&b.0));
        let cards: Vec<BeoCard> = cards.into_iter().map(|(_, c)| c).collect();
        let totals = day_totals(&cards);
        days.push(BeoDay {
            date: d.format("%Y-%m-%d").to_string(),
            label: WEEKDAY_LABELS[d.weekday().num_days_from_monday() as usize].to_string(),
            display: d.format("%d/%m").to_string(),
            is_today: d == today,
            cards,
            totals,
        });
    }
    let total = days.iter().map(|d| d.cards.len() as i64).sum();
    (days, total)
}

/// Tổng số tấm của các tiệc trong ngày, tách buổi sáng / chiều. Tiệc không có số đo, hoặc số đo không chia hết cho 1,2 m,
/// không được cộng. `None` nếu cả sân khấu lẫn catwalk đều không có tiệc nào tính được.
pub fn day_totals(cards: &[BeoCard]) -> Option<DayTotals> {
    fn add(sum: &mut Option<PartSum>, p: Option<&PartTiles>, session: usize) {
        if let Some(p) = p.filter(|p| p.divisible) {
            let s = sum.get_or_insert_with(PartSum::default);
            s.large[session] += p.large;
            s.small[session] += p.small;
        }
    }
    let mut t = DayTotals::default();
    for c in cards {
        let session = usize::from(!c.morning);
        add(&mut t.stage, c.tiles.stage.as_ref(), session);
        add(&mut t.catwalk, c.tiles.catwalk.as_ref(), session);
    }
    (t.stage.is_some() || t.catwalk.is_some()).then_some(t)
}

// ---------------------------------------------------------------- Nạp dữ liệu

async fn load_links() -> Result<HashMap<String, i64>, ServerFnError> {
    let rows: Vec<(String, i64)> =
        sqlx::query_as("SELECT banquet_key, event_id FROM banquet_event_links").fetch_all(&pool()).await.map_err(internal)?;
    Ok(rows.into_iter().collect())
}

/// Tiệc Banquet và phiếu BEO trong khoảng ngày, cùng các cặp ghim thủ công (kể cả phiếu nằm ngoài khoảng ngày).
pub(super) async fn load_range(from: NaiveDate, to: NaiveDate) -> Result<(Vec<BqRow>, Vec<EvRow>, HashMap<String, i64>), ServerFnError> {
    let pool = pool();
    let bq: Vec<BqRow> = sqlx::query_as(BQ_SQL).bind(from).bind(to).fetch_all(&pool).await.map_err(internal)?;
    let links = load_links().await?;
    let ids: Vec<i64> = links.values().copied().collect();
    let beos: Vec<EvRow> = sqlx::query_as(&format!(
        "SELECT {EV_COLS} FROM events WHERE event_date BETWEEN $1 AND $2 OR id = ANY($3) \
         ORDER BY event_date, slot, event_start NULLS LAST, id"
    ))
    .bind(from)
    .bind(to)
    .bind(&ids)
    .fetch_all(&pool)
    .await
    .map_err(internal)?;
    Ok((bq, beos, links))
}

pub async fn party_month(year: Option<i32>, month: Option<u32>) -> Result<PartyMonth, ServerFnError> {
    let mv = month_view(year, month).await?;
    let first = NaiveDate::from_ymd_opt(mv.year, mv.month, 1).ok_or_else(|| ServerFnError::new("Tháng không hợp lệ."))?;
    let last = first + Duration::days(i64::from(mv.days_in_month) - 1);
    let db = pool();
    let ((bq, beos, links), next) = tokio::try_join!(load_range(first, last), next_party_after(&db, today_vn()))?;
    let mut parties = build_parties(&bq, &beos, &links);
    let ids: Vec<i64> = parties.iter().filter_map(|p| p.beo.as_ref().map(|b| b.id)).collect();
    let infos = stage_info::load(&ids).await?;
    for p in &mut parties {
        p.skew = p.beo.as_ref().and_then(|b| infos.get(&b.id)).and_then(StageInfo::skew_key);
    }
    let next_party = next.map(|d| d.format("%Y-%m-%d").to_string());
    Ok(PartyMonth { month: mv, parties, next_party })
}

/// Nearest day strictly after `today` that has a Banquet row (any month).
pub(super) async fn next_party_after(pool: &sqlx::PgPool, today: NaiveDate) -> Result<Option<NaiveDate>, ServerFnError> {
    sqlx::query_scalar("SELECT min(event_date) FROM banquet_events WHERE event_date > $1")
        .bind(today)
        .fetch_one(pool)
        .await
        .map_err(internal)
}

pub async fn beo_week(year: Option<i32>, week: Option<u32>) -> Result<BeoWeek, ServerFnError> {
    let today = today_vn();
    let (cy, cw) = iso(today);
    let (year, week) = match (year, week) {
        (Some(y), Some(w)) if (2000..=2100).contains(&y) => clamp_week(y, w),
        _ => (cy, cw),
    };
    let monday =
        NaiveDate::from_isoywd_opt(year, week, Weekday::Mon).ok_or_else(|| ServerFnError::new("Tuần không hợp lệ."))?;
    let sunday = monday + Duration::days(6);
    let (win_from, win_to) = (today - Duration::days(WINDOW_DAYS), today + Duration::days(WINDOW_DAYS));
    let outside = sunday < win_from || monday > win_to;
    let rows: Vec<EvRow> = if outside {
        Vec::new()
    } else {
        sqlx::query_as(&format!(
            "SELECT {EV_COLS} FROM events WHERE event_date BETWEEN $1 AND $2 \
             ORDER BY event_date, slot, event_start NULLS LAST, id"
        ))
        .bind(monday.max(win_from))
        .bind(sunday.min(win_to))
        .fetch_all(&pool())
        .await
        .map_err(internal)?
    };
    let infos = if outside {
        HashMap::new()
    } else {
        let ids: Vec<i64> = rows.iter().map(|r| r.0).collect();
        stage_info::load(&ids).await?
    };
    let (days, total) = if outside { (Vec::new(), 0) } else { build_week_days(today, monday, &rows, &infos) };
    Ok(BeoWeek {
        year,
        week,
        from: monday.format("%d/%m").to_string(),
        to: sunday.format("%d/%m/%Y").to_string(),
        prev: iso(monday - Duration::days(7)),
        next: iso(monday + Duration::days(7)),
        outside,
        today: today.format("%Y-%m-%d").to_string(),
        days,
        total,
    })
}

// ---------------------------------------------------------------- Admin: xem và ghim cặp

fn key_date(key: &str) -> Result<NaiveDate, ServerFnError> {
    key.get(..10)
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .ok_or_else(|| ServerFnError::new("Khóa tiệc không hợp lệ."))
}

const GONE: &str = "Không tìm thấy tiệc này (sheet có thể đã đổi). Hãy tải lại lịch.";

pub async fn match_detail(key: String) -> Result<PartyMatchInfo, ServerFnError> {
    let date = key_date(&key)?;
    let (bq, beos, links) = load_range(date, date).await?;
    let row = bq.iter().find(|r| bq_key(r) == key).ok_or_else(|| ServerFnError::new(GONE))?;
    let parties = build_parties(&bq, &beos, &links);
    let me = parties.iter().find(|p| p.key == key).ok_or_else(|| ServerFnError::new(GONE))?;
    let bside = bq_side(row);
    let bhall = parse_hall(&row.4);

    let current = me.beo.as_ref().and_then(|b| {
        let e = beos.iter().find(|e| e.0 == b.id)?;
        let s = score(&bside, &ev_side(e));
        let ehall = parse_hall(&e.5);
        let rows = vec![
            MatchRow {
                label: "Ngày".into(),
                banquet: row.0.format("%d/%m").to_string(),
                beo: e.1.format("%d/%m").to_string(),
                points: if s.date_ok { "✓".into() } else { "✗".into() },
                full: s.date_ok,
            },
            MatchRow {
                label: format!("Giờ ({})", super::matching::W_TIME),
                banquet: hhmm(row.2),
                beo: ev_start(e).map(hhmm).unwrap_or_else(|| "—".into()),
                points: format!("{}/{}", s.time, super::matching::W_TIME),
                full: s.time == super::matching::W_TIME,
            },
            MatchRow {
                label: format!("Sảnh ({})", super::matching::W_HALL),
                banquet: bhall.label.clone(),
                beo: ehall.label,
                points: format!("{}/{}", s.hall, super::matching::W_HALL),
                full: s.hall == super::matching::W_HALL,
            },
            MatchRow {
                label: format!("Tên ({})", super::matching::W_NAME),
                banquet: row.3.clone(),
                beo: e.4.clone(),
                points: format!("{}/{}", s.name, super::matching::W_NAME),
                full: s.name == super::matching::W_NAME,
            },
        ];
        Some(MatchCurrent { id: e.0, title: ev_title(e), total: s.total, manual: b.manual, rows })
    });

    let mut candidates: Vec<MatchCandidate> = beos
        .iter()
        .filter(|e| e.1 == date)
        .map(|e| {
            let taken_by = parties
                .iter()
                .find(|p| p.key != key && p.beo.as_ref().is_some_and(|b| b.id == e.0))
                .map(|p| p.planned_name.clone());
            MatchCandidate {
                id: e.0,
                title: ev_title(e),
                hall_label: parse_hall(&e.5).label,
                time: ev_time(e),
                score: score(&bside, &ev_side(e)).total,
                taken_by,
                current: me.beo.as_ref().is_some_and(|b| b.id == e.0),
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.score.cmp(&a.score).then(a.id.cmp(&b.id)));
    Ok(PartyMatchInfo { key, planned_name: row.3.clone(), current, candidates })
}

async fn upsert_link(key: &str, event_id: i64) -> Result<(), ServerFnError> {
    let writer = super::writer()?;
    let mut tx = writer.pool.begin().await.map_err(internal)?;
    // Một phiếu chỉ ghim cho một tiệc: bỏ ghim cũ của phiếu này và của tiệc này rồi ghim lại.
    sqlx::query("DELETE FROM banquet_event_links WHERE event_id = $1 OR banquet_key = $2")
        .bind(event_id)
        .bind(key)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    sqlx::query("INSERT INTO banquet_event_links (banquet_key, event_id) VALUES ($1, $2)")
        .bind(key)
        .bind(event_id)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)
}

pub async fn confirm_match(key: String) -> Result<(), ServerFnError> {
    let date = key_date(&key)?;
    let (bq, beos, links) = load_range(date, date).await?;
    let parties = build_parties(&bq, &beos, &links);
    let me = parties.iter().find(|p| p.key == key).ok_or_else(|| ServerFnError::new(GONE))?;
    let beo = me.beo.as_ref().ok_or_else(|| ServerFnError::new("Tiệc này chưa có phiếu để xác nhận."))?;
    upsert_link(&key, beo.id).await
}

pub async fn set_match(key: String, event_id: i64) -> Result<(), ServerFnError> {
    let date = key_date(&key)?;
    let (bq, _, _) = load_range(date, date).await?;
    if !bq.iter().any(|r| bq_key(r) == key) {
        return Err(ServerFnError::new(GONE));
    }
    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM events WHERE id = $1").bind(event_id).fetch_optional(&pool()).await.map_err(internal)?;
    if exists.is_none() {
        return Err(ServerFnError::new("Không tìm thấy phiếu BEO này."));
    }
    upsert_link(&key, event_id).await
}

pub async fn clear_match(key: String) -> Result<(), ServerFnError> {
    key_date(&key)?;
    let writer = super::writer()?;
    sqlx::query("DELETE FROM banquet_event_links WHERE banquet_key = $1").bind(&key).execute(&writer.pool).await.map_err(internal)?;
    Ok(())
}

pub async fn overview(year: Option<i32>, month: Option<u32>) -> Result<PartyMatchSummary, ServerFnError> {
    let m = party_month(year, month).await?;
    let total = m.parties.len() as i64;
    let unmatched = m.parties.into_iter().filter(|p| p.beo.is_none()).collect();
    Ok(PartyMatchSummary { year: m.month.year, month: m.month.month, total, unmatched })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn bq(day: u32, time: &str, start: i32, name: &str, hall: &str, guests: &str) -> BqRow {
        (d(day), time.into(), start, name.into(), hall.into(), guests.into())
    }

    fn ev(id: i64, day: u32, slot: i32, ty: &str, name: &str, loc: &str, start: Option<(u32, u32)>) -> EvRow {
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        (id, d(day), slot, ty.into(), name.into(), loc.into(), start.map(|(h, m)| t(h, m)), start.map(|(h, m)| t(h + 3, m)), String::new())
    }

    /// Bốn tiệc ngày 12/12 lấy từ ảnh của người dùng, một phiếu BEO.
    fn sample() -> (Vec<BqRow>, Vec<EvRow>) {
        let bqs = vec![
            bq(12, "18:00 - 22:00", 1080, "Lễ thành hôn John Michael – Tất Kim Diệu", "NORA 1 (3 LINES)", "230"),
            bq(12, "11:00 - 14:00", 660, "Lễ thành hôn Nguyễn Hữu Tài & Nguyễn Thanh Xuân", "NORA 1,2 (6 LINES) - TẦNG 2", "570"),
            bq(12, "11:00 - 14:00", 660, "Lễ đính hôn Trần Anh David & Trương Thị Ngọc Thúy", "FELIX 3 (2 LINES)", "160"),
        ];
        let beos = vec![ev(1, 12, 11, "Happy Wedding", "Hữu Tài & Thanh Xuân", "NORA 1,2 (6 LINES)", Some((11, 0)))];
        (bqs, beos)
    }

    #[test]
    fn matched_party_shows_the_beo_name_and_unmatched_keeps_the_planned_name() {
        let (bqs, beos) = sample();
        let ps = build_parties(&bqs, &beos, &HashMap::new());
        let nora = ps.iter().find(|p| p.hall_label == "NORA 1,2").unwrap();
        assert_eq!(nora.name, "Happy Wedding · Hữu Tài & Thanh Xuân");
        assert_eq!(nora.planned_name, "Lễ thành hôn Nguyễn Hữu Tài & Nguyễn Thanh Xuân");
        assert_eq!(nora.beo.as_ref().map(|b| (b.id, b.score, b.manual)), Some((1, 100, false)));
        assert_eq!((nora.hall_detail.as_str(), nora.guests), ("6 LINES · TẦNG 2", 570));
        let felix = ps.iter().find(|p| p.hall_label == "FELIX 3").unwrap();
        assert!(felix.beo.is_none());
        assert_eq!(felix.name, felix.planned_name);
        let john = ps.iter().find(|p| p.hall_label == "NORA 1").unwrap();
        assert!(john.beo.is_none());
    }

    #[test]
    fn parties_are_sorted_by_slot_then_felix_before_nora() {
        let (bqs, beos) = sample();
        let ps = build_parties(&bqs, &beos, &HashMap::new());
        let order: Vec<_> = ps.iter().map(|p| (p.morning, p.hall_label.as_str())).collect();
        assert_eq!(order, [(true, "FELIX 3"), (true, "NORA 1,2"), (false, "NORA 1")]);
        assert_eq!(ps[0].time_text, "11:00 – 14:00");
    }

    #[test]
    fn a_new_beo_with_changed_details_still_replaces_via_same_id() {
        // Phiếu mới (cùng id vì cùng số hợp đồng) đổi tên: Lịch Tháng lấy tên mới ngay.
        let (bqs, mut beos) = sample();
        beos[0].4 = "Hữu Tài & Thanh Xuân (đã chốt)".into();
        let ps = build_parties(&bqs, &beos, &HashMap::new());
        let nora = ps.iter().find(|p| p.hall_label == "NORA 1,2").unwrap();
        assert_eq!(nora.name, "Happy Wedding · Hữu Tài & Thanh Xuân (đã chốt)");
    }

    #[test]
    fn manual_link_attaches_a_beo_below_the_threshold() {
        let (bqs, beos) = sample();
        let key = bq_key(&bqs[2]); // FELIX 3: tự động không khớp
        let mut links = HashMap::new();
        links.insert(key, 1i64);
        let ps = build_parties(&bqs, &beos, &links);
        let felix = ps.iter().find(|p| p.hall_label == "FELIX 3").unwrap();
        let b = felix.beo.as_ref().unwrap();
        assert!(b.manual && b.score <= 80);
        // Phiếu đã ghim cho tiệc FELIX 3 nên tiệc NORA 1,2 không còn phiếu.
        assert!(ps.iter().find(|p| p.hall_label == "NORA 1,2").unwrap().beo.is_none());
    }

    #[test]
    fn week_days_keep_days_with_beo_and_today_and_sort_felix_first() {
        let today = d(13);
        let monday = d(7);
        let rows = vec![
            ev(1, 12, 11, "Happy Wedding", "Hữu Tài & Thanh Xuân", "NORA 1,2 (6 LINES)", Some((11, 0))),
            ev(2, 12, 18, "Wedding", "Thái Hoàng Anh Nhật", "FELIX 3 (3 LINES)", Some((18, 0))),
            ev(3, 12, 18, "Wedding", "Kim Khánh", "NORA 1 (3 LINES)", Some((18, 0))),
        ];
        let (days, total) = build_week_days(today, monday, &rows, &HashMap::new());
        assert_eq!(total, 3);
        let labels: Vec<_> = days.iter().map(|x| (x.label.as_str(), x.display.as_str(), x.is_today)).collect();
        assert_eq!(labels, [("Thứ 7", "12/12", false), ("CN", "13/12", true)]);
        let ids: Vec<_> = days[0].cards.iter().map(|c| (c.id, c.morning, c.hall_label.as_str())).collect();
        assert_eq!(ids, [(1, true, "NORA 1,2"), (2, false, "FELIX 3"), (3, false, "NORA 1")]);
        assert!(days[1].cards.is_empty());
        assert_eq!(days[0].cards[0].title, "Happy Wedding · Hữu Tài & Thanh Xuân");
        assert_eq!(days[0].cards[0].time, "11:00–14:00");
    }

    #[test]
    fn key_date_reads_the_date_prefix() {
        assert_eq!(key_date("2026-12-12|660|NORA 1|X").unwrap(), d(12));
        assert!(key_date("xx").is_err());
        assert!(key_date("").is_err());
    }

    fn tiles_of(large: u32, small: u32) -> PartTiles {
        PartTiles { large, small, divisible: true, size: String::new() }
    }

    #[test]
    fn week_day_totals_sum_only_countable_events_and_cards_carry_skew() {
        let today = d(13);
        let monday = d(7);
        let rows = vec![
            ev(1, 12, 11, "Wedding", "A", "NORA 1,2 (6 LINES)", Some((11, 0))),
            ev(2, 12, 18, "Wedding", "B", "FELIX 3 (3 LINES)", Some((18, 0))),
            ev(3, 12, 18, "Wedding", "C", "NORA 1 (3 LINES)", Some((18, 0))),
            ev(4, 12, 18, "Wedding", "D", "NORA 2 (3 LINES)", Some((18, 0))),
        ];
        let mk = |stage: Option<PartTiles>, catwalk: Option<PartTiles>, skew: bool| StageInfo {
            skew: skew.then_some(beo_parser::Skew::Right),
            tiles: StageTiles { stage, catwalk },
            ..Default::default()
        };
        let mut infos = HashMap::new();
        infos.insert(1, mk(Some(tiles_of(7, 1)), Some(tiles_of(2, 0)), true));
        infos.insert(2, mk(Some(tiles_of(9, 0)), None, false));
        // không chia hết cho 1,2 m: không cộng
        infos.insert(3, mk(Some(PartTiles { large: 0, small: 0, divisible: false, size: "5 × 3 m".into() }), None, false));
        // phiếu 4 không có thông tin sân khấu
        let (days, _) = build_week_days(today, monday, &rows, &infos);
        let t = days[0].totals.clone().unwrap();
        // phiếu 1 buổi sáng (7+1, catwalk 2); phiếu 2 buổi chiều (9); phiếu 3 không cộng; phiếu 4 không có số đo
        let (st, cw) = (t.stage.unwrap(), t.catwalk.unwrap());
        assert_eq!((st.large, st.small), ([7, 9], [1, 0]));
        assert_eq!((cw.large, cw.small), ([2, 0], [0, 0]));
        let skews: Vec<_> = days[0].cards.iter().map(|c| (c.id, c.skew.as_deref())).collect();
        assert_eq!(skews, [(1, Some("right")), (2, None), (3, None), (4, None)]);
        // ngày hôm nay không có phiếu: không có dòng tổng
        assert!(days[1].totals.is_none());
    }

    #[test]
    fn day_with_only_catwalk_has_no_stage_total() {
        let c = BeoCard {
            id: 1,
            time: String::new(),
            title: String::new(),
            hall_label: String::new(),
            hall_detail: String::new(),
            morning: true,
            skew: None,
            tiles: StageTiles { stage: None, catwalk: Some(tiles_of(2, 0)) },
        };
        let t = day_totals(&[c]).unwrap();
        assert!(t.stage.is_none());
        assert_eq!(t.catwalk.unwrap().large, [2, 0]);
    }

    // ---- PostgreSQL thật, chỉ chạy khi có TEST_DATABASE_URL (schema riêng `t_next_party`). Dữ liệu giả.
    #[tokio::test]
    async fn next_party_is_the_nearest_day_after_today_in_any_month() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("bỏ qua: không có TEST_DATABASE_URL");
            return;
        };
        let admin = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA IF EXISTS t_next_party CASCADE; CREATE SCHEMA t_next_party").execute(&admin).await.unwrap();
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .after_connect(|c, _| {
                Box::pin(async move {
                    sqlx::query("SET search_path TO t_next_party").execute(&mut *c).await?;
                    Ok(())
                })
            })
            .connect(&url)
            .await
            .unwrap();
        sqlx::raw_sql(include_str!("../../../migrations/0008_event_visual.sql")).execute(&pool).await.unwrap();

        let today = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(next_party_after(&pool, today).await.unwrap(), None); // empty table
        let add = |d: NaiveDate| sqlx::query("INSERT INTO banquet_events (event_date, event_name) VALUES ($1, 'Tiệc thử')").bind(d);
        add(today - Duration::days(2)).execute(&pool).await.unwrap();
        add(today).execute(&pool).await.unwrap(); // today itself is not "next"
        assert_eq!(next_party_after(&pool, today).await.unwrap(), None); // only past + today
        add(today + Duration::days(40)).execute(&pool).await.unwrap(); // next month
        assert_eq!(next_party_after(&pool, today).await.unwrap(), Some(today + Duration::days(40)));
        add(today + Duration::days(5)).execute(&pool).await.unwrap();
        assert_eq!(next_party_after(&pool, today).await.unwrap(), Some(today + Duration::days(5)));

        drop(pool);
        sqlx::raw_sql("DROP SCHEMA t_next_party CASCADE").execute(&admin).await.unwrap();
    }
}
