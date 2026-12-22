//! LOGIC: ID của thiết bị trong Kho CC-DC theo quy tắc Dữ liệu chung (lich-tiec.md "Mẫu ID"):
//! `bộ phận-nhóm-tên-5 số`, ví dụ KT-CH-LF-00001. Thiết bị mới và thiết bị chưa có nhóm mang phần nhóm `CH` (1b);
//! đổi sang mã nhóm ở ô 13 khi admin xác nhận (`nhom.rs`).
//! ID chỉ nằm trong code và database, giao diện không hiện.

use super::super::matching::fold;

/// Phần nhóm của thiết bị chưa có nhóm (1b, 19/12/2026).
pub const NHOM_TAM: &str = "CH";

/// Phần bộ phận: mã bộ phận (departments.code), chỉ giữ chữ in hoa và số (bỏ `_`), tối đa 12 ký tự.
pub fn ma_bo_phan(code: &str) -> String {
    let s: String = code.to_uppercase().chars().filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).take(12).collect();
    if s.is_empty() {
        "BP".to_string()
    } else {
        s
    }
}

/// Phần tên: bỏ dấu, Đ thành D (4a); tên một chữ lấy 3 chữ cái đầu (Loa → LOA), tên nhiều chữ lấy chữ cái đầu mỗi
/// chữ (Micro cầm tay → MCT). Chữ bắt đầu bằng số (1,2×2,4) không tính.
pub fn ma_ten(ten: &str) -> String {
    let words: Vec<String> = fold(ten).split_whitespace().filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_alphabetic())).map(String::from).collect();
    let s: String = match words.as_slice() {
        [] => String::new(),
        [one] => one.chars().filter(|c| c.is_ascii_alphanumeric()).take(3).collect(),
        many => many.iter().filter_map(|w| w.chars().next()).take(12).collect(),
    };
    if s.is_empty() {
        "TB".to_string()
    } else {
        s
    }
}

/// Phần chữ của ID (không có 5 số): `KT-CH-LF`.
pub fn tien_to(bo_phan: &str, ten: &str) -> String {
    format!("{}-{NHOM_TAM}-{}", ma_bo_phan(bo_phan), ma_ten(ten))
}

/// ID mới: số tiếp theo sau số lớn nhất đang dùng với cùng phần chữ (`da_co` = các ID đã có trong bảng).
/// Trùng phần chữ (Đèn moving, Đèn mặt đều ra DM) thì đánh số tiếp, ID vẫn không trùng.
pub fn ma_moi(bo_phan: &str, ten: &str, da_co: &[String]) -> String {
    so_tiep(&tien_to(bo_phan, ten), da_co)
}

/// `prefix-NNNNN` với số tiếp theo sau số lớn nhất đang dùng với cùng phần chữ `prefix`.
pub fn so_tiep(prefix: &str, da_co: &[String]) -> String {
    let dau = format!("{prefix}-");
    let max = da_co
        .iter()
        .filter_map(|m| m.strip_prefix(dau.as_str()))
        .filter_map(|n| n.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{prefix}-{:05}", max + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_theo_mau() {
        assert_eq!(ma_ten("Loa full"), "LF");
        assert_eq!(ma_ten("Loa"), "LOA");
        assert_eq!(ma_ten("Micro cầm tay"), "MCT");
        assert_eq!(ma_ten("Đèn"), "DEN");
        assert_eq!(ma_ten("Đầu phát nhạc"), "DPN");
        assert_eq!(ma_ten("Sân khấu · tấm 1,2×2,4"), "SKT");
        assert_eq!(ma_ten("Tivi 65\""), "TIV");
        assert_eq!(ma_ten("  "), "TB");
        assert_eq!(ma_bo_phan("kit"), "KIT");
        assert_eq!(ma_bo_phan("F_B"), "FB");
        assert_eq!(tien_to("KT", "Loa full"), "KT-CH-LF");
    }

    #[test]
    fn so_tiep_theo_khong_trung() {
        let da_co = vec!["KT-CH-LF-00001".to_string(), "KT-CH-LF-00003".to_string(), "KT-CH-LS-00007".to_string()];
        assert_eq!(ma_moi("KT", "Loa full", &da_co), "KT-CH-LF-00004");
        assert_eq!(ma_moi("KT", "Loa full", &[]), "KT-CH-LF-00001");
        // trùng phần chữ: đánh số tiếp
        let da_co = vec!["KT-CH-DM-00001".to_string()];
        assert_eq!(ma_moi("KT", "Đèn mặt", &da_co), "KT-CH-DM-00002");
    }
}
