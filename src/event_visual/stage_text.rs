//! Chữ hiển thị cho sân khấu và số tấm (dùng chung cho server và giao diện): số kiểu Việt Nam (dấu phẩy thập phân),
//! câu "7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m", dòng tổng... Chỉ là hàm thuần để dễ kiểm thử.

use super::api::{DayTotals, PartTiles};

/// 7.2 -> "7,2"; 6.0 -> "6"; 0.15 -> "0,15".
pub fn meters(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// "6 × 3,6 m" (chỉ server dùng)
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
pub fn size_text(width: f64, length: f64) -> String {
    format!("{} × {} m", meters(width), meters(length))
}

pub const NOT_DIVISIBLE: &str = "không chia hết cho 1,2 m, chưa tính được số tấm";

/// Phiếu chi tiết (chỉ server dựng): "7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m" (phần bằng 0 bỏ đi).
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
pub fn detail_phrase(t: &PartTiles) -> String {
    if !t.divisible {
        return NOT_DIVISIBLE.to_string();
    }
    let mut parts = Vec::new();
    if t.large > 0 {
        parts.push(format!("{} tấm 1,2m x 2,4m", t.large));
    }
    if t.small > 0 {
        parts.push(format!("{} tấm 1,2m x 1,2m", t.small));
    }
    parts.join(", ")
}

/// "1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm" (đủ cả phần bằng 0).
pub fn total_phrase(large: u32, small: u32) -> String {
    format!("1,2×2,4 = {large} tấm · 1,2×1,2 = {small} tấm")
}

/// Dòng dưới thẻ tiệc: "Sân khấu: 1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm · Catwalk: 1,2×2,4 = 2 tấm · 1,2×1,2 = 0 tấm".
/// Không có phần nào thì trả `None` (thẻ không có dòng này).
pub fn card_line(stage: Option<&PartTiles>, catwalk: Option<&PartTiles>) -> Option<String> {
    let one = |label: &str, t: &PartTiles| {
        if t.divisible {
            format!("{label}: {}", total_phrase(t.large, t.small))
        } else {
            format!("{label}: {NOT_DIVISIBLE}")
        }
    };
    let parts: Vec<String> =
        [stage.map(|t| one("Sân khấu", t)), catwalk.map(|t| one("Catwalk", t))].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Dòng tổng của ô ngày: ("Tổng sân khấu", ...) và ("Tổng catwalk", ...); phần không có tiệc nào thì bỏ.
pub fn day_total_lines(t: &DayTotals) -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    if t.has_stage {
        v.push(("Tổng sân khấu:", total_phrase(t.stage_large, t.stage_small)));
    }
    if t.has_catwalk {
        v.push(("Tổng catwalk:", total_phrase(t.catwalk_large, t.catwalk_small)));
    }
    v
}

/// Trang mô phỏng: "7 tấm 1,2×2,4 + 1 tấm 1,2×1,2" và dòng kiểm "(7×2,88 + 1,44 = 21,6 m²)".
pub fn stage_caption(t: &PartTiles) -> (String, String) {
    if !t.divisible {
        return (NOT_DIVISIBLE.to_string(), String::new());
    }
    let mut parts = Vec::new();
    let mut calc = Vec::new();
    if t.large > 0 {
        parts.push(format!("{} tấm 1,2×2,4", t.large));
        calc.push(if t.large == 1 { "2,88".to_string() } else { format!("{}×2,88", t.large) });
    }
    if t.small > 0 {
        parts.push(format!("{} tấm 1,2×1,2", t.small));
        calc.push(if t.small == 1 { "1,44".to_string() } else { format!("{}×1,44", t.small) });
    }
    let area = f64::from(t.large) * 2.88 + f64::from(t.small) * 1.44;
    (parts.join(" + "), format!("({} = {} m²)", calc.join(" + "), meters(area)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(large: u32, small: u32) -> PartTiles {
        PartTiles { large, small, divisible: true, size: String::new() }
    }

    #[test]
    fn numbers_use_comma_and_trim_zeros() {
        assert_eq!(meters(7.2), "7,2");
        assert_eq!(meters(6.0), "6");
        assert_eq!(meters(0.15), "0,15");
        assert_eq!(size_text(6.0, 3.6), "6 × 3,6 m");
    }

    #[test]
    fn detail_phrase_drops_zero_parts() {
        assert_eq!(detail_phrase(&t(7, 1)), "7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m");
        assert_eq!(detail_phrase(&t(2, 0)), "2 tấm 1,2m x 2,4m");
        let bad = PartTiles { large: 0, small: 0, divisible: false, size: "5 × 3 m".into() };
        assert_eq!(detail_phrase(&bad), NOT_DIVISIBLE);
    }

    #[test]
    fn card_line_keeps_zero_parts_and_skips_missing() {
        assert_eq!(
            card_line(Some(&t(7, 1)), Some(&t(2, 0))).unwrap(),
            "Sân khấu: 1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm · Catwalk: 1,2×2,4 = 2 tấm · 1,2×1,2 = 0 tấm"
        );
        assert_eq!(card_line(None, Some(&t(2, 0))).unwrap(), "Catwalk: 1,2×2,4 = 2 tấm · 1,2×1,2 = 0 tấm");
        assert_eq!(card_line(None, None), None);
    }

    #[test]
    fn day_totals_lines() {
        let d = DayTotals { stage_large: 16, stage_small: 1, catwalk_large: 6, catwalk_small: 0, has_stage: true, has_catwalk: true };
        let lines = day_total_lines(&d);
        assert_eq!(lines[0], ("Tổng sân khấu:", "1,2×2,4 = 16 tấm · 1,2×1,2 = 1 tấm".to_string()));
        assert_eq!(lines[1].1, "1,2×2,4 = 6 tấm · 1,2×1,2 = 0 tấm");
        assert!(day_total_lines(&DayTotals::default()).is_empty());
    }

    #[test]
    fn stage_caption_matches_the_user_example() {
        let (a, b) = stage_caption(&t(7, 1));
        assert_eq!(a, "7 tấm 1,2×2,4 + 1 tấm 1,2×1,2");
        assert_eq!(b, "(7×2,88 + 1,44 = 21,6 m²)");
        let (a, b) = stage_caption(&t(2, 0));
        assert_eq!((a.as_str(), b.as_str()), ("2 tấm 1,2×2,4", "(2×2,88 = 5,76 m²)"));
    }
}
