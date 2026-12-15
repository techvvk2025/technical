//! Calendar day as plain numbers (no `chrono`), so it works on both the server and in the browser (WASM).
//! Parsing/formatting of `dd/mm/yyyy` (what people type) and `yyyy-mm-dd` (what forms send).

use serde::{Deserialize, Serialize};

/// Supported year span for typed dates.
const DAY_YEAR_MIN: i32 = 1900;
const DAY_YEAR_MAX: i32 = 2100;

/// A calendar day. Field order = chronological order, so the derived `Ord` sorts by date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

pub fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Days in a month; 0 when `month` is not 1..=12.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

impl Day {
    /// `None` when the date does not exist or the year is outside 1900..=2100.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Day> {
        if !(DAY_YEAR_MIN..=DAY_YEAR_MAX).contains(&year) {
            return None;
        }
        if day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Day { year, month, day })
    }

    /// "05/03/2026"
    pub fn dmy(&self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }

    /// "2026-03-05"
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(feature = "ssr")]
impl From<chrono::NaiveDate> for Day {
    fn from(d: chrono::NaiveDate) -> Self {
        use chrono::Datelike;
        Day { year: d.year(), month: d.month(), day: d.day() }
    }
}

#[cfg(feature = "ssr")]
impl Day {
    pub fn to_naive(&self) -> Option<chrono::NaiveDate> {
        chrono::NaiveDate::from_ymd_opt(self.year, self.month, self.day)
    }
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Reads what a person types: `05/03/2026`, `5/3/2026`, `5-3-2026`, `5.3.2026` or `05032026`.
/// The year must have exactly 4 digits. Never panics, whatever the input.
pub fn parse_dmy(s: &str) -> Option<Day> {
    let s = s.trim();
    if s.len() == 8 && all_digits(s) {
        // ASCII digits only (checked above), so byte slicing is safe.
        return Day::new(s[4..8].parse().ok()?, s[2..4].parse().ok()?, s[0..2].parse().ok()?);
    }
    let sep = ['/', '-', '.'].into_iter().find(|c| s.contains(*c))?;
    let parts: Vec<&str> = s.split(sep).collect();
    if parts.len() != 3 {
        return None;
    }
    let (d, m, y) = (parts[0], parts[1], parts[2]);
    if !(all_digits(d) && all_digits(m) && all_digits(y)) || d.len() > 2 || m.len() > 2 || y.len() != 4 {
        return None;
    }
    Day::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
}

/// Strict `yyyy-mm-dd` (the value of `<input type="date">`).
pub fn parse_iso(s: &str) -> Option<Day> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    let (y, m, d) = (parts[0], parts[1], parts[2]);
    if !(all_digits(y) && all_digits(m) && all_digits(d)) || y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    Day::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Day {
        Day { year: y, month: m, day }
    }

    #[test]
    fn leap_years_and_month_lengths() {
        assert!(is_leap(2024) && is_leap(2000) && !is_leap(2026) && !is_leap(2100) && !is_leap(1900));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
        for m in [1, 3, 5, 7, 8, 10, 12] {
            assert_eq!(days_in_month(2026, m), 31);
        }
        for m in [4, 6, 9, 11] {
            assert_eq!(days_in_month(2026, m), 30);
        }
        assert_eq!(days_in_month(2026, 0), 0);
        assert_eq!(days_in_month(2026, 13), 0);
    }

    #[test]
    fn parse_dmy_accepts_common_forms() {
        let want = Some(d(2026, 3, 5));
        for s in ["05/03/2026", "5/3/2026", "5-3-2026", "5.3.2026", "05032026", "  05/03/2026 ", " 5/3/2026"] {
            assert_eq!(parse_dmy(s), want, "{s}");
        }
        assert_eq!(parse_dmy("29/02/2024"), Some(d(2024, 2, 29)));
        assert_eq!(parse_dmy("29/02/2000"), Some(d(2000, 2, 29)));
    }

    #[test]
    fn parse_dmy_rejects_bad_input() {
        for s in [
            "31/04/2026", "29/02/2026", "30/02/2024", "00/01/2026", "1/13/2026", "5/3/26", "abc", "", "/", "//",
            "5//3/2026", "05/03/20266", "0503202", "29/02/1900", "01/01/1899", "01/01/2101", "1/1/2026/1",
            "５/３/２０２６", "05/03/2026x", "-5/3/2026", "+5/3/2026", "5 /3/2026", "05032026 7",
        ] {
            assert_eq!(parse_dmy(s), None, "{s:?}");
        }
    }

    #[test]
    fn formats_and_round_trips() {
        assert_eq!(d(2026, 3, 5).dmy(), "05/03/2026");
        assert_eq!(d(2026, 3, 5).iso(), "2026-03-05");
        for day in [d(1900, 1, 1), d(2024, 2, 29), d(2100, 12, 31)] {
            assert_eq!(parse_iso(&day.iso()), Some(day));
            assert_eq!(parse_dmy(&day.dmy()), Some(day));
        }
        assert_eq!(parse_iso("2026-3-5"), None);
        assert_eq!(parse_iso("2026-02-30"), None);
        assert_eq!(parse_iso(""), None);
        assert_eq!(parse_iso("05/03/2026"), None);
    }

    #[test]
    fn ordering_is_chronological() {
        assert!(d(2025, 12, 31) < d(2026, 1, 1));
        assert!(d(2026, 1, 31) < d(2026, 2, 1));
    }
}
