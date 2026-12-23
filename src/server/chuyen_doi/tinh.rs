//! Từ các nguồn đã đọc và lựa chọn của người dùng, tính ra ô nào sẽ đổi. Không đọc, không ghi gì.

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;

use super::chu::{so, O};
use super::cot::{self, DU_CAN_CU};
use super::dong::{self, LyDo, Nhom};
use crate::server::sheets::column_letter;
use crate::tool::kieu::{Cach, Cap, CapXem, CauHinh, CauHinhPhu, CotMoi, Dich, DongSo, KhopXem, Loai, LocSo, NhomXem, OKhac, Quyet, SoXem, MOI_TRANG};

/// Một nguồn đã đọc. `luoi` gồm cả các dòng trước tiêu đề; mọi dòng cùng số ô.
#[derive(Debug, Clone, Default)]
pub struct Nguon {
    pub id: Uuid,
    pub loai: Loai,
    pub ten: String,
    pub dia_chi: serde_json::Value,
    pub tieu_de: usize,
    pub luoi: Vec<Vec<String>>,
}

impl Nguon {
    pub fn rong(&self) -> usize {
        self.luoi.first().map_or(0, Vec::len)
    }

    pub fn o(&self, dong: usize, cot: usize) -> &str {
        self.luoi.get(dong).and_then(|r| r.get(cot)).map_or("", String::as_str)
    }

    pub fn ten_cot(&self, j: usize) -> String {
        let t = self.o(self.tieu_de, j).split_whitespace().collect::<Vec<_>>().join(" ");
        if t.is_empty() { format!("Cột {}", column_letter(j)) } else { t }
    }

    /// Các dòng dữ liệu. Dòng chỉ có một ô (tên khu, tên nhóm) không phải một món.
    pub fn dong(&self) -> Vec<usize> {
        let can = self.rong().min(2);
        (self.tieu_de + 1..self.luoi.len()).filter(|&i| self.luoi[i].iter().filter(|c| !c.is_empty()).count() >= can.max(1)).collect()
    }

    fn bang(&self, dong: &[usize]) -> Vec<Vec<String>> {
        dong.iter().map(|&i| self.luoi[i].clone()).collect()
    }
}

/// Hai ô coi là cùng nội dung (khác hoa thường, dấu, cách viết số thì vẫn là một).
fn nhu_nhau(a: &str, b: &str) -> bool {
    a == b || {
        let (x, y) = (O::moi(a), O::moi(b));
        !x.trong() && !y.trong() && !x.khac_ma(&y) && x.giong(&y) >= 1.0
    }
}

/// Cặp cột app tự đề xuất cho một bảng dữ liệu.
pub fn de_xuat(chinh: &Nguon, phu: &Nguon) -> Vec<Cap> {
    cot::khop_cot(&chinh.bang(&chinh.dong()), &phu.bang(&phu.dong()))
        .into_iter()
        .filter(|k| k.nhan)
        .map(|k| Cap { chinh: k.chinh, phu: k.phu, nhan_dang: !k.so_luong, cach: Cach::OTrong })
        .collect()
}

fn cot_nhan_dang(cap: &[Cap]) -> Vec<(usize, usize)> {
    cap.iter().filter(|c| c.nhan_dang).map(|c| (c.chinh, c.phu)).collect()
}

pub fn xem_khop(chinh: &Nguon, phu: &Nguon, cap: &[Cap]) -> KhopXem {
    let (a, b) = (chinh.bang(&chinh.dong()), phu.bang(&phu.dong()));
    let diem = cot::moi_diem(&a, &b);
    let ra = cap
        .iter()
        .map(|c| {
            let d = diem.get(&(c.chinh, c.phu)).copied().unwrap_or(0.0);
            let nhi = diem.iter().filter(|((i, j), _)| (*i == c.chinh) != (*j == c.phu)).map(|x| *x.1).fold(0.0, f64::max);
            let co: HashSet<String> = b.iter().map(|r| O::moi(&r[c.phu]).chuan).filter(|s| !s.is_empty()).collect();
            let mut da = HashSet::new();
            let vi_du: Vec<&str> = a.iter().map(|r| r[c.chinh].as_str()).filter(|s| co.contains(&O::moi(s).chuan) && da.insert(*s)).take(3).collect();
            CapXem { cap: c.clone(), trung: (d * 100.0).round() as u32, chua_ro: nhi >= d - 0.1, vi_du: vi_du.join(" · ") }
        })
        .collect();
    let rieng = cot::nhan_ra_rieng(&a, &cot_nhan_dang(cap).iter().map(|c| c.0).collect::<Vec<_>>());
    KhopXem { cap: ra, nhan_ra: (rieng * 100.0).round() as u32, du: rieng >= DU_CAN_CU }
}

/// Kết quả so một bảng dữ liệu với bảng cần điền kết quả, số dòng là vị trí thật. `None` = các cột nhận dạng chưa đủ căn cứ.
pub fn so_sanh(chinh: &Nguon, phu: &Nguon, cap: &[Cap]) -> Option<Vec<dong::KetQua>> {
    let (da, db) = (chinh.dong(), phu.dong());
    let (a, b) = (chinh.bang(&da), phu.bang(&db));
    let nd = cot_nhan_dang(cap);
    if cot::nhan_ra_rieng(&a, &nd.iter().map(|c| c.0).collect::<Vec<_>>()) < DU_CAN_CU {
        return None;
    }
    let mut kq = dong::ghep(&a, &b, &nd);
    for k in &mut kq {
        k.phu = db[k.phu];
        k.chinh = k.chinh.map(|n| da[n]);
        k.goi_y.iter_mut().for_each(|g| g.0 = da[g.0]);
    }
    Some(kq)
}

/// Dòng chính của một dòng phụ sau khi tính quyết định của người dùng. `Err` = chưa duyệt.
fn dong_chot(k: &dong::KetQua, q: Option<&Quyet>) -> Result<Option<usize>, ()> {
    match (q, k.nhom) {
        (Some(Quyet::Cung(n)), _) => Ok(Some(*n)),
        (Some(Quyet::Khac), _) | (None, Nhom::Khac) => Ok(None),
        (None, Nhom::Giong) => Ok(k.chinh),
        (None, Nhom::GanGiong) => Err(()),
    }
}

fn ten_ly_do(l: &LyDo, ten: &dyn Fn(usize) -> String) -> String {
    match l {
        LyDo::KhacMa(k) => format!("Khác số, mã: {}", ten(*k)),
        LyDo::MotBenTrong(k) => format!("Một bên trống: {}", ten(*k)),
        LyDo::KhacChu(k, _) => format!("Khác chữ: {}", ten(*k)),
        LyDo::CoDongGanBang => "Có dòng khác giống gần bằng".into(),
        LyDo::HaiDongCungNhan => "Hai dòng cùng khớp một dòng".into(),
    }
}

/// Cột dùng làm tên gọi của dòng: cột nhận dạng có nhiều chữ nhất.
fn cot_ten(n: &Nguon, cot: &[usize]) -> usize {
    let dong = n.dong();
    let dai = |j: usize| dong.iter().take(200).map(|&i| n.o(i, j).split_whitespace().count()).sum::<usize>();
    cot.iter().copied().rev().max_by_key(|&j| dai(j)).unwrap_or(0)
}

pub fn xem_so(chinh: &Nguon, phu: &Nguon, ch: &CauHinhPhu, l: &LocSo) -> SoXem {
    let cap = ch.cap.clone().unwrap_or_default();
    let Some(kq) = so_sanh(chinh, phu, &cap) else { return SoXem::default() };
    let nd = cot_nhan_dang(&cap);
    let ten = |k: usize| chinh.ten_cot(nd[k].0);
    let la_phu = |k: &dong::KetQua| ch.quyet.get(&k.phu).map_or(k.nhom == Nhom::Khac, |q| *q == Quyet::Khac);
    let co: HashSet<usize> = kq.iter().filter_map(|k| match dong_chot(k, ch.quyet.get(&k.phu)) { Ok(n) => n, Err(()) => k.chinh }).collect();
    let le: Vec<usize> = chinh.dong().into_iter().filter(|i| !co.contains(i)).collect();
    let dem_nhom = |n: Nhom| kq.iter().filter(|k| k.nhom == n).count();
    let dem = [dem_nhom(Nhom::Giong), dem_nhom(Nhom::GanGiong), kq.iter().filter(|k| la_phu(k)).count(), le.len()];
    let chua_duyet = kq.iter().filter(|k| dong_chot(k, ch.quyet.get(&k.phu)).is_err()).count();
    let mut ly_do: Vec<String> = kq.iter().filter(|k| k.nhom == Nhom::GanGiong).flat_map(|k| k.ly_do.iter().map(|x| ten_ly_do(x, &ten))).collect::<HashSet<_>>().into_iter().collect();
    ly_do.sort();

    // Cột nhận dạng trước, cột chỉ báo lệch sau
    let mut xep = cap.clone();
    xep.sort_by_key(|c| !c.nhan_dang);
    let ngu = |n: &Nguon, d: usize, j: &dyn Fn(&Cap) -> usize| xep.iter().map(|c| n.o(d, j(c)).to_string()).collect::<Vec<_>>();
    let ct = cot_ten(chinh, &nd.iter().map(|c| c.0).collect::<Vec<_>>());
    let bo = l.trang.max(1).saturating_sub(1).saturating_mul(MOI_TRANG);
    let (tong, dong) = if l.nhom == NhomXem::ChiChinh {
        (le.len(), le.iter().skip(bo).take(MOI_TRANG).map(|&d| DongSo { dong_chinh: Some(d), chinh: ngu(chinh, d, &|c| c.chinh), ..Default::default() }).collect())
    } else {
        let loc: Vec<&dong::KetQua> = kq
            .iter()
            .filter(|k| match l.nhom {
                NhomXem::Giong => k.nhom == Nhom::Giong,
                NhomXem::GanGiong => k.nhom == Nhom::GanGiong && (l.ly_do.is_empty() || k.ly_do.iter().any(|x| ten_ly_do(x, &ten) == l.ly_do)),
                _ => la_phu(k),
            })
            .collect();
        let dong = loc
            .iter()
            .skip(bo)
            .take(MOI_TRANG)
            .map(|k| {
                let q = ch.quyet.get(&k.phu).copied();
                let n = match q {
                    Some(Quyet::Cung(n)) => Some(n),
                    _ => k.chinh,
                };
                let (a, b) = (n.map(|d| ngu(chinh, d, &|c| c.chinh)).unwrap_or_default(), ngu(phu, k.phu, &|c| c.phu));
                DongSo {
                    dong_phu: Some(k.phu),
                    dong_chinh: n,
                    khac: a.iter().zip(&b).map(|(x, y)| !nhu_nhau(x, y)).collect(),
                    ly_do: k.ly_do.iter().map(|x| ten_ly_do(x, &ten)).collect(),
                    quyet: q,
                    them: ch.them.contains(&k.phu),
                    goi_y: k.goi_y.iter().map(|g| (g.0, format!("{} (dòng {})", chinh.o(g.0, ct), g.0 + 1), (g.1 * 100.0).round() as u32)).collect(),
                    chinh: a,
                    phu: b,
                }
            })
            .collect();
        (loc.len(), dong)
    };
    let cot = xep.iter().map(|c| { let (a, b) = (chinh.ten_cot(c.chinh), phu.ten_cot(c.phu)); if a == b { a } else { format!("{a} / {b}") } }).collect();
    SoXem { dem, chua_duyet, ly_do, tong, cot, dong, du: true }
}

/// Các dòng gần giống chưa duyệt có lý do này (rỗng = mọi lý do): (dòng phụ, dòng chính).
pub fn chua_duyet(chinh: &Nguon, phu: &Nguon, ch: &CauHinhPhu, ly_do: &str) -> Vec<(usize, usize)> {
    let cap = ch.cap.clone().unwrap_or_default();
    let nd = cot_nhan_dang(&cap);
    let ten = |k: usize| chinh.ten_cot(nd[k].0);
    so_sanh(chinh, phu, &cap)
        .unwrap_or_default()
        .iter()
        .filter(|k| k.nhom == Nhom::GanGiong && !ch.quyet.contains_key(&k.phu) && (ly_do.is_empty() || k.ly_do.iter().any(|x| ten_ly_do(x, &ten) == ly_do)))
        .filter_map(|k| Some((k.phu, k.chinh?)))
        .collect()
}

/// Mọi dòng chỉ có ở bảng dữ liệu.
pub fn chi_o_phu(chinh: &Nguon, phu: &Nguon, ch: &CauHinhPhu) -> Vec<usize> {
    let kq = so_sanh(chinh, phu, ch.cap.as_deref().unwrap_or_default()).unwrap_or_default();
    kq.iter().filter(|k| dong_chot(k, ch.quyet.get(&k.phu)) == Ok(None)).map(|k| k.phu).collect()
}

/// Một ô, hoặc cả một dòng mới (`cot` = `None`), sẽ ghi vào một nguồn.
#[derive(Debug, Clone, PartialEq)]
pub struct Doi {
    pub nguon: Uuid,
    pub dong: usize,
    pub cot: Option<usize>,
    pub ten_dong: String,
    pub ten_cot: String,
    pub truoc: String,
    pub sau: String,
    pub ca_dong: Vec<String>,
    pub do_dau: String,
    /// Các ô nhận dạng của dòng trước khi ghi, để biết dòng chưa bị dời chỗ
    pub khoa: Vec<(usize, String)>,
}

#[derive(Debug, Default)]
pub struct Ke {
    pub doi: Vec<Doi>,
    pub o: Vec<OKhac>,
    /// (bảng dữ liệu, cặp cột, số ô bảng cần điền kết quả sẽ đổi)
    pub cot: Vec<(Uuid, Cap, usize)>,
    pub chua_duyet: usize,
    /// Bảng dữ liệu chưa so được
    pub chua_so: Vec<String>,
}

impl Ke {
    pub fn dem(&self, nguon: Uuid) -> usize {
        self.doi.iter().filter(|d| d.nguon == nguon && d.cot.is_some()).count()
    }
    pub fn them(&self) -> usize {
        self.doi.iter().filter(|d| d.cot.is_none()).count()
    }
}

pub fn ke_hoach(nguon: &[Nguon], ch: &CauHinh) -> Ke {
    let mut ke = Ke::default();
    let Some(chinh) = nguon.iter().find(|n| n.id.to_string() == ch.chinh) else { return ke };
    let khong = CauHinhPhu::default();
    let tay: HashMap<(usize, usize), &String> = ch.sua_tay.iter().map(|(d, c, s)| ((*d, *c), s)).collect();
    // Nội dung mới của bảng cần điền kết quả: (dòng, cột) → (nội dung, lấy từ đâu)
    let mut moi: HashMap<(usize, usize), (String, String)> = HashMap::new();
    let mut ghep: Vec<(&Nguon, &CauHinhPhu, Vec<Cap>, Vec<(usize, usize)>)> = Vec::new();
    let mut them: Vec<Doi> = Vec::new();
    let mut nhan_chinh: Vec<usize> = Vec::new();
    for phu in nguon.iter().filter(|n| n.id != chinh.id) {
        let c = ch.phu.get(&phu.id.to_string()).unwrap_or(&khong);
        let cap = c.cap.clone().unwrap_or_default();
        let Some(kq) = so_sanh(chinh, phu, &cap) else {
            ke.chua_so.push(phu.ten.clone());
            continue;
        };
        let mut dem = vec![0; cap.len()];
        let nd = cot_nhan_dang(&cap);
        nhan_chinh.extend(nd.iter().map(|x| x.0));
        let ct = cot_ten(phu, &nd.iter().map(|x| x.1).collect::<Vec<_>>());
        let mut cung = Vec::new();
        for k in &kq {
            let n = match dong_chot(k, c.quyet.get(&k.phu)) {
                Err(()) => {
                    ke.chua_duyet += 1;
                    continue;
                }
                Ok(Some(n)) if n < chinh.luoi.len() => n,
                Ok(Some(_)) => continue,
                Ok(None) => {
                    if c.them.contains(&k.phu) {
                        let mut r = vec![String::new(); chinh.rong()];
                        cap.iter().for_each(|x| r[x.chinh] = phu.o(k.phu, x.phu).to_string());
                        them.push(Doi { nguon: chinh.id, dong: chinh.luoi.len() + them.len(), cot: None, ten_dong: phu.o(k.phu, ct).into(), ten_cot: "Cả dòng".into(), truoc: String::new(), sau: "Thêm mới".into(), ca_dong: r, do_dau: format!("Lấy từ {}", phu.ten), khoa: vec![] });
                    }
                    continue;
                }
            };
            cung.push((n, k.phu));
            for (i, x) in cap.iter().enumerate() {
                let y = phu.o(k.phu, x.phu);
                let nay = moi.get(&(n, x.chinh)).map_or(chinh.o(n, x.chinh), |m| m.0.as_str());
                let lay = !y.is_empty() && match x.cach {
                    Cach::GiuChinh => false,
                    Cach::OTrong => nay.is_empty(),
                    Cach::LayPhu => !nhu_nhau(nay, y),
                };
                if lay {
                    moi.insert((n, x.chinh), (y.to_string(), format!("Lấy từ {}", phu.ten)));
                    dem[i] += 1;
                }
            }
        }
        ke.cot.extend(cap.iter().cloned().zip(dem).map(|(x, d)| (phu.id, x, d)));
        ghep.push((phu, c, cap, cung));
    }
    for ((d, c), s) in &tay {
        moi.insert((*d, *c), (s.trim().to_string(), "Sửa tay".into()));
    }
    let cuoi = |d: usize, c: usize| moi.get(&(d, c)).map_or(chinh.o(d, c), |m| m.0.as_str());
    nhan_chinh.sort_unstable();
    nhan_chinh.dedup();
    let ct = cot_ten(chinh, &nhan_chinh);
    let khoa = |n: &Nguon, d: usize, cot: &[usize]| cot.iter().map(|&j| (j, n.o(d, j).to_string())).collect::<Vec<_>>();

    let mut o_moi: Vec<_> = moi.iter().filter(|((d, c), m)| *d < chinh.luoi.len() && *c < chinh.rong() && chinh.o(*d, *c) != m.0).collect();
    o_moi.sort_by_key(|x| *x.0);
    for ((d, c), (s, tu)) in o_moi {
        ke.doi.push(Doi { nguon: chinh.id, dong: *d, cot: Some(*c), ten_dong: chinh.o(*d, ct).into(), ten_cot: chinh.ten_cot(*c), truoc: chinh.o(*d, *c).into(), sau: s.clone(), ca_dong: vec![], do_dau: tu.clone(), khoa: khoa(chinh, *d, &nhan_chinh) });
    }
    for (phu, c, cap, cung) in &ghep {
        let nd: Vec<usize> = cot_nhan_dang(cap).iter().map(|x| x.1).collect();
        for &(n, p) in cung {
            for x in cap {
                let (a, y, z) = (chinh.o(n, x.chinh), phu.o(p, x.phu), cuoi(n, x.chinh));
                let sua_tay = tay.contains_key(&(n, x.chinh));
                let lech = if sua_tay { z != y } else { !nhu_nhau(z, y) };
                let theo = c.sua_theo && lech && !z.is_empty();
                if theo {
                    ke.doi.push(Doi { nguon: phu.id, dong: p, cot: Some(x.phu), ten_dong: chinh.o(n, ct).into(), ten_cot: phu.ten_cot(x.phu), truoc: y.into(), sau: z.into(), ca_dong: vec![], do_dau: "Sửa theo kết quả".into(), khoa: khoa(phu, p, &nd) });
                }
                if sua_tay || !nhu_nhau(a, y) {
                    ke.o.push(OKhac { dong: n, cot: x.chinh, ten_dong: chinh.o(n, ct).into(), ten_cot: chinh.ten_cot(x.chinh), ten_phu: phu.ten.clone(), chinh: a.into(), phu: y.into(), se_thanh: z.into(), sua_tay, phu_theo: theo });
                }
            }
        }
    }
    ke.doi.extend(them);
    ke
}

/// Các cột app đề xuất cho bảng mới: đúng các cột của bảng cần điền kết quả, cột trống thì không chọn sẵn.
pub fn cot_moi(chinh: &Nguon) -> Vec<CotMoi> {
    let dong = chinh.dong();
    (0..chinh.rong())
        .map(|j| {
            let co: Vec<&str> = dong.iter().map(|&i| chinh.o(i, j)).filter(|s| !s.is_empty()).collect();
            let la_so = !co.is_empty() && co.iter().all(|s| so(s).is_some());
            CotMoi { cot: j, ten: chinh.ten_cot(j), la_so, tao: !co.is_empty(), vi_du: co.first().map(|s| s.chars().take(60).collect()).unwrap_or_default() }
        })
        .collect()
}

/// Tạo bảng mới hoặc xuất file thì bảng kết quả có thêm các cột đã tích ở bảng dữ liệu: nối thành cột trống ở cuối bảng cần điền kết quả rồi
/// điền từ bảng dữ liệu như các cặp cột khác. Bảng cần điền kết quả là file Excel cũng vậy, vì kết quả luôn là file mới. Ghi thẳng vào bảng cần điền kết quả thì không thêm cột (người dùng chốt: không thêm cột ở Sheet).
/// `ch.cot_moi` trả về đủ mọi cột của bảng kết quả.
pub fn mo_rong(nguon: &mut [Nguon], ch: &mut CauHinh) {
    let Some(i) = nguon.iter().position(|n| n.id.to_string() == ch.chinh).filter(|&i| ch.dich != Dich::BangChinh || nguon[i].loai == Loai::Excel) else { return };
    let mut cot = cot_moi(&nguon[i]);
    let goc = nguon[i].rong();
    let mut ten: Vec<String> = cot.iter().map(|c| c.ten.clone()).collect();
    for p in nguon.iter().filter(|n| n.id != nguon[i].id) {
        let Some(c) = ch.phu.get_mut(&p.id.to_string()) else { continue };
        let cua_phu = cot_moi(p);
        for &j in c.lay_them.iter().filter(|j| **j < p.rong()) {
            let mut x = CotMoi { cot: ten.len(), tao: true, ..cua_phu[j].clone() };
            if ten.iter().any(|t| t.to_lowercase() == x.ten.to_lowercase()) {
                x.ten = format!("{} ({})", x.ten, p.ten);
            }
            c.cap.get_or_insert_default().push(Cap { chinh: x.cot, phu: j, nhan_dang: false, cach: Cach::LayPhu });
            ten.push(x.ten.clone());
            cot.push(x);
        }
    }
    let n = &mut nguon[i];
    n.luoi.iter_mut().for_each(|r| r.resize(ten.len(), String::new()));
    if let Some(r) = n.luoi.get_mut(n.tieu_de) {
        r[goc..].clone_from_slice(&ten[goc..]);
    }
    // Giữ tên và lựa chọn người dùng đã sửa
    for c in ch.cot_moi.iter().flatten() {
        if let Some(x) = cot.get_mut(c.cot) {
            *x = c.clone();
        }
    }
    ch.cot_moi = Some(cot);
}

/// Nội dung một nguồn sau khi áp các thay đổi (để xuất file hoặc tạo bảng mới): dòng tiêu đề rồi các dòng dữ liệu.
pub fn sau_khi_doi<'a>(n: &Nguon, doi: impl Iterator<Item = &'a Doi>) -> Vec<Vec<String>> {
    let mut luoi = n.luoi.clone();
    let mut them = Vec::new();
    for d in doi.filter(|d| d.nguon == n.id) {
        match d.cot {
            Some(c) => {
                if let Some(o) = luoi.get_mut(d.dong).and_then(|r| r.get_mut(c)) {
                    *o = d.sau.clone();
                }
            }
            None => them.push(d.ca_dong.clone()),
        }
    }
    let mut ra = vec![(0..n.rong()).map(|j| n.ten_cot(j)).collect()];
    ra.extend(luoi.into_iter().skip(n.tieu_de + 1).filter(|r| r.iter().any(|c| !c.is_empty())));
    ra.extend(them);
    ra
}

/// Vì sao chưa chạy được (rỗng = chạy được).
pub fn chan(nguon: &[Nguon], ch: &CauHinh, ke: &Ke, khong_ghi: impl Fn(&Nguon) -> String) -> String {
    let Some(chinh) = nguon.iter().find(|n| n.id.to_string() == ch.chinh) else { return "Chưa chọn bảng cần điền kết quả.".into() };
    if ch.dich == Dich::BangMoi {
        if ch.ten_bang_moi.trim().is_empty() {
            return "Nhập tên bảng mới.".into();
        }
        let cot = ch.cot_moi.clone().unwrap_or_else(|| cot_moi(chinh));
        let chon: Vec<String> = cot.iter().filter(|c| c.tao).map(|c| c.ten.trim().to_lowercase()).collect();
        if chon.is_empty() {
            return "Chọn ít nhất một cột.".into();
        }
        if chon.iter().any(String::is_empty) {
            return "Có cột chưa có tên.".into();
        }
        if chon.iter().collect::<HashSet<_>>().len() < chon.len() {
            return "Có hai cột trùng tên.".into();
        }
    }
    if ch.dich == Dich::File {
        return String::new();
    }
    let bo_chinh = ch.dich == Dich::BangMoi;
    for n in nguon.iter().filter(|n| ke.doi.iter().any(|d| d.nguon == n.id) && !(bo_chinh && n.id == chinh.id)) {
        let l = khong_ghi(n);
        if !l.is_empty() {
            return format!("{}: {l}", n.ten);
        }
    }
    if ke.doi.is_empty() && !bo_chinh { "Chưa có ô nào sẽ đổi.".into() } else { String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lay_them_cot_chi_khi_tao_bang_moi_hoac_xuat_file() {
        let a = n(1, "Kho", 0, &[&["TÊN", "SL"], &["Quạt hút mái", "2"], &["Máy bơm nước", "4"], &["Tủ điện tổng", "1"]]);
        let b = n(2, "Bảo trì", 0, &[&["Tên", "Ngày bảo trì", "SL"], &["Quạt hút mái", "05/03/2026", "9"], &["Máy bơm nước", "", "9"], &["Loa kéo di động", "07/08/2026", "3"]]);
        let c = CauHinhPhu { cap: Some(vec![Cap { nhan_dang: true, ..Default::default() }]), them: [3].into(), lay_them: [1, 2].into(), ..Default::default() };
        let goc = CauHinh { chinh: a.id.to_string(), phu: [(b.id.to_string(), c)].into(), ..Default::default() };
        let chay = |dich| {
            let (mut ds, mut ch) = (vec![a.clone(), b.clone()], CauHinh { dich, ..goc.clone() });
            mo_rong(&mut ds, &mut ch);
            let k = ke_hoach(&ds, &ch);
            sau_khi_doi(&ds[0], k.doi.iter()).into_iter().map(|r| r.join("|")).collect::<Vec<_>>()
        };
        assert_eq!(chay(Dich::BangChinh), ["TÊN|SL", "Quạt hút mái|2", "Máy bơm nước|4", "Tủ điện tổng|1", "Loa kéo di động|"]);
        let mong = ["TÊN|SL|Ngày bảo trì|SL (Bảo trì)", "Quạt hút mái|2|05/03/2026|9", "Máy bơm nước|4||9", "Tủ điện tổng|1||", "Loa kéo di động||07/08/2026|3"];
        assert_eq!(chay(Dich::File), mong);
        let (mut ds, mut ch) = (vec![Nguon { loai: Loai::Excel, ..a.clone() }, b.clone()], goc.clone());
        mo_rong(&mut ds, &mut ch);
        assert_eq!(ds[0].rong(), 4, "bảng cần điền kết quả là Excel: kết quả là file mới nên có cột thêm");
        assert_eq!(chay(Dich::BangMoi), mong);
    }

    fn n(id: u128, ten: &str, tieu_de: usize, r: &[&[&str]]) -> Nguon {
        Nguon { id: Uuid::from_u128(id), ten: ten.into(), tieu_de, luoi: r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect(), ..Default::default() }
    }
    fn chinh() -> Nguon {
        n(1, "Danh mục", 0, &[&["TÊN", "QUY CÁCH", "SL"], &["Đèn Beam 350W", "Beam 380w", "2"], &["Tủ hậu cần gỗ", "", "1"], &["Quạt hút mái", "380V", "4"], &["Bàn cắt gạch", "THT 578004", "1"]])
    }
    fn phu() -> Nguon {
        n(2, "Kiểm kê", 1, &[&["PHIẾU", "", ""], &["Số", "Hạng mục", "Quy cách"], &["5", "Đèn Beam 380W", "Beam 380w"], &["1", "Tủ hậu cần gỗ", "Tủ gỗ AV"], &["4", "QUAT HUT MAI", "380v"], &["KHU B", "", ""], &["3", "Máy phun tuyết", "1500w"]])
    }
    fn cap(cach: Cach) -> Vec<Cap> {
        vec![Cap { chinh: 0, phu: 1, nhan_dang: true, cach: Cach::GiuChinh }, Cap { chinh: 1, phu: 2, nhan_dang: true, cach: Cach::OTrong }, Cap { chinh: 2, phu: 0, nhan_dang: false, cach }]
    }
    fn cau(cach: Cach) -> CauHinh {
        let p = CauHinhPhu { cap: Some(cap(cach)), ..Default::default() };
        CauHinh { chinh: chinh().id.to_string(), phu: [(phu().id.to_string(), p)].into(), ..Default::default() }
    }
    fn sua(k: &Ke) -> Vec<(u128, usize, Option<usize>, &str, &str)> {
        k.doi.iter().map(|d| (d.nguon.as_u128(), d.dong, d.cot, d.truoc.as_str(), d.sau.as_str())).collect()
    }

    #[test]
    fn chua_duyet_thi_khong_dien() {
        let k = ke_hoach(&[chinh(), phu()], &cau(Cach::LayPhu));
        assert_eq!(k.chua_duyet, 2, "đèn beam khác số, tủ một bên trống");
        assert!(k.doi.is_empty(), "{:?}", sua(&k));
    }

    #[test]
    fn duyet_roi_thi_dien_theo_cach_tung_cot() {
        let mut c = cau(Cach::LayPhu);
        let p = c.phu.values_mut().next().unwrap();
        p.quyet = [(2, Quyet::Cung(1)), (3, Quyet::Cung(2))].into();
        p.them = [6].into();
        let k = ke_hoach(&[chinh(), phu()], &c);
        // Tên giữ bảng cần điền kết quả, quy cách chỉ điền ô trống, số lượng lấy bảng dữ liệu
        assert_eq!(sua(&k), vec![(1, 1, Some(2), "2", "5"), (1, 2, Some(1), "", "Tủ gỗ AV"), (1, 5, None, "", "Thêm mới")]);
        assert_eq!(k.doi[2].ca_dong, vec!["Máy phun tuyết", "1500w", "3"]);
        assert_eq!(sau_khi_doi(&chinh(), k.doi.iter()).len(), 6);
        // Khác món thì thành dòng chỉ có ở bảng dữ liệu
        c.phu.values_mut().next().unwrap().quyet.insert(2, Quyet::Khac);
        assert_eq!(chi_o_phu(&chinh(), &phu(), c.phu.values().next().unwrap()), vec![2, 6]);
    }

    #[test]
    fn sua_tay_va_bang_phu_theo_hay_khong() {
        let mut c = cau(Cach::GiuChinh);
        c.phu.values_mut().next().unwrap().quyet = [(2, Quyet::Cung(1))].into();
        c.sua_tay = vec![(1, 0, "Đèn Beam 380W BSW".into())];
        let k = ke_hoach(&[chinh(), phu()], &c);
        assert_eq!(sua(&k), vec![(1, 1, Some(0), "Đèn Beam 350W", "Đèn Beam 380W BSW")], "Không: bảng dữ liệu giữ nguyên");
        c.phu.values_mut().next().unwrap().sua_theo = true;
        let k = ke_hoach(&[chinh(), phu()], &c);
        assert_eq!(sua(&k)[1..], [(2, 2, Some(1), "Đèn Beam 380W", "Đèn Beam 380W BSW"), (2, 2, Some(0), "5", "2")], "Có: sửa theo, chỉ khác hoa thường thì thôi");
        assert_eq!(k.doi[1].khoa, vec![(1, "Đèn Beam 380W".into()), (2, "Beam 380w".into())]);
        assert!(k.o.iter().any(|o| o.sua_tay && o.phu_theo));
    }

    #[test]
    fn ba_nhom_va_dong_ten_khu_khong_tinh() {
        let c = cau(Cach::GiuChinh);
        let x = xem_so(&chinh(), &phu(), c.phu.values().next().unwrap(), &LocSo::default());
        assert_eq!((x.dem, x.chua_duyet, x.tong), ([1, 2, 1, 1], 2, 2));
        assert_eq!(x.dong[0].khac, vec![true, false, true]);
        assert_eq!(chua_duyet(&chinh(), &phu(), c.phu.values().next().unwrap(), "").len(), 2);
        assert_eq!(xem_so(&chinh(), &phu(), &CauHinhPhu::default(), &LocSo::default()), SoXem::default());
    }

    #[test]
    fn bang_moi_dung_cot_cua_nguon() {
        let c = cot_moi(&chinh());
        assert_eq!(c.iter().map(|c| (c.ten.as_str(), c.la_so)).collect::<Vec<_>>(), vec![("TÊN", false), ("QUY CÁCH", false), ("SL", true)]);
        let mut ch = cau(Cach::GiuChinh);
        ch.dich = Dich::BangMoi;
        let k = ke_hoach(&[chinh(), phu()], &ch);
        let hoi = |ch: &CauHinh| chan(&[chinh(), phu()], ch, &k, |_| "không ghi được".into());
        assert_eq!(hoi(&ch), "Nhập tên bảng mới.");
        ch.ten_bang_moi = "Tài sản".into();
        assert_eq!(hoi(&ch), "");
        ch.cot_moi = Some(vec![CotMoi { ten: "A".into(), tao: true, ..Default::default() }, CotMoi { ten: " a".into(), tao: true, ..Default::default() }]);
        assert_eq!(hoi(&ch), "Có hai cột trùng tên.");
    }
}
