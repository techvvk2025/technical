//! Ghép tiệc Banquet (Google Sheet, tên "dự kiến") với phiếu BEO (mail, tên "chính thức").
//!
//! Hai bảng không có khóa chung nên ghép theo điểm khớp (tối đa 100):
//! - Ngày: bắt buộc trùng, khác ngày thì điểm 0.
//! - Giờ bắt đầu 20: trùng giờ 20, lệch tối đa 30 phút 10.
//! - Sảnh 30: cùng nhóm (FELIX/NORA) và cùng số sảnh; sảnh khác nhóm thì so nguyên văn đã bỏ dấu.
//! - Tên người 50: tỉ lệ các từ của tên NGẮN HƠN có mặt trong tên dài hơn (đã bỏ dấu, bỏ chữ "Lễ thành hôn"...).
//!
//! Chỉ khi điểm CAO HƠN `THRESHOLD` (trên 80) mới coi là khớp. Admin có thể ghim thủ công một cặp,
//! cặp ghim thủ công không cần đạt ngưỡng. Một phiếu chỉ ghép với một tiệc.
//!
//! Mọi hàm ở đây là hàm thuần (không đụng database) để kiểm thử.

use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Phải LỚN HƠN mức này mới được coi là khớp ("trên 80%").
pub const THRESHOLD: u32 = 80;
pub const W_TIME: u32 = 20;
pub const W_HALL: u32 = 30;
pub const W_NAME: u32 = 50;

/// Viết hoa, bỏ dấu tiếng Việt, ký tự không phải chữ/số thành khoảng trắng, gộp khoảng trắng.
pub fn fold(s: &str) -> String {
    let stripped: String = s
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c == 'đ' || c == 'Đ' { 'D' } else { c })
        .collect();
    stripped
        .to_uppercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------- Sảnh

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HallGroup {
    Felix,
    Nora,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hall {
    pub group: HallGroup,
    /// Số sảnh trong tên, đã sắp xếp: "NORA 1,2" -> [1, 2]
    pub numbers: Vec<u32>,
    /// Phần tên sảnh để hiển thị, ví dụ "NORA 1,2", "FELIX 3", "FOYER FELIX 3".
    pub label: String,
    /// Phần còn lại ("6 LINES · TẦNG 2").
    pub detail: String,
    norm: String,
}

/// Tách tên sảnh thô: "NORA 1,2 (6 LINES) - TẦNG 2" -> nhãn "NORA 1,2", chi tiết "6 LINES · TẦNG 2".
pub fn parse_hall(raw: &str) -> Hall {
    let raw: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut = [raw.find('('), raw.find(" - "), raw.find(" – ")].into_iter().flatten().min().unwrap_or(raw.len());
    let label = raw[..cut].trim().to_uppercase();
    let detail = raw[cut..]
        .replace(['(', ')'], " ")
        .replace(" – ", " - ")
        .split(" - ")
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let folded = fold(&label);
    let group = if folded.contains("FELIX") {
        HallGroup::Felix
    } else if folded.contains("NORA") {
        HallGroup::Nora
    } else {
        HallGroup::Other
    };
    let mut numbers: Vec<u32> = Vec::new();
    let mut run = String::new();
    for c in label.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            run.push(c);
        } else if !run.is_empty() {
            if let Ok(n) = run.parse() {
                numbers.push(n);
            }
            run.clear();
        }
    }
    numbers.sort_unstable();
    numbers.dedup();
    Hall { group, numbers, label, detail, norm: folded }
}

/// Thứ tự hiển thị: Felix trước, Nora sau, sảnh khác cuối cùng; trong cùng nhóm theo số sảnh.
pub fn hall_order(h: &Hall) -> (HallGroup, Vec<u32>) {
    (h.group, h.numbers.clone())
}

fn hall_points(a: &Hall, b: &Hall) -> u32 {
    if a.label.is_empty() || b.label.is_empty() {
        return 0;
    }
    let same = if a.group == HallGroup::Other || b.group == HallGroup::Other {
        a.group == b.group && a.norm == b.norm
    } else {
        a.group == b.group && a.numbers == b.numbers
    };
    if same {
        W_HALL
    } else {
        0
    }
}

// ---------------------------------------------------------------- Tên

/// Các cụm chỉ loại tiệc (không phải tên người), bỏ trước khi so tên. Cụm dài đứng trước.
const STOP_PHRASES: &[&str] = &[
    "LE THANH HON",
    "LE DINH HON",
    "LE VU QUY",
    "LE DAM HOI",
    "LE AN HOI",
    "LE CUOI",
    "TIEC CUOI",
    "WEDDING PARTY",
    "HAPPY WEDDING",
    "WEDDING",
    "ENGAGEMENT",
];

/// Các từ trong tên người (đã bỏ dấu, bỏ cụm loại tiệc, không trùng lặp).
pub fn name_tokens(name: &str) -> Vec<String> {
    let mut s = format!(" {} ", fold(name));
    for p in STOP_PHRASES {
        let pat = format!(" {p} ");
        while s.contains(&pat) {
            s = s.replace(&pat, " ");
        }
    }
    let mut out: Vec<String> = Vec::new();
    for t in s.split_whitespace() {
        if !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// Tỉ lệ từ của tên ngắn hơn có mặt trong tên dài hơn (0..=1). Một bên không có từ nào thì 0.
pub fn name_ratio(a: &str, b: &str) -> f64 {
    let (ta, tb) = (name_tokens(a), name_tokens(b));
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let (short, long) = if ta.len() <= tb.len() { (&ta, &tb) } else { (&tb, &ta) };
    let hit = short.iter().filter(|t| long.contains(t)).count();
    hit as f64 / short.len() as f64
}

// ---------------------------------------------------------------- Điểm

/// Một bên của phép so (tiệc Banquet hoặc phiếu BEO).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    pub date: NaiveDate,
    /// Phút bắt đầu từ 0h; `None` nếu không biết.
    pub start: Option<i32>,
    pub hall: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub total: u32,
    pub date_ok: bool,
    pub time: u32,
    pub hall: u32,
    pub name: u32,
}

impl Score {
    pub fn is_match(&self) -> bool {
        self.total > THRESHOLD
    }
}

fn time_points(a: Option<i32>, b: Option<i32>) -> u32 {
    match (a, b) {
        (Some(a), Some(b)) => match (a - b).abs() {
            0 => W_TIME,
            1..=30 => W_TIME / 2,
            _ => 0,
        },
        _ => 0,
    }
}

pub fn score(a: &Side, b: &Side) -> Score {
    if a.date != b.date {
        return Score::default();
    }
    let time = time_points(a.start, b.start);
    let hall = hall_points(&parse_hall(&a.hall), &parse_hall(&b.hall));
    let name = (W_NAME as f64 * name_ratio(&a.name, &b.name)).round() as u32;
    Score { total: time + hall + name, date_ok: true, time, hall, name }
}

/// Khóa ổn định của một tiệc Banquet (phần lịch của một nguồn trong `banquet_events` bị xóa và nạp lại mỗi lần đồng bộ nguồn đó nên không dùng id).
/// Đổi ngày, giờ, sảnh hoặc tên trong sheet thì khóa đổi, cặp ghim thủ công cũ tự hết hiệu lực.
pub fn banquet_key(date: NaiveDate, start_minutes: i32, hall: &str, name: &str) -> String {
    format!("{date}|{start_minutes}|{}|{}", fold(hall), fold(name))
}

// ---------------------------------------------------------------- Ghép cặp

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assigned {
    pub event_id: i64,
    pub score: Score,
    /// Ghim thủ công bởi quản trị viên.
    pub manual: bool,
}

/// Ghép từng tiệc Banquet với tối đa một phiếu, mỗi phiếu tối đa một tiệc.
/// `manual`: (chỉ số tiệc trong `banquets`) -> id phiếu được ghim. Cặp ghim đi trước và không cần đạt ngưỡng;
/// phần còn lại ghép theo điểm cao nhất trước, chỉ nhận điểm trên ngưỡng.
pub fn assign(banquets: &[Side], beos: &[(i64, Side)], manual: &HashMap<usize, i64>) -> Vec<Option<Assigned>> {
    let mut out: Vec<Option<Assigned>> = vec![None; banquets.len()];
    let mut used: HashSet<i64> = HashSet::new();
    let mut order: Vec<_> = manual.iter().collect();
    order.sort();
    for (&bi, &eid) in order {
        if bi >= banquets.len() || used.contains(&eid) {
            continue;
        }
        if let Some((_, side)) = beos.iter().find(|(id, _)| *id == eid) {
            out[bi] = Some(Assigned { event_id: eid, score: score(&banquets[bi], side), manual: true });
            used.insert(eid);
        }
    }
    // (điểm, chênh lệch số từ trong tên, chỉ số tiệc, id phiếu, điểm chi tiết)
    let mut pairs: Vec<(u32, usize, usize, i64, Score)> = Vec::new();
    for (bi, b) in banquets.iter().enumerate() {
        if out[bi].is_some() {
            continue;
        }
        for (eid, e) in beos {
            if used.contains(eid) {
                continue;
            }
            let s = score(b, e);
            if s.is_match() {
                let diff = name_tokens(&b.name).len().abs_diff(name_tokens(&e.name).len());
                pairs.push((s.total, diff, bi, *eid, s));
            }
        }
    }
    // Điểm cao nhất trước; bằng điểm thì tên có số từ gần nhau hơn (gần như giống hệt) trước; rồi theo thứ tự tiệc.
    pairs.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)).then(x.3.cmp(&y.3)));
    for (_, _, bi, eid, s) in pairs {
        if out[bi].is_none() && !used.contains(&eid) {
            out[bi] = Some(Assigned { event_id: eid, score: s, manual: false });
            used.insert(eid);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn side(day: u32, start: Option<i32>, hall: &str, name: &str) -> Side {
        Side { date: d(day), start, hall: hall.into(), name: name.into() }
    }

    #[test]
    fn hall_label_and_detail_are_split() {
        let h = parse_hall("NORA 1,2 (6 LINES) - TẦNG 2");
        assert_eq!((h.label.as_str(), h.detail.as_str()), ("NORA 1,2", "6 LINES · TẦNG 2"));
        assert_eq!((h.group, h.numbers.clone()), (HallGroup::Nora, vec![1, 2]));
        let h = parse_hall("FELIX 3 - 2 LINES");
        assert_eq!((h.label.as_str(), h.detail.as_str()), ("FELIX 3", "2 LINES"));
        let h = parse_hall("  felix   1,2 (7 lines)  - tầng 1");
        assert_eq!((h.label.as_str(), h.detail.as_str()), ("FELIX 1,2", "7 LINES · TẦNG 1"));
        assert_eq!(h.numbers, vec![1, 2]);
    }

    #[test]
    fn foyer_and_grand_felix_belong_to_the_felix_group() {
        assert_eq!(parse_hall("FOYER FELIX 3").group, HallGroup::Felix);
        assert_eq!(parse_hall("GRAND FELIX").group, HallGroup::Felix);
        assert_eq!(parse_hall("Sảnh Rồng").group, HallGroup::Other);
        assert_eq!(parse_hall("").label, "");
    }

    #[test]
    fn hall_order_puts_felix_before_nora_before_other() {
        let mut v = vec![parse_hall("SẢNH RỒNG"), parse_hall("NORA 1"), parse_hall("FELIX 3"), parse_hall("FELIX 1,2")];
        v.sort_by_key(hall_order);
        let labels: Vec<_> = v.iter().map(|h| h.label.as_str()).collect();
        assert_eq!(labels, ["FELIX 1,2", "FELIX 3", "NORA 1", "SẢNH RỒNG"]);
    }

    #[test]
    fn fold_removes_vietnamese_accents() {
        assert_eq!(fold("Nguyễn Hữu Tài & Đặng"), "NGUYEN HUU TAI DANG");
    }

    #[test]
    fn name_tokens_drop_party_type_but_keep_thanh() {
        assert_eq!(
            name_tokens("Lễ thành hôn Nguyễn Hữu Tài & Nguyễn Thanh Xuân"),
            ["NGUYEN", "HUU", "TAI", "THANH", "XUAN"]
        );
        assert_eq!(name_tokens("Happy Wedding · Hữu Tài & Thanh Xuân"), ["HUU", "TAI", "THANH", "XUAN"]);
    }

    #[test]
    fn short_name_contained_in_long_name_scores_full() {
        assert_eq!(name_ratio("Lễ thành hôn Nguyễn Hữu Tài & Nguyễn Thanh Xuân", "Hữu Tài & Thanh Xuân"), 1.0);
        assert_eq!(name_ratio("Trần Anh David & Trương Thị Ngọc Thúy", "Hữu Tài & Thanh Xuân"), 0.0);
        assert_eq!(name_ratio("", "Hữu Tài"), 0.0);
    }

    #[test]
    fn same_party_scores_100_and_other_hall_does_not_match() {
        let beo = side(12, Some(660), "NORA 1,2 (6 LINES)", "Hữu Tài & Thanh Xuân");
        let a = side(12, Some(660), "NORA 1,2 (6 LINES) - TẦNG 2", "Lễ thành hôn Nguyễn Hữu Tài & Nguyễn Thanh Xuân");
        let s = score(&a, &beo);
        assert_eq!((s.total, s.time, s.hall, s.name), (100, 20, 30, 50));
        assert!(s.is_match());
        let b = side(12, Some(660), "FELIX 3 - 2 LINES", "Lễ đính hôn Trần Anh David & Trương Thị Ngọc Thúy");
        let s = score(&b, &beo);
        assert_eq!((s.total, s.hall, s.name), (20, 0, 0));
        assert!(!s.is_match());
    }

    #[test]
    fn threshold_is_strictly_above_80() {
        let s = |t| Score { total: t, ..Score::default() };
        assert!(!s(80).is_match());
        assert!(s(81).is_match());
    }

    #[test]
    fn different_date_never_matches() {
        let a = side(12, Some(660), "NORA 1", "A B");
        let b = side(13, Some(660), "NORA 1", "A B");
        assert_eq!(score(&a, &b), Score::default());
    }

    #[test]
    fn small_time_difference_gets_half_points() {
        let a = side(12, Some(660), "NORA 1", "Minh Anh");
        let b = side(12, Some(675), "NORA 1", "Minh Anh");
        let s = score(&a, &b);
        assert_eq!((s.time, s.total), (10, 90));
        let c = side(12, Some(720), "NORA 1", "Minh Anh");
        assert_eq!(score(&a, &c).time, 0);
    }

    #[test]
    fn same_hall_and_time_but_other_names_cannot_reach_threshold() {
        let a = side(12, Some(660), "NORA 1", "Minh Anh & Quang Huy");
        let b = side(12, Some(660), "NORA 1", "Thu Ha & Duc Anh");
        assert!(!score(&a, &b).is_match());
    }

    #[test]
    fn each_beo_is_used_once_and_closest_name_wins_a_tie() {
        let beos = vec![(7, side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân"))];
        // Cả hai tiệc đều đạt 100%, nhưng tên tiệc thứ hai gần với phiếu hơn nên nó được phiếu.
        let banquets = vec![
            side(12, Some(660), "NORA 1", "Hữu Tài"),
            side(12, Some(660), "NORA 1", "Nguyễn Hữu Tài & Nguyễn Thanh Xuân"),
        ];
        let r = assign(&banquets, &beos, &HashMap::new());
        assert_eq!(r[0], None);
        assert_eq!(r[1].map(|a| a.event_id), Some(7));
        // Tên giống hệt luôn thắng tên dài hơn.
        let banquets = vec![
            side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân Mai"),
            side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân"),
        ];
        let r = assign(&banquets, &beos, &HashMap::new());
        assert_eq!(r[0], None);
        assert_eq!(r[1].map(|a| a.score.total), Some(100));
    }

    #[test]
    fn manual_pin_beats_auto_and_ignores_threshold() {
        let beos = vec![
            (1, side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân")),
            (2, side(12, Some(1080), "FELIX 3", "Hoàng Nhật & Minh Anh")),
        ];
        let banquets = vec![side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân")];
        let mut manual = HashMap::new();
        manual.insert(0usize, 2i64);
        let r = assign(&banquets, &beos, &manual);
        let a = r[0].unwrap();
        assert_eq!((a.event_id, a.manual, a.score.is_match()), (2, true, false));
        // Phiếu 1 vẫn còn tự do cho tiệc khác.
        let banquets = vec![banquets[0].clone(), side(12, Some(660), "NORA 1", "Hữu Tài & Thanh Xuân")];
        let r = assign(&banquets, &beos, &manual);
        assert_eq!(r[1].map(|a| a.event_id), Some(1));
    }

    #[test]
    fn banquet_key_is_stable_across_spacing_and_accents_only() {
        let k1 = banquet_key(d(12), 660, "NORA 1,2 (6 LINES)", "Nguyễn Hữu Tài");
        let k2 = banquet_key(d(12), 660, " nora 1,2  (6 lines) ", "NGUYEN HUU TAI");
        assert_eq!(k1, k2);
        assert_ne!(k1, banquet_key(d(12), 660, "NORA 1,2 (6 LINES)", "Nguyễn Hữu Tài B"));
    }
}
