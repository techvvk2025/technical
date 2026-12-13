//! Chữ hiển thị cho sân khấu và số tấm (dùng chung cho server và giao diện): số kiểu Việt Nam (dấu phẩy thập phân),
//! câu "7 tấm 1,2m x 2,4m, 1 tấm 1,2m x 1,2m", dòng tổng... Chỉ là hàm thuần để dễ kiểm thử.

use super::api::{DayTotals, PartSum, PartTiles};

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

/// "1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm". Phần bằng 0 không ghi; cả hai bằng 0 thì không có gì (`None`).
pub fn tiles_phrase(large: u32, small: u32) -> Option<String> {
    let mut parts = Vec::new();
    if large > 0 {
        parts.push(format!("1,2×2,4 = {large} tấm"));
    }
    if small > 0 {
        parts.push(format!("1,2×1,2 = {small} tấm"));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Dòng dưới thẻ tiệc: "Sân khấu: 1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm · Catwalk: 1,2×2,4 = 2 tấm".
/// Hạng mục không có (không ghi số đo, hoặc toàn tấm bằng 0) thì bỏ; không còn gì thì trả `None` (thẻ không có dòng này).
pub fn card_line(stage: Option<&PartTiles>, catwalk: Option<&PartTiles>) -> Option<String> {
    let one = |label: &str, t: &PartTiles| {
        if t.divisible {
            tiles_phrase(t.large, t.small).map(|p| format!("{label}: {p}"))
        } else {
            Some(format!("{label}: {NOT_DIVISIBLE}"))
        }
    };
    let parts: Vec<String> =
        [stage.and_then(|t| one("Sân khấu", t)), catwalk.and_then(|t| one("Catwalk", t))].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Một đoạn của dòng tổng ngày: `main` = "1,2×2,4 = 9 tấm", `split` = "(sáng 4 tấm · chiều 5 tấm)".
#[derive(Clone, Debug, PartialEq)]
pub struct TotalPart {
    pub main: String,
    pub split: String,
}

/// Một dòng tổng ngày: nhãn ("Tổng sân khấu:" / "Tổng catwalk:") và các đoạn (tấm lớn rồi tấm nhỏ).
#[derive(Clone, Debug, PartialEq)]
pub struct TotalLine {
    pub label: &'static str,
    pub parts: Vec<TotalPart>,
}

fn split_text(v: [u32; 2]) -> String {
    let mut p = Vec::new();
    if v[0] > 0 {
        p.push(format!("sáng {} tấm", v[0]));
    }
    if v[1] > 0 {
        p.push(format!("chiều {} tấm", v[1]));
    }
    format!("({})", p.join(" · "))
}

fn total_line(label: &'static str, s: &PartSum) -> Option<TotalLine> {
    let mut parts = Vec::new();
    for (name, v) in [("1,2×2,4", s.large), ("1,2×1,2", s.small)] {
        let total = v[0] + v[1];
        if total > 0 {
            parts.push(TotalPart { main: format!("{name} = {total} tấm"), split: split_text(v) });
        }
    }
    (!parts.is_empty()).then_some(TotalLine { label, parts })
}

/// Các dòng tổng của ô ngày: sân khấu rồi catwalk. Hạng mục không có tiệc nào, hoặc toàn tấm bằng 0, thì bỏ cả dòng.
pub fn day_total_lines(t: &DayTotals) -> Vec<TotalLine> {
    [
        t.stage.as_ref().and_then(|s| total_line("Tổng sân khấu:", s)),
        t.catwalk.as_ref().and_then(|s| total_line("Tổng catwalk:", s)),
    ]
    .into_iter()
    .flatten()
    .collect()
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
    fn card_line_drops_zero_and_missing_parts() {
        assert_eq!(
            card_line(Some(&t(7, 1)), Some(&t(2, 0))).unwrap(),
            "Sân khấu: 1,2×2,4 = 7 tấm · 1,2×1,2 = 1 tấm · Catwalk: 1,2×2,4 = 2 tấm"
        );
        assert_eq!(card_line(None, Some(&t(2, 0))).unwrap(), "Catwalk: 1,2×2,4 = 2 tấm");
        assert_eq!(card_line(Some(&t(0, 1)), None).unwrap(), "Sân khấu: 1,2×1,2 = 1 tấm");
        assert_eq!(card_line(None, None), None);
        assert_eq!(card_line(Some(&t(0, 0)), None), None);
    }

    #[test]
    fn day_totals_split_by_session_and_drop_zero() {
        let d = DayTotals {
            stage: Some(PartSum { large: [9, 7], small: [0, 1] }),
            catwalk: Some(PartSum { large: [4, 2], small: [0, 0] }),
        };
        let lines = day_total_lines(&d);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].label, "Tổng sân khấu:");
        assert_eq!(
            lines[0].parts,
            vec![
                TotalPart { main: "1,2×2,4 = 16 tấm".into(), split: "(sáng 9 tấm · chiều 7 tấm)".into() },
                TotalPart { main: "1,2×1,2 = 1 tấm".into(), split: "(chiều 1 tấm)".into() },
            ]
        );
        assert_eq!(lines[1].parts.len(), 1, "catwalk không có tấm 1,2×1,2 thì không ghi");
        assert_eq!(lines[1].parts[0].main, "1,2×2,4 = 6 tấm");
        assert!(day_total_lines(&DayTotals::default()).is_empty());
        // hạng mục có dữ liệu nhưng toàn 0 thì bỏ cả dòng
        let z = DayTotals { stage: Some(PartSum::default()), catwalk: None };
        assert!(day_total_lines(&z).is_empty());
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
