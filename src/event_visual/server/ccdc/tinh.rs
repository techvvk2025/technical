//! LOGIC (hàm thuần, không đọc database): tính số thiết bị cần cho tiệc của thẻ "Số lượng thiết bị dùng cho tiệc".
//!
//! Quy tắc (lich-tiec.md, CHECKS-CC-DC, chốt 19/12/2026):
//! - Số khách = khách đảm bảo (ô 10) + khách dự phòng (ô 11) (1b). Loại sự kiện khớp nguyên chữ, không phân biệt hoa
//!   thường (2a). Dòng tiêu chuẩn tìm theo số line + loại sự kiện + số khách (c), trong đúng bộ phận.
//! - Số line: "N LINE(S)" trong ô Vị trí; không có thì bảng sảnh (GRAND FELIX = 9 cố định, sảnh khác nhập tay).
//! - 8h, 11h là sáng; 18h là chiều (3a).
//! - Bảng thu gọn (20/12/2026): Ngày = Sáng + Chiều (5.2a); Tuần, Tháng lấy ngày dùng nhiều nhất trong kỳ (5.3a).
//! - Dự phòng %: chỉ thiết bị có tích "Cộng dự phòng %"; số lẻ làm tròn lên (5a).
//! - Sân khấu, catwalk: số tấm app đã tính từ BEO và layout (7a, `stage_info::compute`), không lấy từ bảng tiêu chuẩn.
//! - Tiệc không tìm được dòng tiêu chuẩn của một bộ phận: không tính tiệc đó cho bộ phận đó, ghi vào thông báo (2b).

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::types::Uuid;

use super::super::matching::{fold, parse_hall};
use crate::event_visual::api::ccdc::{CotCcdc, HangCcdc, ThieuCcdc, TiecCcdc};

/// Sảnh có số line cố định (bảng sảnh, ô 14).
pub const SANH_CO_DINH: [(&str, i32); 1] = [("GRAND FELIX", 9)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NguonSo {
    TieuChuan,
    SanKhauLon,
    SanKhauNho,
    CatwalkLon,
    CatwalkNho,
}

impl NguonSo {
    pub fn from_db(s: &str) -> Self {
        match s {
            "san_khau_lon" => NguonSo::SanKhauLon,
            "san_khau_nho" => NguonSo::SanKhauNho,
            "catwalk_lon" => NguonSo::CatwalkLon,
            "catwalk_nho" => NguonSo::CatwalkNho,
            _ => NguonSo::TieuChuan,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ThietBi {
    pub an_id: Uuid,
    pub ten: String,
    pub bo_phan: String,
    pub nguon_so: NguonSo,
    pub co_trong_kho: i32,
    pub cong_du_phong: bool,
    pub hien: bool,
}

#[derive(Clone, Debug)]
pub struct TieuChuan {
    pub an_id: Uuid,
    pub bo_phan: String,
    pub loai_su_kien: String,
    pub so_line: i32,
    pub khach_tu: i32,
    pub khach_den: i32,
    pub du_phong: i32,
    pub so_luong: HashMap<Uuid, i32>,
}

/// Số tấm 1,2×2,4 (lớn) và 1,2×1,2 (nhỏ) của sân khấu và catwalk.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tam {
    pub san_khau_lon: u32,
    pub san_khau_nho: u32,
    pub catwalk_lon: u32,
    pub catwalk_nho: u32,
}

#[derive(Clone, Debug)]
pub struct Tiec {
    pub id: i64,
    pub ngay: NaiveDate,
    pub slot: i32,
    pub ten: String,
    pub loai: String,
    pub vi_tri: String,
    /// Khách đảm bảo + khách dự phòng; `None` = BEO chưa có cả hai ô.
    pub khach: Option<i32>,
    pub tam: Tam,
}

impl Tiec {
    pub fn sang(&self) -> bool {
        la_sang(self.slot)
    }
}

/// 8h và 11h là buổi sáng, 18h là buổi chiều (3a).
pub fn la_sang(slot: i32) -> bool {
    slot < 14
}

/// Số khách để tìm dòng tiêu chuẩn: đảm bảo + dự phòng (1b); không có ô nào thì `None`.
pub fn so_khach(dam_bao: Option<i32>, du_phong: Option<i32>) -> Option<i32> {
    match (dam_bao, du_phong) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(0) + b.unwrap_or(0)),
    }
}

/// "NORA 3 - 4 LINES - TẦNG 2" → 4; "FELIX 3 2 LINE" → 2.
pub fn so_line_trong_vi_tri(vi_tri: &str) -> Option<i32> {
    let up: Vec<char> = vi_tri.to_uppercase().chars().collect();
    let word: Vec<char> = "LINE".chars().collect();
    for i in 0..up.len().saturating_sub(3) {
        if up[i..i + 4] != word[..] {
            continue;
        }
        // sau LINE / LINES không được là chữ hay số
        let mut end = i + 4;
        if up.get(end) == Some(&'S') {
            end += 1;
        }
        if up.get(end).is_some_and(|c| c.is_alphanumeric()) {
            continue;
        }
        // trước LINE: khoảng trắng rồi các chữ số
        let mut j = i;
        while j > 0 && up[j - 1] == ' ' {
            j -= 1;
        }
        let stop = j;
        while j > 0 && up[j - 1].is_ascii_digit() {
            j -= 1;
        }
        if j == stop || (j > 0 && up[j - 1].is_alphanumeric()) {
            continue;
        }
        if let Ok(n) = up[j..stop].iter().collect::<String>().parse() {
            return Some(n);
        }
    }
    None
}

/// Số line theo bảng sảnh: tên sảnh (bỏ dấu, không phân biệt hoa thường) nằm trong ô Vị trí, tên dài nhất thắng
/// (GRAND FELIX thắng FELIX). `sanh` = các sảnh nhập tay; GRAND FELIX luôn có.
pub fn so_line_theo_sanh(vi_tri: &str, sanh: &[(String, i32)]) -> Option<i32> {
    let vt = format!(" {} ", fold(vi_tri));
    let mut best: Option<(usize, i32)> = None;
    let fixed = SANH_CO_DINH.iter().map(|(t, n)| (t.to_string(), *n));
    for (ten, n) in fixed.chain(sanh.iter().cloned()) {
        let t = fold(&ten);
        if t.is_empty() || !vt.contains(&format!(" {t} ")) {
            continue;
        }
        if best.is_none_or(|(len, _)| t.len() > len) {
            best = Some((t.len(), n));
        }
    }
    best.map(|(_, n)| n)
}

pub fn so_line(vi_tri: &str, sanh: &[(String, i32)]) -> Option<i32> {
    so_line_trong_vi_tri(vi_tri).or_else(|| so_line_theo_sanh(vi_tri, sanh))
}

/// Vì sao không tìm được dòng tiêu chuẩn.
#[derive(Clone, Debug, PartialEq)]
pub enum Thieu {
    LoaiSuKien,
    SoKhach,
    SoLine,
    Dong { so_line: i32, khach: i32 },
}

impl Thieu {
    pub fn cau(&self) -> String {
        match self {
            Thieu::LoaiSuKien => "chưa có loại sự kiện này".to_string(),
            Thieu::SoKhach => "BEO chưa có số khách".to_string(),
            Thieu::SoLine => "chưa có số line của sảnh".to_string(),
            Thieu::Dong { so_line, khach } => format!("chưa có dòng {so_line} line, {khach} khách"),
        }
    }
}

fn cung_chu(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Dòng tiêu chuẩn của bộ phận `bo_phan` cho tiệc: cùng loại sự kiện (2a), cùng số line, số khách trong khoảng.
pub fn tim_dong<'a>(tc: &'a [TieuChuan], bo_phan: &str, loai: &str, line: Option<i32>, khach: Option<i32>) -> Result<&'a TieuChuan, Thieu> {
    let cung_loai: Vec<&TieuChuan> = tc.iter().filter(|d| d.bo_phan == bo_phan && cung_chu(&d.loai_su_kien, loai)).collect();
    if loai.trim().is_empty() || cung_loai.is_empty() {
        return Err(Thieu::LoaiSuKien);
    }
    let khach = khach.ok_or(Thieu::SoKhach)?;
    let line = line.ok_or(Thieu::SoLine)?;
    cung_loai
        .into_iter()
        .find(|d| d.so_line == line && d.khach_tu <= khach && khach <= d.khach_den)
        .ok_or(Thieu::Dong { so_line: line, khach })
}

/// Cộng dự phòng `phan_tram` %, số lẻ làm tròn lên (5a): 10 + 15 % = 11,5 → 12.
pub fn cong_du_phong(n: i32, phan_tram: i32) -> i32 {
    if n <= 0 || phan_tram <= 0 {
        return n;
    }
    ((n as i64 * (100 + phan_tram as i64) + 99) / 100) as i32
}

/// Số thiết bị `tb` cần cho tiệc `t` theo dòng tiêu chuẩn `dong` (đã cộng dự phòng nếu có tích).
pub fn so_luong(tb: &ThietBi, t: &Tiec, dong: &TieuChuan) -> i32 {
    let goc = match tb.nguon_so {
        NguonSo::TieuChuan => dong.so_luong.get(&tb.an_id).copied().unwrap_or(0),
        NguonSo::SanKhauLon => t.tam.san_khau_lon as i32,
        NguonSo::SanKhauNho => t.tam.san_khau_nho as i32,
        NguonSo::CatwalkLon => t.tam.catwalk_lon as i32,
        NguonSo::CatwalkNho => t.tam.catwalk_nho as i32,
    };
    if tb.cong_du_phong {
        cong_du_phong(goc, dong.du_phong)
    } else {
        goc
    }
}

/// Kết quả một tiệc: số cần theo thiết bị (`None` = bộ phận của thiết bị thiếu tiêu chuẩn, tiệc không tính) và các
/// bộ phận thiếu tiêu chuẩn (mã bộ phận, lý do).
#[derive(Clone, Debug, Default)]
pub struct CanTiec {
    pub so: HashMap<Uuid, Option<i32>>,
    pub thieu: Vec<(String, Thieu)>,
}

/// Tính một tiệc cho các thiết bị `tb` (mọi bộ phận có trong `tb`).
pub fn can_cho_tiec(t: &Tiec, tb: &[ThietBi], tc: &[TieuChuan], sanh: &[(String, i32)]) -> CanTiec {
    let line = so_line(&t.vi_tri, sanh);
    let mut out = CanTiec::default();
    let mut bo_phan: Vec<&str> = tb.iter().map(|x| x.bo_phan.as_str()).collect();
    bo_phan.sort();
    bo_phan.dedup();
    for bp in bo_phan {
        let dong = tim_dong(tc, bp, &t.loai, line, t.khach);
        if let Err(why) = &dong {
            out.thieu.push((bp.to_string(), why.clone()));
        }
        for x in tb.iter().filter(|x| x.bo_phan == bp) {
            out.so.insert(x.an_id, dong.as_ref().ok().map(|d| so_luong(x, t, d)));
        }
    }
    out
}

fn buoi_text(sang: bool) -> &'static str {
    if sang {
        "Sáng"
    } else {
        "Chiều"
    }
}

/// Bảng của thẻ 1: cột, nhãn cột Kết quả, các dòng thiết bị.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bang {
    pub cot: Vec<CotCcdc>,
    pub ket_qua_cot: Vec<String>,
    pub hang: Vec<HangCcdc>,
}

/// Bảng theo từng tiệc (phạm vi Ngày, chọn một tiệc; giữ cách hiện cũ): cột từng tiệc; Tổng sáng / Tổng chiều chỉ khi có
/// cả tiệc sáng lẫn tiệc chiều; Kết quả so riêng từng buổi.
/// `bang_tb` = thiết bị hiện trên bảng (đã lọc bộ phận); `can` = kết quả từng tiệc trong `ds`.
pub fn dung_bang(ds: &[Tiec], can: &HashMap<i64, CanTiec>, bang_tb: &[ThietBi]) -> Bang {
    let mut ds: Vec<&Tiec> = ds.iter().collect();
    ds.sort_by_key(|t| (t.ngay, !t.sang(), t.slot, parse_hall(&t.vi_tri).label, t.id));
    let lay = |t: &Tiec, x: &ThietBi| can.get(&t.id).and_then(|c| c.so.get(&x.an_id).copied().flatten());
    let tong = |list: &[&Tiec], x: &ThietBi| list.iter().filter_map(|t| lay(t, x)).sum::<i32>();
    let co_sang = ds.iter().any(|t| t.sang());
    let co_chieu = ds.iter().any(|t| !t.sang());
    let sang: Vec<&Tiec> = ds.iter().copied().filter(|t| t.sang()).collect();
    let chieu: Vec<&Tiec> = ds.iter().copied().filter(|t| !t.sang()).collect();
    let cot_tong = |ten: &str, sang: Option<bool>| CotCcdc { kieu: "tong".to_string(), sang, sanh: String::new(), ten: ten.to_string(), phu: String::new() };

    let mut cot: Vec<CotCcdc> = ds
        .iter()
        .map(|t| CotCcdc { kieu: "tiec".to_string(), sang: Some(t.sang()), sanh: parse_hall(&t.vi_tri).label, ten: t.ten.clone(), phu: t.loai.clone() })
        .collect();
    let hien_tong = co_sang && co_chieu;
    if hien_tong {
        cot.push(cot_tong("Tổng sáng", Some(true)));
        cot.push(cot_tong("Tổng chiều", Some(false)));
    }
    let mut ket_qua_cot = Vec::new();
    if co_sang {
        ket_qua_cot.push(format!("☀ {}", buoi_text(true)));
    }
    if co_chieu {
        ket_qua_cot.push(format!("☾ {}", buoi_text(false)));
    }
    let hang = bang_tb
        .iter()
        .map(|x| {
            let mut so: Vec<Option<i32>> = ds.iter().map(|t| lay(t, x)).collect();
            let (s, c) = (tong(&sang, x), tong(&chieu, x));
            if hien_tong {
                so.push(Some(s));
                so.push(Some(c));
            }
            let mut need = Vec::new();
            if co_sang {
                need.push(s);
            }
            if co_chieu {
                need.push(c);
            }
            HangCcdc { ten: x.ten.clone(), so, kho: x.co_trong_kho, ket_qua: need.iter().map(|n| (n - x.co_trong_kho).max(0)).collect() }
        })
        .collect();
    Bang { cot, ket_qua_cot, hang }
}

/// Ba cột của bảng thu gọn (người dùng chọn 20/12/2026).
pub const COT_GON: [&str; 3] = ["Tổng SL Sáng", "Tổng SL Chiều", "Tổng SL Ngày"];

/// Số của bảng thu gọn cho một thiết bị: (Sáng, Chiều, Ngày).
/// Mỗi ngày: Sáng = tổng các tiệc sáng, Chiều = tổng các tiệc chiều, Ngày = Sáng + Chiều (5.2a).
/// Nhiều ngày (Tuần, Tháng): mỗi cột lấy ngày dùng nhiều nhất trong kỳ (5.3a); Ngày = lớn nhất của (Sáng + Chiều) theo ngày.
/// Tiệc thiếu tiêu chuẩn của bộ phận thiết bị không được tính (như cũ).
pub fn so_gon(ds: &[Tiec], can: &HashMap<i64, CanTiec>, x: &ThietBi) -> (i32, i32, i32) {
    let mut theo_ngay: std::collections::BTreeMap<NaiveDate, (i32, i32)> = std::collections::BTreeMap::new();
    for t in ds {
        let n = can.get(&t.id).and_then(|c| c.so.get(&x.an_id).copied().flatten()).unwrap_or(0);
        let e = theo_ngay.entry(t.ngay).or_default();
        if t.sang() {
            e.0 += n;
        } else {
            e.1 += n;
        }
    }
    theo_ngay.values().fold((0, 0, 0), |(s, c, d), (ns, nc)| (s.max(*ns), c.max(*nc), d.max(ns + nc)))
}

/// Bảng thu gọn (Ngày – Tất cả sự kiện, Tuần, Tháng): cột Tổng SL Sáng · Tổng SL Chiều · Tổng SL Ngày, mỗi cột một ô
/// kết quả (số thiếu, 0 = Đủ).
pub fn dung_bang_gon(ds: &[Tiec], can: &HashMap<i64, CanTiec>, bang_tb: &[ThietBi]) -> Bang {
    let cot = COT_GON
        .iter()
        .enumerate()
        .map(|(i, ten)| CotCcdc { kieu: "tong".to_string(), sang: [Some(true), Some(false), None][i], sanh: String::new(), ten: ten.to_string(), phu: String::new() })
        .collect();
    let hang = bang_tb
        .iter()
        .map(|x| {
            let (s, c, d) = so_gon(ds, can, x);
            HangCcdc { ten: x.ten.clone(), so: vec![Some(s), Some(c), Some(d)], kho: x.co_trong_kho, ket_qua: [s, c, d].iter().map(|n| (n - x.co_trong_kho).max(0)).collect() }
        })
        .collect();
    Bang { cot, ket_qua_cot: COT_GON.iter().map(|s| s.to_string()).collect(), hang }
}

/// Thông báo tiệc chưa có trong tiêu chuẩn (10c-a: ngày, buổi, tên tiệc, loại sự kiện, bộ phận còn thiếu).
/// `bo_phan_xem` = mã bộ phận người xem được nhận thông báo (admin: mọi bộ phận; trưởng bộ phận: bộ phận mình);
/// `ten_bo_phan` đổi mã thành tên.
pub fn thong_bao(ds: &[Tiec], can: &HashMap<i64, CanTiec>, bo_phan_xem: &[String], ten_bo_phan: &HashMap<String, String>) -> Vec<ThieuCcdc> {
    let mut ds: Vec<&Tiec> = ds.iter().collect();
    ds.sort_by_key(|t| (t.ngay, t.slot, t.id));
    let mut out = Vec::new();
    for t in ds {
        let Some(c) = can.get(&t.id) else { continue };
        let thieu: Vec<&(String, Thieu)> = c.thieu.iter().filter(|(bp, _)| bo_phan_xem.contains(bp)).collect();
        if thieu.is_empty() {
            continue;
        }
        let mut ly_do: Vec<String> = thieu.iter().map(|(_, w)| w.cau()).collect();
        ly_do.dedup();
        out.push(ThieuCcdc {
            ngay: t.ngay.format("%d/%m/%Y").to_string(),
            buoi: format!("{}h · {}", t.slot, buoi_text(t.sang())),
            ten: t.ten.clone(),
            loai: t.loai.clone(),
            bo_phan: thieu.iter().map(|(bp, _)| ten_bo_phan.get(bp).cloned().unwrap_or_else(|| bp.clone())).collect(),
            ly_do: ly_do.join("; "),
        });
    }
    out
}

/// Danh sách tiệc của ô "Sự kiện" (phạm vi Ngày): mọi tiệc trong ngày, `chon` = None nghĩa là Tất cả.
pub fn chip_tiec(ds: &[Tiec], chon: Option<&[i64]>) -> Vec<TiecCcdc> {
    let mut ds: Vec<&Tiec> = ds.iter().collect();
    ds.sort_by_key(|t| (!t.sang(), t.slot, parse_hall(&t.vi_tri).label, t.id));
    ds.into_iter()
        .map(|t| TiecCcdc {
            id: t.id,
            sang: t.sang(),
            sanh: parse_hall(&t.vi_tri).label,
            ten: t.ten.clone(),
            chon: chon.is_none_or(|c| c.contains(&t.id)),
        })
        .collect()
}

#[cfg(test)]
#[path = "tinh_tests.rs"]
mod tinh_tests;
