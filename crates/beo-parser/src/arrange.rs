//! Dòng "Layout 6665 5665" trong mục SẮP XẾP của phiếu BEO: cách xếp bàn hai bên sân khấu.
//!
//! Mỗi chữ số là số bàn của một dãy, nên SỐ CHỮ SỐ của mỗi vế là số dãy bàn. Giữa hai vế là dấu cách, "-" hoặc "_"
//! (khoảng trống ở giữa là chỗ đặt sân khấu). Hai vế cùng số dãy (6665 | 5665: 4 và 4) là sân khấu chuẩn;
//! khác số dãy (6665 | 56655: 4 và 5; 4766 | 667: 4 và 3) là sân khấu lệch.
//!
//! Hướng lệch: bên có nhiều dãy hơn nằm ở phía trái thì sân khấu lệch phải (đã đối chiếu trên 1 mẫu thật:
//! Layout 4766_667, khoảng trống bên phải 7,6 m, bên trái 9,4 m). Lệch trái là quy tắc đối xứng, chưa có mẫu thật.

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutCode {
    /// Vế trái, ví dụ "4766".
    pub left: String,
    /// Vế phải, ví dụ "667".
    pub right: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skew {
    Standard,
    /// Sân khấu lệch về bên phải.
    Right,
    /// Sân khấu lệch về bên trái.
    Left,
}

impl Skew {
    pub fn key(self) -> Option<&'static str> {
        match self {
            Skew::Standard => None,
            Skew::Right => Some("right"),
            Skew::Left => Some("left"),
        }
    }

    pub fn from_key(key: &str) -> Option<Skew> {
        match key {
            "right" => Some(Skew::Right),
            "left" => Some(Skew::Left),
            _ => None,
        }
    }
}

impl LayoutCode {
    /// Chuỗi lưu trong cơ sở dữ liệu: "4766_667".
    pub fn stored(&self) -> String {
        format!("{}_{}", self.left, self.right)
    }

    /// Đọc lại chuỗi đã lưu bằng `stored()`.
    pub fn from_stored(s: &str) -> Option<LayoutCode> {
        let (l, r) = s.split_once('_')?;
        let ok = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
        (ok(l) && ok(r)).then(|| LayoutCode { left: l.into(), right: r.into() })
    }

    pub fn rows(&self) -> (usize, usize) {
        (self.left.len(), self.right.len())
    }

    pub fn skew(&self) -> Skew {
        let (l, r) = self.rows();
        match l.cmp(&r) {
            std::cmp::Ordering::Equal => Skew::Standard,
            std::cmp::Ordering::Greater => Skew::Right,
            std::cmp::Ordering::Less => Skew::Left,
        }
    }
}

/// Tìm dòng "Layout <trái> <phải>" trong văn bản của phiếu. Không có thì `None`.
pub fn find_layout_code(text: &str) -> Option<LayoutCode> {
    let re = Regex::new(r"(?i)\blayout\s*[:\-]?\s*(\d{2,})[\s_\-]+(\d{2,})").unwrap();
    text.lines().find_map(|line| {
        let c = re.captures(line)?;
        Some(LayoutCode { left: c[1].to_string(), right: c[2].to_string() })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> LayoutCode {
        find_layout_code(s).unwrap()
    }

    #[test]
    fn standard_when_both_sides_have_same_rows() {
        assert_eq!(code("Layout 6665 5665").skew(), Skew::Standard);
        assert_eq!(code("- Layout 6665-5665").skew(), Skew::Standard);
        assert_eq!(code("LAYOUT 6665_5665").skew(), Skew::Standard);
    }

    #[test]
    fn skewed_when_rows_differ() {
        assert_eq!(code("Layout 6665 56655").skew(), Skew::Left);
        // mẫu thật: trái 4 dãy, phải 3 dãy
        let c = code("- Layout 4766_667: file đính kèm");
        assert_eq!((c.left.as_str(), c.right.as_str()), ("4766", "667"));
        assert_eq!(c.rows(), (4, 3));
        assert_eq!(c.skew(), Skew::Right);
    }

    #[test]
    fn no_code_when_line_is_absent_or_other() {
        assert_eq!(find_layout_code("Setup 42 bàn tròn - 10 khách/bàn"), None);
        assert_eq!(find_layout_code("Layout theo file đính kèm"), None);
        assert_eq!(find_layout_code("Layout 6 7"), None);
    }

    #[test]
    fn stored_form_round_trips() {
        let c = code("Layout 4766 667");
        assert_eq!(c.stored(), "4766_667");
        assert_eq!(LayoutCode::from_stored("4766_667"), Some(c));
        assert_eq!(LayoutCode::from_stored("abc"), None);
        assert_eq!(Skew::from_key("right"), Some(Skew::Right));
        assert_eq!(Skew::Standard.key(), None);
    }
}
