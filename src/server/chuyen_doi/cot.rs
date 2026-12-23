//! Tìm dòng tiêu đề và tìm cột nào của bảng cần điền kết quả ứng với cột nào của bảng dữ liệu. Khớp cột dựa trên GIÁ TRỊ bên trong,
//! không dựa tên cột ("Hạng Mục" khớp được "TÊN THIẾT BỊ").

use std::collections::{HashMap, HashSet};

use super::chu::{chuan, so, O};
use super::Bang;

/// Tìm tiêu đề trong bấy nhiêu dòng đầu.
const DONG_DAU: usize = 10;
/// Cột khớp được tự nhận khi đủ điểm và hơn hẳn cột đứng nhì.
const DU_DIEM: f64 = 0.30;
const HON_NHI: f64 = 0.10;
/// Các cột nhận dạng phải nhận ra riêng ít nhất bấy nhiêu phần số dòng, không thì dừng để người dùng tự chỉ cột.
pub const DU_CAN_CU: f64 = 0.30;

/// Vị trí dòng tiêu đề (từ 0): dòng có nhiều chữ khác nhau nhất trong các dòng đầu.
pub fn dong_tieu_de(bang: &Bang) -> usize {
    let diem = |r: &Vec<String>| r.iter().filter(|c| !c.trim().is_empty() && so(c).is_none()).collect::<HashSet<_>>().len();
    let mut tot = (0, 0);
    for (i, r) in bang.iter().take(DONG_DAU).enumerate() {
        let d = diem(r);
        if d > tot.1 {
            tot = (i, d);
        }
    }
    tot.0
}

/// Ô không phải nội dung: lỗi công thức, đường dẫn, email.
fn khong_phai_noi_dung(s: &str) -> bool {
    s.starts_with('#') || s.starts_with("http://") || s.starts_with("https://") || s.contains('@')
}

/// Các cột dùng để so được: có từ hai giá trị khác nhau trở lên, không phải cột lỗi công thức, link, email.
pub fn cot_dung_duoc(dong: &Bang) -> Vec<usize> {
    let rong = dong.iter().map(Vec::len).max().unwrap_or(0);
    (0..rong)
        .filter(|&j| {
            let co: Vec<&str> = dong.iter().filter_map(|r| r.get(j)).map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            let bo = co.iter().filter(|s| khong_phai_noi_dung(s)).count();
            (bo as f64) < 0.3 * co.len() as f64 && co.iter().collect::<HashSet<_>>().len() > 1
        })
        .collect()
}

/// Cột số lặp nhiều = số lượng: không dùng để nhận dạng, chỉ báo lệch.
pub fn la_so_luong(dong: &Bang, j: usize) -> bool {
    let co: Vec<&String> = dong.iter().filter_map(|r| r.get(j)).filter(|s| !s.trim().is_empty()).collect();
    let n = co.len() as f64;
    n > 0.0 && co.iter().filter(|s| so(s).is_some()).count() as f64 > 0.9 * n && (co.iter().collect::<HashSet<_>>().len() as f64) < 0.5 * n
}

#[derive(Debug, Clone, PartialEq)]
pub struct CapCot {
    pub chinh: usize,
    pub phu: usize,
    /// 0..1: các giá trị trùng nhau tới đâu
    pub diem: f64,
    /// Điểm của cột đứng nhì; sát nhau nghĩa là chưa rõ
    pub nhi: f64,
    /// Đủ rõ để app tự nhận
    pub nhan: bool,
    pub so_luong: bool,
}

struct GiaTri {
    cot: usize,
    rieng: HashSet<String>,
    /// Từ → tỷ lệ trong cột
    tu: HashMap<String, f64>,
}

fn gia_tri(dong: &Bang) -> Vec<GiaTri> {
    cot_dung_duoc(dong)
        .into_iter()
        .map(|cot| {
            let rieng: HashSet<String> = dong.iter().filter_map(|r| r.get(cot)).map(|s| chuan(s)).filter(|s| !s.is_empty()).collect();
            let mut tu: HashMap<String, f64> = HashMap::new();
            for v in &rieng {
                for t in O::moi(v).tu.into_iter().collect::<HashSet<_>>() {
                    *tu.entry(t).or_default() += 1.0;
                }
            }
            let tong: f64 = tu.values().sum();
            tu.values_mut().for_each(|x| *x /= tong);
            GiaTri { cot, rieng, tu }
        })
        .filter(|g| !g.rieng.is_empty())
        .collect()
}

fn diem(x: &GiaTri, y: &GiaTri) -> f64 {
    let chung = x.rieng.intersection(&y.rieng).count() as f64 / x.rieng.len().min(y.rieng.len()) as f64;
    let tu: f64 = x.tu.iter().filter_map(|(t, p)| y.tu.get(t).map(|q| p.min(*q))).sum();
    0.5 * chung + 0.5 * tu
}

/// Đề xuất các cặp cột, điểm cao trước. Mỗi cột chỉ nằm trong một cặp.
pub fn khop_cot(chinh: &Bang, phu: &Bang) -> Vec<CapCot> {
    let (a, b) = (gia_tri(chinh), gia_tri(phu));
    let mut ds: Vec<(usize, usize, f64)> = Vec::with_capacity(a.len() * b.len());
    for x in &a {
        for y in &b {
            ds.push((x.cot, y.cot, diem(x, y)));
        }
    }
    ds.sort_by(|x, y| y.2.total_cmp(&x.2).then((x.0, x.1).cmp(&(y.0, y.1))));
    let (mut da_a, mut da_b, mut ra) = (HashSet::new(), HashSet::new(), Vec::new());
    for &(i, j, d) in &ds {
        if d <= 0.0 || da_a.contains(&i) || da_b.contains(&j) {
            continue;
        }
        da_a.insert(i);
        da_b.insert(j);
        let nhi = ds.iter().filter(|(x, y, _)| (*x == i) != (*y == j)).map(|x| x.2).fold(0.0, f64::max);
        ra.push(CapCot { chinh: i, phu: j, diem: d, nhi, nhan: d >= DU_DIEM && d - nhi >= HON_NHI, so_luong: la_so_luong(chinh, i) || la_so_luong(phu, j) });
    }
    ra
}

/// Điểm trùng của mọi cặp cột (chính, phụ), để hiện cho cặp người dùng tự chọn.
pub fn moi_diem(chinh: &Bang, phu: &Bang) -> HashMap<(usize, usize), f64> {
    let (a, b) = (gia_tri(chinh), gia_tri(phu));
    a.iter().flat_map(|x| b.iter().map(move |y| ((x.cot, y.cot), diem(x, y)))).collect()
}

/// Phần số dòng bảng cần điền kết quả mà các cột này nhận ra riêng (không trùng dòng nào khác).
pub fn nhan_ra_rieng(chinh: &Bang, cot: &[usize]) -> f64 {
    if cot.is_empty() || chinh.is_empty() {
        return 0.0;
    }
    let mut dem: HashMap<Vec<String>, usize> = HashMap::new();
    for r in chinh {
        *dem.entry(cot.iter().map(|&j| r.get(j).map(|s| chuan(s)).unwrap_or_default()).collect()).or_default() += 1;
    }
    dem.values().filter(|n| **n == 1).count() as f64 / chinh.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(r: &[&[&str]]) -> Vec<Vec<String>> {
        r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect()
    }

    #[test]
    fn tieu_de_khong_o_dong_dau() {
        let x = b(&[&["PHIẾU KIỂM KÊ", "", ""], &["", "", ""], &["STT", "Hạng mục", "ĐVT"], &["1", "Quạt", "Cái"]]);
        assert_eq!(dong_tieu_de(&x), 2);
        assert_eq!(dong_tieu_de(&[]), 0);
    }

    #[test]
    fn khop_theo_gia_tri_khong_theo_ten_cot() {
        let a = b(&[&["1", "Quạt hút mái", "Cái"], &["2", "Máy bơm nước", "Bộ"], &["3", "Tủ điện chính", "Cái"]]);
        let p = b(&[&["cái", "QUAT HUT MAI"], &["bộ", "May bom nuoc"]]);
        let k: HashSet<_> = khop_cot(&a, &p).into_iter().filter(|k| k.nhan).map(|k| (k.chinh, k.phu)).collect();
        assert_eq!(k, HashSet::from([(1, 1), (2, 0)]));
    }

    #[test]
    fn bo_cot_loi_link_email_va_cot_mot_gia_tri() {
        let x = b(&[&["#REF!", "https://a.vn/1", "a@b.vn", "Cái", "Quạt"], &["#REF!", "https://a.vn/2", "c@b.vn", "Cái", "Bơm"]]);
        assert_eq!(cot_dung_duoc(&x), vec![4]);
    }

    #[test]
    fn chi_khop_don_vi_tinh_thi_khong_du_can_cu() {
        let x: Vec<Vec<String>> = (0..20).map(|i| vec![format!("Món {i}"), if i % 2 == 0 { "Cái" } else { "Bộ" }.to_string()]).collect();
        assert!(nhan_ra_rieng(&x, &[1]) < DU_CAN_CU);
        assert_eq!(nhan_ra_rieng(&x, &[0]), 1.0);
    }
}
