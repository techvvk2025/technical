//! Tìm dòng nào của bảng dữ liệu là cùng một món với dòng nào của bảng cần điền kết quả, không cần ID.
//!
//! Chấm điểm cả dòng: cột càng nhiều giá trị khác nhau càng nặng. Điểm cao vẫn KHÔNG được xếp Giống khi khác số/mã, một
//! bên thiếu ô ở cột phân biệt, có dòng khác điểm gần bằng, hoặc hai dòng phụ cùng nhận một dòng chính.

use std::collections::{HashMap, HashSet};

use super::chu::O;
use super::Bang;

const NGUONG_GIONG: f64 = 0.90;
const NGUONG_GAN: f64 = 0.60;
/// Dòng đứng nhì cách ít hơn mức này = chưa chắc dòng nào.
const CACH_NHI: f64 = 0.08;
/// Cột nặng hơn mức này là cột phân biệt được từng món.
const COT_PHAN_BIET: f64 = 0.5;
/// Phần cột (theo sức nặng) phải so được.
const DO_PHU: f64 = 0.6;
/// Số dòng chính được chấm kỹ cho mỗi dòng phụ.
const UNG_VIEN: usize = 15;
const GOI_Y: usize = 3;
/// Tên lặp ở nhiều dòng hơn mức này thì trùng tên không nói lên gì.
const TEN_LAP: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nhom {
    Giong,
    GanGiong,
    /// Chỉ có ở bảng dữ liệu
    Khac,
}

/// Vì sao chưa được xếp Giống. Số trong ngoặc là vị trí trong danh sách cặp cột.
#[derive(Debug, Clone, PartialEq)]
pub enum LyDo {
    KhacMa(usize),
    MotBenTrong(usize),
    KhacChu(usize, f64),
    CoDongGanBang,
    HaiDongCungNhan,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KetQua {
    pub phu: usize,
    pub chinh: Option<usize>,
    pub nhom: Nhom,
    pub diem: f64,
    pub ly_do: Vec<LyDo>,
    /// Vài dòng chính gần nhất, để người dùng chọn món khác
    pub goi_y: Vec<(usize, f64)>,
}

struct UngVien {
    dong: usize,
    diem: f64,
    phu: f64,
    chan: bool,
    ly_do: Vec<LyDo>,
}

/// Sức nặng của từng cặp cột: các giá trị càng phân tán càng nặng.
fn suc_nang(a: &[Vec<O>], b: &[Vec<O>], so_cot: usize) -> Vec<f64> {
    (0..so_cot)
        .map(|k| {
            let mut dem: HashMap<&str, f64> = HashMap::new();
            for r in a.iter().chain(b).filter(|r| !r[k].trong()) {
                *dem.entry(&r[k].chuan).or_default() += 1.0;
            }
            let n: f64 = dem.values().sum();
            // Cộng theo thứ tự cố định để cùng dữ liệu luôn ra cùng điểm
            let mut v: Vec<f64> = dem.into_values().collect();
            v.sort_by(f64::total_cmp);
            0.05 - v.iter().map(|x| x / n * (x / n).ln()).sum::<f64>() / n.max(2.0).ln()
        })
        .collect()
}

fn cham(a: &[O], b: &[O], nang: &[f64], dong: usize) -> UngVien {
    let (mut tong, mut so_duoc, mut co, mut chan, mut ly_do) = (0.0, 0.0, 0.0, false, Vec::new());
    for (k, w) in nang.iter().enumerate() {
        let (x, y) = (&a[k], &b[k]);
        if x.trong() && y.trong() {
            continue;
        }
        co += w;
        if x.trong() || y.trong() {
            if *w > COT_PHAN_BIET {
                chan = true;
                ly_do.push(LyDo::MotBenTrong(k));
            }
            continue;
        }
        let g = x.giong(y);
        so_duoc += w;
        tong += w * g;
        if x.khac_ma(y) {
            chan = true;
            ly_do.push(LyDo::KhacMa(k));
        } else if g < 1.0 {
            ly_do.push(LyDo::KhacChu(k, g));
        }
    }
    UngVien { dong, diem: if so_duoc > 0.0 { tong / so_duoc } else { 0.0 }, phu: if co > 0.0 { so_duoc / co } else { 0.0 }, chan, ly_do }
}

/// So từng dòng bảng dữ liệu với bảng cần điền kết quả theo các cặp cột (chính, phụ). Dòng phụ trống hết ở các cột này thì bỏ qua.
pub fn ghep(chinh: &Bang, phu: &Bang, cot: &[(usize, usize)]) -> Vec<KetQua> {
    let lay = |r: &Vec<String>, j: usize| O::moi(r.get(j).map(String::as_str).unwrap_or_default());
    let a: Vec<Vec<O>> = chinh.iter().map(|r| cot.iter().map(|c| lay(r, c.0)).collect()).collect();
    let b: Vec<Vec<O>> = phu.iter().map(|r| cot.iter().map(|c| lay(r, c.1)).collect()).collect();
    let nang = suc_nang(&a, &b, cot.len());
    // Giá trị ở các cột phân biệt được → số dòng chính có đúng giá trị đó
    let mut lap: HashMap<(usize, &str), usize> = HashMap::new();
    for r in &a {
        for (k, o) in r.iter().enumerate().filter(|(k, o)| nang[*k] > COT_PHAN_BIET && o.tu.len() > 1) {
            *lap.entry((k, o.chuan.as_str())).or_default() += 1;
        }
    }
    let trung_ten = |x: &[O], y: &[O]| (0..cot.len()).any(|k| x[k].chuan == y[k].chuan && lap.get(&(k, y[k].chuan.as_str())).is_some_and(|n| *n <= TEN_LAP));

    // Từ → các dòng chính có từ đó, để chỉ chấm kỹ những dòng có khả năng
    let mut muc: HashMap<(usize, &str), Vec<usize>> = HashMap::new();
    for (n, r) in a.iter().enumerate() {
        for (k, o) in r.iter().enumerate() {
            for t in o.tu.iter().collect::<HashSet<_>>() {
                muc.entry((k, t)).or_default().push(n);
            }
        }
    }
    // Từ có ở quá nhiều dòng ("cái", "bộ") không giúp tìm dòng mà làm chậm bảng lớn
    let qua_nhieu = (a.len() / 5).max(500);

    let mut phieu = vec![0.0f64; a.len()];
    let mut ra: Vec<KetQua> = Vec::with_capacity(b.len());
    for (m, r) in b.iter().enumerate() {
        if r.iter().all(O::trong) {
            continue;
        }
        let mut cham_toi: Vec<usize> = Vec::new();
        for (k, o) in r.iter().enumerate() {
            let mut da: HashSet<&str> = HashSet::new();
            for t in o.tu.iter().filter(|t| da.insert(t.as_str())) {
                let Some(ds) = muc.get(&(k, t.as_str())).filter(|d| d.len() <= qua_nhieu) else { continue };
                let diem = (1.0 + a.len() as f64 / ds.len() as f64).ln();
                for &n in ds {
                    if phieu[n] == 0.0 {
                        cham_toi.push(n);
                    }
                    phieu[n] += diem;
                }
            }
        }
        cham_toi.sort_by(|x, y| phieu[*y].total_cmp(&phieu[*x]).then(x.cmp(y)));
        let mut u: Vec<UngVien> = cham_toi.iter().take(UNG_VIEN).map(|&n| cham(&a[n], r, &nang, n)).collect();
        cham_toi.iter().for_each(|&n| phieu[n] = 0.0);
        let hang = |x: &UngVien| x.diem * (0.5 + x.phu).min(1.0);
        u.sort_by(|x, y| hang(y).total_cmp(&hang(x)).then(x.dong.cmp(&y.dong)));
        let goi_y = u.iter().take(GOI_Y).map(|x| (x.dong, x.diem)).collect();

        let nhi = u.get(1).map_or(0.0, |x| x.diem);
        let khac = |goi_y, diem| KetQua { phu: m, chinh: None, nhom: Nhom::Khac, diem, ly_do: vec![], goi_y };
        let Some(dau) = u.first() else {
            ra.push(khac(vec![], 0.0));
            continue;
        };
        if dau.diem >= NGUONG_GAN {
            let sat_nhau = dau.diem - nhi < CACH_NHI;
            let giong = dau.diem >= NGUONG_GIONG && dau.phu >= DO_PHU && !dau.chan && !sat_nhau;
            let mut ly_do = if giong { vec![] } else { dau.ly_do.clone() };
            if !giong && sat_nhau {
                ly_do.push(LyDo::CoDongGanBang);
            }
            ra.push(KetQua { phu: m, chinh: Some(dau.dong), nhom: if giong { Nhom::Giong } else { Nhom::GanGiong }, diem: dau.diem, ly_do, goi_y });
            continue;
        }
        // Trùng hẳn tên (cột phân biệt được, từ hai chữ trở lên) thì ít nhất là Gần giống
        ra.push(match u.iter().find(|x| trung_ten(&a[x.dong], r)) {
            Some(x) => KetQua { phu: m, chinh: Some(x.dong), nhom: Nhom::GanGiong, diem: x.diem, ly_do: x.ly_do.clone(), goi_y },
            None => khac(goi_y, dau.diem),
        });
    }

    let mut nhan: HashMap<usize, usize> = HashMap::new();
    for k in ra.iter().filter(|k| k.nhom == Nhom::Giong) {
        *nhan.entry(k.chinh.unwrap_or_default()).or_default() += 1;
    }
    for k in ra.iter_mut().filter(|k| k.nhom == Nhom::Giong && k.chinh.is_some_and(|c| nhan[&c] > 1)) {
        k.nhom = Nhom::GanGiong;
        k.ly_do.push(LyDo::HaiDongCungNhan);
    }
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(r: &[[&str; 3]]) -> Vec<Vec<String>> {
        r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect()
    }
    const COT: &[(usize, usize)] = &[(0, 0), (1, 1), (2, 2)];

    fn chinh() -> Vec<Vec<String>> {
        b(&[
            ["Đèn Beam 350W", "Beam 380w BSW", "Bộ"],
            ["Bàn cắt gạch 800mm", "THT578004", "Cái"],
            ["Máy cắt gạch GDC 140", "GDC 140", "Cái"],
            ["Tủ nhựa ABS 4U", "Hộp đựng micro", "Cái"],
            ["Quạt hút mái", "380V", "Cái"],
            ["Loa treo tường", "", "Cái"],
            ["Loa treo tường", "", "Cái"],
        ])
    }

    fn mot(r: [&str; 3]) -> KetQua {
        ghep(&chinh(), &b(&[r]), COT).remove(0)
    }

    #[test]
    fn viet_khac_dau_khac_hoa_thuong_van_giong() {
        let k = mot(["QUAT HUT MAI", "380v", "cái"]);
        assert_eq!((k.nhom, k.chinh), (Nhom::Giong, Some(4)));
    }

    #[test]
    fn khac_so_phai_cho_duyet() {
        let k = mot(["Đèn Beam 380W", "Beam 380w BSW", "Bộ"]);
        assert_eq!((k.nhom, k.chinh), (Nhom::GanGiong, Some(0)));
        assert!(k.ly_do.contains(&LyDo::KhacMa(0)));
    }

    /// Người dùng chốt 23/12/2026: trùng tên, khác mã là "2 máy khác nhau".
    #[test]
    fn trung_ten_khac_ma_khong_bao_gio_tu_xep_giong() {
        let k = mot(["Máy cắt gạch GDC 140", "THT578004", "Cái"]);
        assert_eq!(k.nhom, Nhom::GanGiong);
        assert!(k.goi_y.iter().any(|g| g.0 == 1) && k.goi_y.iter().any(|g| g.0 == 2));
    }

    #[test]
    fn trung_ten_it_nhat_la_gan_giong() {
        let k = mot(["Tủ nhựa ABS 4U", "TUABS Sound System Case", "Bộ"]);
        assert_eq!((k.nhom, k.chinh), (Nhom::GanGiong, Some(3)));
    }

    #[test]
    fn dong_y_het_nhau_thi_khong_doan() {
        let k = mot(["Loa treo tường", "", "Cái"]);
        assert_eq!(k.nhom, Nhom::GanGiong);
        assert!(k.ly_do.contains(&LyDo::CoDongGanBang));
    }

    #[test]
    fn hai_dong_phu_cung_nhan_mot_dong_chinh() {
        let q = ["Quạt hút mái", "380V", "Cái"];
        let k = ghep(&chinh(), &b(&[q, q]), COT);
        assert!(k.iter().all(|k| k.nhom == Nhom::GanGiong && k.ly_do == vec![LyDo::HaiDongCungNhan]));
    }

    #[test]
    fn mon_moi_la_khac_va_dong_trong_bo_qua() {
        let k = ghep(&chinh(), &b(&[["", " ", ""], ["Máy phun tuyết", "1500w", ""]]), COT);
        assert_eq!(k.len(), 1);
        assert_eq!((k[0].phu, k[0].nhom, k[0].chinh), (1, Nhom::Khac, None));
    }

    #[test]
    fn bang_trong_khong_loi() {
        assert!(ghep(&[], &[], COT).is_empty());
        assert_eq!(ghep(&[], &b(&[["Quạt", "", ""]]), COT)[0].nhom, Nhom::Khac);
        assert_eq!(ghep(&chinh(), &b(&[["Quạt", "", ""]]), &[]).len(), 0);
    }
}
