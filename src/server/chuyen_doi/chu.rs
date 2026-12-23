//! Đưa giá trị ô về cùng dạng để so. Chỉ dùng khi so sánh, không sửa dữ liệu nguồn.

use std::collections::BTreeSet;

use crate::components::ui::text_fold::fold;

/// Chữ viết tắt hay gặp, viết sau khi đã bỏ dấu.
const VIET_TAT: &[(&str, &[&str])] = &[("dhkk", &["dieu", "hoa"]), ("dh", &["dieu", "hoa"]), ("sl", &["so", "luong"]), ("p", &["phong"]), ("t", &["tang"])];

/// Bỏ dấu, chữ thường, mọi ký tự không phải chữ hoặc số thành một khoảng trắng.
pub fn chuan(s: &str) -> String {
    let f = fold(s);
    let mut ra = String::with_capacity(f.len());
    for tu in f.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()) {
        if !ra.is_empty() {
            ra.push(' ');
        }
        ra.push_str(tu);
    }
    ra
}

/// "1.234,5", "12", "12.0" → số. `None` = không phải số.
pub fn so(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-')) {
        return None;
    }
    let s = if s.contains(',') {
        s.replace('.', "").replacen(',', ".", 1)
    } else if s.split('.').skip(1).all(|p| p.len() == 3) {
        s.replace('.', "")
    } else {
        s.to_string()
    };
    s.parse().ok()
}

/// Một ô đã xử lý sẵn: mỗi ô chỉ tính một lần dù được so với nhiều dòng.
#[derive(Debug, Default, Clone)]
pub struct O {
    pub chuan: String,
    pub tu: Vec<String>,
    /// Các từ có chữ số: "thang 9" và "thang 40" khác nhau ở đây
    ma: BTreeSet<String>,
    so: Option<f64>,
    ba: Vec<[char; 3]>,
}

impl O {
    pub fn moi(s: &str) -> Self {
        let chuan = chuan(s);
        let mut tu: Vec<String> = Vec::new();
        for x in chuan.split(' ').filter(|x| !x.is_empty()) {
            match VIET_TAT.iter().find(|(k, _)| *k == x) {
                Some((_, day)) => tu.extend(day.iter().map(|d| d.to_string())),
                None => tu.push(x.to_string()),
            }
        }
        let c: Vec<char> = format!(" {} ", tu.join(" ")).chars().collect();
        let mut ba: Vec<[char; 3]> = c.windows(3).map(|w| [w[0], w[1], w[2]]).collect();
        ba.sort_unstable();
        ba.dedup();
        let ma = tu.iter().filter(|t| t.chars().any(|c| c.is_ascii_digit())).cloned().collect();
        Self { so: so(s), chuan, tu, ma, ba }
    }

    pub fn trong(&self) -> bool {
        self.chuan.is_empty()
    }

    pub fn khac_ma(&self, kia: &O) -> bool {
        match (self.so, kia.so) {
            (Some(a), Some(b)) => a != b,
            _ => self.ma != kia.ma,
        }
    }

    /// 0 = khác hẳn, 1 = như nhau. Hai số thì chỉ có bằng hoặc khác; chữ thì so theo từng cụm ba ký tự.
    pub fn giong(&self, kia: &O) -> f64 {
        if self.chuan == kia.chuan {
            return 1.0;
        }
        if let (Some(a), Some(b)) = (self.so, kia.so) {
            return if a == b { 1.0 } else { 0.0 };
        }
        let (mut i, mut j, mut chung) = (0, 0, 0usize);
        while i < self.ba.len() && j < kia.ba.len() {
            match self.ba[i].cmp(&kia.ba[j]) {
                std::cmp::Ordering::Less => i += 1,
                std::cmp::Ordering::Greater => j += 1,
                std::cmp::Ordering::Equal => {
                    chung += 1;
                    i += 1;
                    j += 1;
                }
            }
        }
        2.0 * chung as f64 / (self.ba.len() + kia.ba.len()).max(1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cung_noi_dung_viet_khac_nhau_van_la_mot() {
        assert_eq!(chuan("  Điều HÒA – Daikin "), "dieu hoa daikin");
        assert_eq!(O::moi("ĐHKK Daikin").giong(&O::moi("điều hòa daikin")), 1.0);
        assert!(!O::moi("1.234").khac_ma(&O::moi("1234")));
        assert_eq!(so("12,5"), Some(12.5));
        assert_eq!(so("12.0"), Some(12.0));
        assert_eq!(so("KV54"), None);
    }

    #[test]
    fn khac_so_la_khac_ma() {
        assert!(O::moi("Đèn Beam 350W").khac_ma(&O::moi("Đèn Beam 380W")));
        assert!(!O::moi("Máy bơm").khac_ma(&O::moi("May bom")));
    }
}
