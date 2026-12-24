//! Luật của Đổi ID thiết bị: kiểm tra bảng đang soạn và gợi ý ID theo mẫu `KT-nhóm-tên-5 số` (1a, 24/12/2026).

use std::collections::{BTreeSet, HashMap, HashSet};

use sqlx::types::Uuid;

use crate::api::validate::{check_code, check_name};
use crate::components::ui::text_fold::fold;
use crate::server::import::text::clean;
use crate::server::ma_thiet_bi::{chu_dau, so_tiep, BangMa};

/// Phần bộ phận của ID: Danh sách thiết bị là của Bộ phận kỹ thuật.
const BO_PHAN: &str = "KT";

#[derive(Clone, Debug, PartialEq)]
pub struct Tb {
    pub id: Uuid,
    pub ma: String,
    pub ten: String,
    pub nhom: String,
    pub vi_tri: String,
}

/// Một thiết bị sẽ đổi: ID, tên trước và sau (giữ nguyên thì trước = sau).
#[derive(Clone, Debug, PartialEq)]
pub struct Doi {
    pub id: Uuid,
    pub ma_cu: String,
    pub ma_moi: String,
    pub ten_cu: String,
    pub ten_moi: String,
}

/// Dòng đang soạn → thay đổi. `None` = để trống hoặc giống hệt hiện tại.
pub fn doi_cua(tb: &Tb, ma_moi: &str, ten_moi: &str) -> Option<Doi> {
    let giu = |moi: String, cu: &str| if moi.is_empty() { cu.to_string() } else { moi };
    let d = Doi { id: tb.id, ma_cu: tb.ma.clone(), ten_cu: tb.ten.clone(), ma_moi: giu(clean(ma_moi).to_uppercase(), &tb.ma), ten_moi: giu(clean(ten_moi), &tb.ten) };
    (d.ma_cu != d.ma_moi || d.ten_cu != d.ten_moi).then_some(d)
}

/// Lỗi của từng thiết bị sẽ đổi. `la` = các ID (in hoa) đang có ở nơi khác mà không thuộc thiết bị nào trong danh sách:
/// thiết bị đã ẩn, lịch sử chưa có thiết bị.
pub fn loi(ds: &[Tb], doi: &[Doi], bang: &BangMa, la: &HashSet<String>) -> HashMap<Uuid, String> {
    let dang: HashMap<String, &Tb> = ds.iter().map(|t| (t.ma.to_uppercase(), t)).collect();
    let mut ve: HashMap<&str, Vec<&Doi>> = HashMap::new();
    for d in doi.iter().filter(|d| d.ma_moi != d.ma_cu) {
        ve.entry(&d.ma_moi).or_default().push(d);
    }
    let xet = |d: &Doi| -> Option<String> {
        if d.ten_moi != d.ten_cu {
            if let Err(m) = check_name(&d.ten_moi) {
                return Some(m);
            }
        }
        if d.ma_moi == d.ma_cu {
            return None;
        }
        if let Err(m) = check_code(&d.ma_moi) {
            return Some(m);
        }
        let khac: Vec<&str> = ve[d.ma_moi.as_str()].iter().filter(|x| x.id != d.id).map(|x| x.ma_cu.as_str()).collect();
        if !khac.is_empty() {
            return Some(format!("Trùng ID mới với {}", khac.join(", ")));
        }
        let moi = d.ma_moi.to_uppercase();
        if let Some(t) = dang.get(&moi).filter(|t| t.id != d.id) {
            return Some(format!("ID này đang là của {}", t.ten));
        }
        let nay = bang.nay(&moi).to_uppercase();
        if nay != moi && nay != d.ma_cu.to_uppercase() {
            return Some(format!("ID này là ID cũ của {nay}"));
        }
        // ID cũ của chính thiết bị này thì dùng lại được
        (la.contains(&moi) && nay != d.ma_cu.to_uppercase()).then(|| "ID này đã có trong lịch sử hoặc của thiết bị đã ẩn".to_string())
    };
    doi.iter().filter_map(|d| xet(d).map(|m| (d.id, m))).collect()
}

/// Tên bỏ phần đánh số ("Bơm nước số 2", "Bơm nước 2" → "BOM NUOC").
fn ten_loai(ten: &str) -> String {
    let s: String = fold(ten).to_uppercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let tu: Vec<&str> = s.split_whitespace().collect();
    let so = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    tu.iter().enumerate().filter(|(i, w)| !so(w) && !(**w == "SO" && tu.get(i + 1).is_some_and(|n| so(n)))).map(|(_, w)| *w).collect::<Vec<_>>().join(" ")
}

/// Phần chữ của ID: `KT-DI-MPD`.
fn tien_to(tb: &Tb) -> String {
    let hoac = |s: String, thay: &str| if s.is_empty() { thay.to_string() } else { s };
    format!("{BO_PHAN}-{}-{}", hoac(chu_dau(&tb.nhom, 2), "CH"), hoac(chu_dau(&ten_loai(&tb.ten), 3), "TB"))
}

fn dung_mau(ma: &str, dau: &str) -> bool {
    ma.strip_prefix(dau).and_then(|s| s.strip_prefix('-')).is_some_and(|s| s.len() == 5 && s.bytes().all(|b| b.is_ascii_digit()))
}

/// ID gợi ý cho các thiết bị trong `chon` (theo thứ tự ID cũ). `da_co` = mọi ID không được dùng lại.
/// Thiết bị đã đúng mẫu thì bỏ qua; từng có ID đúng mẫu (đã trả lại như cũ) thì lấy lại ID đó.
pub fn goi_y(chon: &[&Tb], mut da_co: Vec<String>, bang: &BangMa) -> Vec<(Uuid, String)> {
    let mut ra = Vec::new();
    for tb in chon {
        let dau = tien_to(tb);
        if dung_mau(&tb.ma, &dau) {
            continue;
        }
        let ma = bang.moi_ma(&tb.ma).into_iter().find(|m| dung_mau(m, &dau)).unwrap_or_else(|| so_tiep(&dau, &da_co));
        da_co.push(ma.clone());
        ra.push((tb.id, ma));
    }
    ra
}

/// Hai loại tên khác nhau mà ra cùng phần chữ (Đèn mặt, Đèn moving → DM): nhắc để người dùng tự sửa (5b, 19/12/2026).
pub fn nhac(ds: &[Tb], doi: &[Doi]) -> HashMap<Uuid, String> {
    let ten: HashMap<Uuid, &Tb> = ds.iter().map(|t| (t.id, t)).collect();
    let mut theo: HashMap<&str, BTreeSet<(String, &str)>> = HashMap::new();
    let chu = |d: &Doi| d.ma_moi.rsplit_once('-').filter(|(_, so)| so.len() == 5 && so.bytes().all(|b| b.is_ascii_digit())).map(|x| x.0.len());
    let co: Vec<(&Doi, &str, String)> = doi.iter().filter(|d| d.ma_moi != d.ma_cu).filter_map(|d| Some((d, &d.ma_moi[..chu(d)?], ten_loai(&ten.get(&d.id)?.ten)))).collect();
    for (d, dau, loai) in &co {
        let o = theo.entry(dau).or_default();
        if !o.iter().any(|x| x.0 == *loai) {
            o.insert((loai.clone(), d.ten_cu.as_str()));
        }
    }
    co.iter()
        .filter_map(|(d, dau, loai)| theo[dau].iter().find(|x| x.0 != *loai).map(|x| (d.id, format!("Cùng chữ {dau} với {}", x.1))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tb(n: u8, ma: &str, ten: &str, nhom: &str) -> Tb {
        Tb { id: Uuid::from_bytes([n; 16]), ma: ma.into(), ten: ten.into(), nhom: nhom.into(), vi_tri: String::new() }
    }

    #[test]
    fn goi_y_theo_mau_da_chot() {
        let ds = [tb(1, "A1", "Máy phát điện", "Điện"), tb(2, "A2", "Bơm nước số 1", "Nước"), tb(3, "A3", "Bơm nước 2", "Nước"), tb(4, "A4", "Loa", "Âm thanh"), tb(5, "KT-NU-BN-00007", "Bơm nước số 7", "Nước"), tb(6, "A6", "123", "")];
        let da_co = ds.iter().map(|t| t.ma.clone()).collect();
        let ma: Vec<String> = goi_y(&ds.iter().collect::<Vec<_>>(), da_co, &BangMa::default()).into_iter().map(|x| x.1).collect();
        assert_eq!(ma, ["KT-DI-MPD-00001", "KT-NU-BN-00008", "KT-NU-BN-00009", "KT-AT-LOA-00001", "KT-CH-TB-00001"]);
    }

    #[test]
    fn goi_y_lay_lai_id_cua_chinh_no() {
        let ds = [tb(1, "A1", "Loa", "Điện"), tb(2, "A2", "Loa", "Điện")];
        let bang = BangMa::thu(&[("A2", "A2", "A2"), ("KT-DI-LOA-00002", "A2", "A2")]);
        let g = goi_y(&ds.iter().collect::<Vec<_>>(), vec!["KT-DI-LOA-00002".into()], &bang);
        assert_eq!(g.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["KT-DI-LOA-00003", "KT-DI-LOA-00002"]);
    }

    #[test]
    fn nhac_khi_hai_loai_cung_chu() {
        let ds = [tb(1, "A1", "Đèn mặt", "Điện"), tb(2, "A2", "Đèn moving 1", "Điện"), tb(3, "A3", "Bơm số 1", "Nước"), tb(4, "A4", "Bơm số 2", "Nước")];
        let g = goi_y(&ds.iter().collect::<Vec<_>>(), vec![], &BangMa::default());
        let doi: Vec<Doi> = ds.iter().zip(&g).filter_map(|(t, g)| doi_cua(t, &g.1, "")).collect();
        let n = nhac(&ds, &doi);
        assert_eq!(n.len(), 2);
        assert_eq!(n[&ds[0].id], "Cùng chữ KT-DI-DM với Đèn moving 1");
    }

    #[test]
    fn chan_id_trung() {
        let ds = [tb(1, "A1", "Một", "N"), tb(2, "A2", "Hai", "N"), tb(3, "A3", "Ba", "N")];
        let bang = BangMa::thu(&[("CU-2", "A2", "CU-2"), ("A2", "A2", "CU-2")]);
        let la = HashSet::from(["ẨN".to_string(), "LS-9".to_string(), "CU-2".to_string()]);
        let xet = |v: &[(usize, &str, &str)]| {
            let doi: Vec<Doi> = v.iter().filter_map(|(i, m, t)| doi_cua(&ds[*i], m, t)).collect();
            let l = loi(&ds, &doi, &bang, &la);
            v.iter().map(|(i, ..)| l.get(&ds[*i].id).cloned().unwrap_or_default()).collect::<Vec<_>>()
        };
        // Hai ID cũ về một ID mới: báo cả hai (3a)
        assert_eq!(xet(&[(0, "x1", ""), (1, "X1", "")]), ["Trùng ID mới với A2", "Trùng ID mới với A1"]);
        assert_eq!(xet(&[(0, "A2", "")]), ["ID này đang là của Hai"]);
        // Đổi vòng cũng bị chặn: A2 vẫn là ID cũ của thiết bị kia
        assert_eq!(xet(&[(0, "A2", ""), (1, "B2", "")])[0], "ID này đang là của Hai");
        assert_eq!(xet(&[(0, "CU-2", "")]), ["ID này là ID cũ của A2"]);
        assert_eq!(xet(&[(1, "CU-2", "")]), [""]);
        assert_eq!(xet(&[(0, "LS-9", "")]), ["ID này đã có trong lịch sử hoặc của thiết bị đã ẩn"]);
        assert!(xet(&[(0, "có dấu", "")])[0].starts_with("Mã thiết bị dài"));
        assert_eq!(xet(&[(0, "", "Tên mới")]), [""]);
        assert_eq!(doi_cua(&ds[0], " a1 ", "Một"), None);
    }
}
