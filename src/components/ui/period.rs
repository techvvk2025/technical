//! Reporting period (month 1-12 or quarter 1-4, plus year) kept on the URL as `?ky=q4&nam=2026`.
//! Pure functions only (no `chrono`): shared by the server (resolving defaults) and the browser (select boxes).

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::day::{days_in_month, Day};

pub const YEAR_MIN: i32 = 2000;
pub const YEAR_MAX: i32 = 2100;

/// A month (1..=12) or a quarter (1..=4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ky {
    Month(u32),
    Quarter(u32),
}

impl Ky {
    /// `t1`..`t12`, `q1`..`q4` (ASCII case-insensitive). No leading zero, nothing else.
    pub fn parse(s: &str) -> Option<Ky> {
        let s = s.to_ascii_lowercase();
        let rest = s.get(1..)?;
        if rest.is_empty() || rest.starts_with('0') || !rest.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let n: u32 = rest.parse().ok()?;
        match s.as_bytes()[0] {
            b't' if (1..=12).contains(&n) => Some(Ky::Month(n)),
            b'q' if (1..=4).contains(&n) => Some(Ky::Quarter(n)),
            _ => None,
        }
    }

    /// URL value: "t12" / "q4".
    pub fn param(&self) -> String {
        match self {
            Ky::Month(m) => format!("t{m}"),
            Ky::Quarter(q) => format!("q{q}"),
        }
    }

    /// Display text: "Tháng 12" / "Quý 4".
    pub fn label(&self) -> String {
        match self {
            Ky::Month(m) => format!("Tháng {m}"),
            Ky::Quarter(q) => format!("Quý {q}"),
        }
    }

    /// Option order of the select box: 12 months, then 4 quarters.
    pub fn all() -> Vec<Ky> {
        (1..=12).map(Ky::Month).chain((1..=4).map(Ky::Quarter)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    pub ky: Ky,
    pub year: i32,
}

impl Period {
    /// First and last day (inclusive).
    pub fn range(&self) -> (Day, Day) {
        let months = self.months();
        let (first, last) = (*months.start(), *months.end());
        (
            Day { year: self.year, month: first, day: 1 },
            Day { year: self.year, month: last, day: days_in_month(self.year, last) },
        )
    }

    /// Kỳ có chứa ngày này không.
    pub fn contains(&self, d: Day) -> bool {
        d.year == self.year && self.months().contains(&d.month)
    }

    /// Months covered: one for a month, three for a quarter.
    pub fn months(&self) -> RangeInclusive<u32> {
        match self.ky {
            Ky::Month(m) => m..=m,
            Ky::Quarter(q) => (3 * q - 2)..=(3 * q),
        }
    }

    /// "Tháng 12/2026" / "Quý 4/2026".
    pub fn label(&self) -> String {
        format!("{}/{}", self.ky.label(), self.year)
    }
}

/// Period parameters as found on the URL; a missing or invalid value is `None` (no defaults yet).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeriodQuery {
    pub ky: Option<Ky>,
    pub nam: Option<i32>,
}

impl PeriodQuery {
    /// Giá trị thô trên địa chỉ trang; sai hoặc ngoài khoảng năm thì coi như không có.
    pub fn from_raw(ky: Option<&str>, nam: Option<i32>) -> Self {
        PeriodQuery { ky: ky.and_then(Ky::parse), nam: nam.filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y)) }
    }

    /// Accepts the search string with or without the leading `?`. The first occurrence of a key wins.
    pub fn from_search(search: &str) -> Self {
        let mut out = PeriodQuery::default();
        let (mut seen_ky, mut seen_nam) = (false, false);
        for pair in search.trim_start_matches('?').split('&') {
            let Some((k, v)) = pair.split_once('=') else { continue };
            match k {
                "ky" if !seen_ky => {
                    seen_ky = true;
                    out.ky = Ky::parse(v);
                }
                "nam" if !seen_nam => {
                    seen_nam = true;
                    out.nam = parse_year(v);
                }
                _ => {}
            }
        }
        out
    }

    /// Fills the gaps: missing `ky` = month of `today`, missing `nam` = year of `today`.
    pub fn resolve(&self, today: Day) -> Period {
        Period { ky: self.ky.unwrap_or(Ky::Month(today.month)), year: self.nam.unwrap_or(today.year) }
    }
}

fn parse_year(v: &str) -> Option<i32> {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    v.parse::<i32>().ok().filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y))
}

/// Search string (starting with `?`) with `ky`/`nam` replaced, every other pair kept in its order.
pub fn with_period(search: &str, p: Period) -> String {
    let mut parts: Vec<String> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter(|pair| {
            let key = pair.split_once('=').map_or(*pair, |(k, _)| k);
            key != "ky" && key != "nam"
        })
        .map(str::to_string)
        .collect();
    parts.push(format!("ky={}", p.ky.param()));
    parts.push(format!("nam={}", p.year));
    format!("?{}", parts.join("&"))
}

/// Years offered by the year select (spec T14): from the earliest year with data (never below 2000)
/// to next year; `current` is this year.
pub fn year_range(earliest: Option<i32>, current: i32) -> Vec<i32> {
    let lo = earliest.map_or(current, |e| e.min(current)).max(YEAR_MIN);
    let hi = current + 1;
    (lo..=hi).collect()
}

/// `years` plus `selected` (when valid and missing), ascending, no duplicates.
pub fn year_options(years: &[i32], selected: i32) -> Vec<i32> {
    let mut out = years.to_vec();
    if (YEAR_MIN..=YEAR_MAX).contains(&selected) {
        out.push(selected);
    }
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Day {
        Day { year: y, month: m, day }
    }
    fn month(m: u32, y: i32) -> Period {
        Period { ky: Ky::Month(m), year: y }
    }
    fn quarter(q: u32, y: i32) -> Period {
        Period { ky: Ky::Quarter(q), year: y }
    }

    #[test]
    fn month_range_covers_every_month_and_leap_february() {
        for (y, last) in [(2024, 29), (2026, 28), (2000, 29), (2100, 28), (1900, 28)] {
            assert_eq!(month(2, y).range(), (d(y, 2, 1), d(y, 2, last)), "{y}");
        }
        for m in [1, 3, 5, 7, 8, 10, 12] {
            assert_eq!(month(m, 2026).range().1.day, 31);
        }
        for m in [4, 6, 9, 11] {
            assert_eq!(month(m, 2026).range().1.day, 30);
        }
    }

    #[test]
    fn quarter_range_months_and_labels() {
        for y in [2024, 2026] {
            assert_eq!(quarter(1, y).range(), (d(y, 1, 1), d(y, 3, 31)));
            assert_eq!(quarter(2, y).range(), (d(y, 4, 1), d(y, 6, 30)));
            assert_eq!(quarter(3, y).range(), (d(y, 7, 1), d(y, 9, 30)));
            assert_eq!(quarter(4, y).range(), (d(y, 10, 1), d(y, 12, 31)));
        }
        assert_eq!(quarter(4, 2026).months(), 10..=12);
        assert_eq!(quarter(1, 2026).months(), 1..=3);
        assert_eq!(month(12, 2026).months(), 12..=12);
        assert_eq!(quarter(4, 2026).label(), "Quý 4/2026");
        assert_eq!(month(12, 2026).label(), "Tháng 12/2026");
        assert_eq!(Ky::Month(12).label(), "Tháng 12");
        assert_eq!(Ky::Quarter(4).label(), "Quý 4");
    }

    #[test]
    fn ky_parse_accepts_and_rejects() {
        assert_eq!(Ky::parse("t1"), Some(Ky::Month(1)));
        assert_eq!(Ky::parse("T12"), Some(Ky::Month(12)));
        assert_eq!(Ky::parse("q4"), Some(Ky::Quarter(4)));
        assert_eq!(Ky::parse("Q1"), Some(Ky::Quarter(1)));
        for s in ["t0", "t13", "q0", "q5", "t01", "x", "", "t", "q", "t1x", "５", "t１", "é", "t-1", "t+1"] {
            assert_eq!(Ky::parse(s), None, "{s:?}");
        }
        for k in Ky::all() {
            assert_eq!(Ky::parse(&k.param()), Some(k));
        }
        assert_eq!(Ky::all().len(), 16);
    }

    #[test]
    fn from_search_reads_and_ignores_bad_values() {
        let q = PeriodQuery::from_search("?ky=q4&nam=2025");
        assert_eq!((q.ky, q.nam), (Some(Ky::Quarter(4)), Some(2025)));
        assert_eq!(PeriodQuery::from_search("ky=t2"), PeriodQuery { ky: Some(Ky::Month(2)), nam: None });
        for s in ["?nam=abc&ky=t13", "?nam=1999", "?nam=2101", "?nam=20%2026", "?nam=20 26", "", "?", "?&&=", "?nam=-2026", "?nam=+2026"] {
            assert_eq!(PeriodQuery::from_search(s), PeriodQuery::default(), "{s:?}");
        }
        // first occurrence wins, even when it is invalid
        assert_eq!(PeriodQuery::from_search("?ky=q1&ky=t5").ky, Some(Ky::Quarter(1)));
        assert_eq!(PeriodQuery::from_search("?ky=x&ky=t5").ky, None);
        assert_eq!(PeriodQuery::from_search("?nam=2000").nam, Some(2000));
        assert_eq!(PeriodQuery::from_search("?nam=2100").nam, Some(2100));
    }

    #[test]
    fn resolve_fills_defaults_from_today() {
        let today = d(2026, 12, 15);
        assert_eq!(PeriodQuery::default().resolve(today), month(12, 2026));
        assert_eq!(PeriodQuery::from_search("?ky=q4&nam=2025").resolve(today), quarter(4, 2025));
        assert_eq!(PeriodQuery::from_search("?ky=t2").resolve(today), month(2, 2026));
        assert_eq!(PeriodQuery::from_search("?nam=2024").resolve(today), month(12, 2024));
    }

    #[test]
    fn with_period_keeps_other_pairs() {
        let p = quarter(4, 2026);
        assert_eq!(with_period("", p), "?ky=q4&nam=2026");
        assert_eq!(with_period("?", p), "?ky=q4&nam=2026");
        assert_eq!(with_period("?tab=x&ky=t1&foo=1", p), "?tab=x&foo=1&ky=q4&nam=2026");
        assert_eq!(with_period("?ky=t1&nam=2020&ky=q2", p), "?ky=q4&nam=2026");
        assert_eq!(with_period("?a&b=2", p), "?a&b=2&ky=q4&nam=2026");
        assert_eq!(with_period("?foo=1", p), "?foo=1&ky=q4&nam=2026");
    }

    #[test]
    fn year_range_and_options() {
        assert_eq!(year_range(Some(2023), 2026), vec![2023, 2024, 2025, 2026, 2027]);
        assert_eq!(year_range(None, 2026), vec![2026, 2027]);
        assert_eq!(year_range(Some(2027), 2026), vec![2026, 2027]);
        assert_eq!(year_range(Some(1995), 2026), (2000..=2027).collect::<Vec<_>>());
        let base = [2025, 2026, 2027];
        assert_eq!(year_options(&base, 2010), vec![2010, 2025, 2026, 2027]);
        assert_eq!(year_options(&base, 2026), vec![2025, 2026, 2027]);
        assert_eq!(year_options(&base, 1990), vec![2025, 2026, 2027]);
    }
}
