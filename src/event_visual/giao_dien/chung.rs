//! Hàm/hằng dùng chung giữa các thẻ Lịch tiệc (Lịch tháng, Khớp BEO, Lịch tuần, Chi tiết tiệc, Xem PDF).

/// Giữ lại các tham số nơi đi (`from`, `y`, `m`, `d`, `w`) khi sang trang xem BEO/layout: "?from=week&y=2026&w=50".
pub(super) fn carry_query(q: &leptos_router::params::ParamsMap) -> String {
    let mut parts = Vec::new();
    for k in ["from", "y", "m", "d", "w"] {
        if let Some(v) = q.get(k) {
            if v.chars().all(|c| c.is_ascii_alphanumeric()) && !v.is_empty() {
                parts.push(format!("{k}={v}"));
            }
        }
    }
    if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) }
}

pub(super) fn thousands(n: i64) -> String {
    crate::components::format::fmt_int(n)
}

/// Màu nhãn sảnh: Nora màu tím, còn lại (Felix và sảnh khác) màu xanh.
pub(super) fn hall_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "lt-hall n"
    } else {
        "lt-hall"
    }
}

/// Dòng đỏ dưới tên sảnh khi BEO ghi sân khấu lệch.
pub(super) const SKEW_LINE: &str = "Sân khấu lệch, kiểm tra kỹ beo và layout.";

/// Hall badge classes for the monthly calendar (Tailwind tokens): NORA purple, FELIX and any other hall green-blue.
pub(super) fn hall_badge_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "inline-flex h-[1.375rem] items-center rounded-md bg-ui-hall-nora-bg px-2 text-xs font-bold text-ui-hall-nora-ink"
    } else {
        "inline-flex h-[1.375rem] items-center rounded-md bg-ui-hall-felix-bg px-2 text-xs font-bold text-ui-hall-felix-ink"
    }
}

/// "Thứ 2" ... "Thứ 7", "CN" for a Monday-first index (0 = Monday); wraps around.
pub(super) fn weekday_vi(idx: usize) -> &'static str {
    ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"][idx % 7]
}

/// Day selected when the monthly page opens (lich-tiec.md "Ngày được chọn khi mở trang", chốt 15/12/2026).
/// `today_in_month` is `Some(day)` when the month on screen is the current month; `want` is `?d=` (coming back from
/// the detail page); `party_days` are the days of the month that have a party, ascending. Returns 0 = nothing selected.
pub(super) fn initial_day(today_in_month: Option<u32>, want: Option<u32>, party_days: &[u32]) -> u32 {
    if let Some(d) = want.filter(|d| party_days.contains(d)) {
        return d;
    }
    if let Some(t) = today_in_month {
        return t; // current month: always today, even when it has no party
    }
    party_days.first().copied().unwrap_or(0) // other months: first day that has a party
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_day_follows_the_agreed_rules() {
        let days = [14, 18];
        assert_eq!(initial_day(Some(14), None, &days), 14); // today has parties
        assert_eq!(initial_day(Some(15), None, &days), 15); // today empty: still today, never a past day
        assert_eq!(initial_day(Some(15), Some(18), &days), 18); // coming back from detail
        assert_eq!(initial_day(None, None, &[3, 9]), 3); // other month: first party day
        assert_eq!(initial_day(None, None, &[]), 0); // other month without parties: nothing selected
        assert_eq!(initial_day(Some(15), Some(20), &days), 15); // ?d= without a party is ignored
        assert_eq!(initial_day(None, Some(9), &[3, 9]), 9);
    }

    #[test]
    fn weekday_labels() {
        assert_eq!((weekday_vi(0), weekday_vi(1), weekday_vi(6), weekday_vi(7)), ("Thứ 2", "Thứ 3", "CN", "Thứ 2"));
    }

    #[test]
    fn hall_badge_color_by_hall() {
        assert!(hall_badge_class("NORA 1,2").contains("hall-nora"));
        assert!(hall_badge_class("FELIX 3").contains("hall-felix"));
        assert!(hall_badge_class("Sảnh khác").contains("hall-felix"));
    }
}
