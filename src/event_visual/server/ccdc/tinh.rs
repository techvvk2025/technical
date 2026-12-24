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
//! - Cách tính theo bộ phận (task-ccdc-cai-dat.md, 21/12/2026): mỗi bộ phận có cách tính mặc định, từng thiết bị đổi
//!   được (3.2); 5 cách (3.3): bảng tiêu chuẩn · theo khách (khách × hệ số) · theo bàn (số bàn ô 18 gồm bàn dự phòng
//!   (6a) × hệ số) · theo món (bảng từ khóa món, ô 14, 4a) · theo thức uống (bảng từ khóa thức uống, ô 16). Hệ số theo
//!   loại sự kiện. "Portion" tính theo khách; "chia món tại bàn" thì dụng cụ món chia tính theo bàn (5a). Set Chay
//!   tính riêng theo số khách chay (7a). Số lẻ làm tròn lên. Thiết bị không dùng bảng tiêu chuẩn vẫn cộng dự phòng %
//!   của dòng tiêu chuẩn khớp (nếu có; không có thì 0).

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::types::Uuid;

use super::super::matching::{fold, parse_hall};
use super::doc_beo;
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

/// Cách tính (3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CachTinh {
    TieuChuan,
    Khach,
    Ban,
    Mon,
    ThucUong,
}

pub const CACH_TINH: [CachTinh; 5] = [CachTinh::TieuChuan, CachTinh::Khach, CachTinh::Ban, CachTinh::Mon, CachTinh::ThucUong];

impl CachTinh {
    pub fn from_db(s: &str) -> Option<Self> {
        CACH_TINH.iter().copied().find(|c| c.ma() == s)
    }
    /// Giá trị lưu trong database (cột `cach_tinh`).
    pub fn ma(self) -> &'static str {
        match self {
            CachTinh::TieuChuan => "tieu_chuan",
            CachTinh::Khach => "khach",
            CachTinh::Ban => "ban",
            CachTinh::Mon => "mon",
            CachTinh::ThucUong => "thuc_uong",
        }
    }
    pub fn ten(self) -> &'static str {
        match self {
            CachTinh::TieuChuan => "Theo bảng tiêu chuẩn",
            CachTinh::Khach => "Theo khách",
            CachTinh::Ban => "Theo bàn",
            CachTinh::Mon => "Theo món",
            CachTinh::ThucUong => "Theo thức uống",
        }
    }
}

/// Hệ số theo khách / theo bàn của một thiết bị; `loai` trống = mọi loại sự kiện.
#[derive(Clone, Debug)]
pub struct HeSo {
    pub thiet_bi: Uuid,
    pub loai: String,
    pub he_so: f64,
}

/// Một từ khóa món / thức uống của bộ phận và các dụng cụ: (thiết bị, số lượng, món chia = theo bàn).
#[derive(Clone, Debug)]
pub struct TuKhoa {
    pub bo_phan: String,
    pub thuc_uong: bool,
    pub tu_khoa: String,
    pub dung_cu: Vec<(Uuid, i32, bool)>,
}

/// Cài đặt dùng để tính (đọc một lần cho cả kỳ).
#[derive(Clone, Debug, Default)]
pub struct CauHinh {
    pub tc: Vec<TieuChuan>,
    pub sanh: Vec<(String, i32)>,
    /// cách tính mặc định theo mã bộ phận (không có = bảng tiêu chuẩn)
    pub mac_dinh: HashMap<String, CachTinh>,
    pub he_so: Vec<HeSo>,
    pub tu_khoa: Vec<TuKhoa>,
}

impl CauHinh {
    /// Cách tính của thiết bị: riêng của thiết bị, không có thì mặc định của bộ phận, không có thì bảng tiêu chuẩn.
    /// Tấm sân khấu / catwalk luôn đi với bảng tiêu chuẩn (số tấm app tự tính, như cũ).
    pub fn cach(&self, x: &ThietBi) -> CachTinh {
        if x.nguon_so != NguonSo::TieuChuan {
            return CachTinh::TieuChuan;
        }
        x.cach_tinh.or_else(|| self.mac_dinh.get(&x.bo_phan).copied()).unwrap_or(CachTinh::TieuChuan)
    }

    fn he_so(&self, x: &ThietBi, loai: &str) -> Option<f64> {
        let cua: Vec<&HeSo> = self.he_so.iter().filter(|h| h.thiet_bi == x.an_id).collect();
        cua.iter().find(|h| !h.loai.trim().is_empty() && cung_chu(&h.loai, loai)).or_else(|| cua.iter().find(|h| h.loai.trim().is_empty())).map(|h| h.he_so)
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
    /// cách tính riêng của thiết bị (None = theo mặc định của bộ phận)
    pub cach_tinh: Option<CachTinh>,
    /// ô 13: Nhóm thiết bị (equipment_groups.id của Danh sách thiết bị; None = chưa có nhóm)
    pub nhom_id: Option<Uuid>,
    /// ô 13 (3a): kiểu đếm theo nhóm; true = kiểu A (nhập tay số lượng), false = kiểu B (đếm từng cái; chưa có nhóm cũng là B)
    pub kieu_a: bool,
    /// Từ khóa BEO của nhóm (4a, 24/12/2026); rỗng = tính như thường
    pub tu_khoa_nhom: Vec<String>,
}

impl ThietBi {
    /// 4a: "Có trong kho" tự đếm từ Danh sách thiết bị (kiểu B và đã có nhóm); còn lại nhập tay.
    pub fn tu_dem(&self) -> bool {
        self.nhom_id.is_some() && !self.kieu_a
    }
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
    /// Chữ ô 14 Thực đơn, 16 Thức uống, 18 Sắp xếp, 20 Hình thức phục vụ; None = phiếu quét trước khi app đọc các ô này.
    pub thuc_don: Option<String>,
    pub thuc_uong: Option<String>,
    pub sap_xep: Option<String>,
    pub hinh_thuc: Option<String>,
    /// Chữ ô O13 Cụ thể (số khách set Mặn / set Chay); None = phiếu quét trước khi app đọc ô này.
    pub cu_the: Option<String>,
    /// Chữ ô O22 Kỹ thuật và O26 Biểu ngữ & phông màn, để tìm từ khóa của nhóm
    pub chu_beo: String,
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
    HeSo(String),
    SoBan,
    ThucDon,
    ThucUong,
}

impl Thieu {
    pub fn cau(&self) -> String {
        match self {
            Thieu::LoaiSuKien => "chưa có loại sự kiện này".to_string(),
            Thieu::SoKhach => "App chưa đọc được số khách từ BEO".to_string(),
            Thieu::SoLine => "chưa có số line của sảnh".to_string(),
            Thieu::Dong { so_line, khach } => format!("chưa có dòng {so_line} line, {khach} khách"),
            Thieu::HeSo(ten) => format!("chưa có hệ số của \"{ten}\""),
            Thieu::SoBan => "BEO chưa có số bàn (ô 18 Sắp xếp)".to_string(),
            Thieu::ThucDon => "BEO chưa có thực đơn (ô 14; quét lại mail)".to_string(),
            Thieu::ThucUong => "BEO chưa có thức uống (ô 16; quét lại mail)".to_string(),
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

/// Tính một tiệc cho các thiết bị `tb` (mọi bộ phận có trong `tb`), mọi thiết bị theo bảng tiêu chuẩn (dùng ở test).
#[cfg(test)]
pub fn can_cho_tiec(t: &Tiec, tb: &[ThietBi], tc: &[TieuChuan], sanh: &[(String, i32)]) -> CanTiec {
    let cfg = CauHinh { tc: tc.to_vec(), sanh: sanh.to_vec(), ..Default::default() };
    can_theo_cau_hinh(t, tb, &cfg)
}

/// Số bàn của tiệc: ô 18 (gồm bàn dự phòng, 6a); không có thì khách ÷ số khách mỗi bàn, làm tròn lên.
pub fn so_ban_tiec(t: &Tiec) -> Option<i32> {
    let (ban, moi_ban) = t.sap_xep.as_deref().map(doc_beo::so_ban).unwrap_or((None, None));
    ban.or_else(|| match (t.khach, moi_ban) {
        (Some(k), Some(m)) if m > 0 => Some((k + m - 1) / m),
        _ => None,
    })
}

fn nhan_len(n: i32, he_so: f64) -> i32 {
    let v = n as f64 * he_so;
    // bỏ sai số dấu phẩy động trước khi làm tròn lên (2 × 0,1 × 10 không thành 3)
    ((v * 1000.0).round() / 1000.0).ceil() as i32
}

/// Số theo món (ô 14) của thiết bị `x`: cộng mọi từ khóa khớp từng món của từng set; dụng cụ món chia tính theo bàn
/// khi "chia món tại bàn" (5a), còn lại theo khách của set (7a: set Chay theo số khách chay).
fn theo_mon(t: &Tiec, x: &ThietBi, cfg: &CauHinh) -> Result<i32, Thieu> {
    let menu = t.thuc_don.as_deref().ok_or(Thieu::ThucDon)?;
    let mut sets = doc_beo::thuc_don(menu);
    // O13 Cụ thể có số khách set Mặn / Chay thì dùng thay dòng đầu set của ô 14; không có thì giữ như cũ.
    if let Some(o13) = t.cu_the.as_deref().and_then(doc_beo::khach_cu_the) {
        doc_beo::ap_khach_cu_the(&mut sets, o13);
    }
    let tk: Vec<&TuKhoa> = cfg.tu_khoa.iter().filter(|k| !k.thuc_uong && k.bo_phan == x.bo_phan && k.dung_cu.iter().any(|d| d.0 == x.an_id)).collect();
    if sets.is_empty() || tk.is_empty() {
        return Ok(0);
    }
    let khach = doc_beo::khach_moi_set(&sets, t.khach).ok_or(Thieu::SoKhach)?;
    let chia = t.hinh_thuc.as_deref().is_some_and(doc_beo::chia_mon);
    let can_ban = chia && tk.iter().any(|k| k.dung_cu.iter().any(|d| d.0 == x.an_id && d.2));
    let ban = if can_ban { doc_beo::ban_moi_set(&khach, so_ban_tiec(t).ok_or(Thieu::SoBan)?) } else { vec![0; sets.len()] };
    let mut tong = 0;
    for (i, s) in sets.iter().enumerate() {
        for mon in &s.mon {
            for k in tk.iter().filter(|k| doc_beo::co_tu_khoa(mon, &k.tu_khoa)) {
                for (_, n, theo_ban) in k.dung_cu.iter().filter(|d| d.0 == x.an_id) {
                    tong += n * if *theo_ban && chia { ban[i] } else { khach[i] };
                }
            }
        }
    }
    Ok(tong)
}

/// Số theo thức uống (ô 16): mỗi từ khóa khớp tính một lần; dụng cụ đánh dấu "theo bàn" nhân số bàn, còn lại số khách.
fn theo_thuc_uong(t: &Tiec, x: &ThietBi, cfg: &CauHinh) -> Result<i32, Thieu> {
    let chu = fold(t.thuc_uong.as_deref().ok_or(Thieu::ThucUong)?);
    let mut tong = 0;
    for k in cfg.tu_khoa.iter().filter(|k| k.thuc_uong && k.bo_phan == x.bo_phan && doc_beo::co_tu_khoa(&chu, &k.tu_khoa)) {
        for (_, n, theo_ban) in k.dung_cu.iter().filter(|d| d.0 == x.an_id) {
            let nhan = if *theo_ban { so_ban_tiec(t).ok_or(Thieu::SoBan)? } else { t.khach.ok_or(Thieu::SoKhach)? };
            tong += n * nhan;
        }
    }
    Ok(tong)
}

/// Số thiết bị `x` cần cho tiệc theo cách tính không dùng bảng tiêu chuẩn (chưa cộng dự phòng).
fn so_khong_tieu_chuan(t: &Tiec, x: &ThietBi, cach: CachTinh, cfg: &CauHinh) -> Result<i32, Thieu> {
    match cach {
        CachTinh::Khach => {
            let k = t.khach.ok_or(Thieu::SoKhach)?;
            Ok(nhan_len(k, cfg.he_so(x, &t.loai).ok_or_else(|| Thieu::HeSo(x.ten.clone()))?))
        }
        CachTinh::Ban => {
            let hs = cfg.he_so(x, &t.loai).ok_or_else(|| Thieu::HeSo(x.ten.clone()))?;
            Ok(nhan_len(so_ban_tiec(t).ok_or(Thieu::SoBan)?, hs))
        }
        CachTinh::Mon => theo_mon(t, x, cfg),
        CachTinh::ThucUong => theo_thuc_uong(t, x, cfg),
        CachTinh::TieuChuan => Ok(0),
    }
}

/// 4a (24/12/2026): nhóm có từ khóa mà ô O22, O26 của phiếu không có từ khóa nào thì tiệc không dùng thiết bị của nhóm.
fn khong_dung(x: &ThietBi, chu_da_fold: &str) -> bool {
    !x.tu_khoa_nhom.is_empty() && !x.tu_khoa_nhom.iter().any(|k| doc_beo::co_tu_khoa(chu_da_fold, k))
}

/// Tính một tiệc theo cài đặt `cfg` (cách tính của từng thiết bị).
pub fn can_theo_cau_hinh(t: &Tiec, tb: &[ThietBi], cfg: &CauHinh) -> CanTiec {
    let line = so_line(&t.vi_tri, &cfg.sanh);
    let mut out = CanTiec::default();
    let chu = fold(&t.chu_beo);
    let (bo, tb): (Vec<&ThietBi>, Vec<&ThietBi>) = tb.iter().partition(|x| khong_dung(x, &chu));
    out.so.extend(bo.iter().map(|x| (x.an_id, Some(0))));
    let mut bo_phan: Vec<&str> = tb.iter().map(|x| x.bo_phan.as_str()).collect();
    bo_phan.sort();
    bo_phan.dedup();
    for bp in bo_phan {
        let cua: Vec<&ThietBi> = tb.iter().copied().filter(|x| x.bo_phan == bp).collect();
        let dong = tim_dong(&cfg.tc, bp, &t.loai, line, t.khach);
        let can_tc = cua.iter().any(|x| cfg.cach(x) == CachTinh::TieuChuan);
        let mut ly_do: Vec<Thieu> = Vec::new();
        if let (true, Err(why)) = (can_tc, &dong) {
            ly_do.push(why.clone());
        }
        let du_phong = dong.as_ref().map(|d| d.du_phong).unwrap_or(0);
        for x in cua {
            let so = match cfg.cach(x) {
                CachTinh::TieuChuan => dong.as_ref().ok().map(|d| so_luong(x, t, d)),
                cach => match so_khong_tieu_chuan(t, x, cach, cfg) {
                    Ok(n) => Some(if x.cong_du_phong { cong_du_phong(n, du_phong) } else { n }),
                    Err(why) => {
                        if !ly_do.contains(&why) {
                            ly_do.push(why);
                        }
                        None
                    }
                },
            };
            out.so.insert(x.an_id, so);
        }
        for why in ly_do {
            out.thieu.push((bp.to_string(), why));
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
            let mut chua_du = Vec::new();
            if co_sang {
                chua_du.push(sang.iter().any(|t| lay(t, x).is_none()));
            }
            if co_chieu {
                chua_du.push(chieu.iter().any(|t| lay(t, x).is_none()));
            }
            HangCcdc { ten: x.ten.clone(), so, kho: x.co_trong_kho, ket_qua: need.iter().map(|n| (n - x.co_trong_kho).max(0)).collect(), chua_du }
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
            let trong = |sang: bool| ds.iter().any(|t| t.sang() == sang && can.get(&t.id).and_then(|k| k.so.get(&x.an_id).copied().flatten()).is_none());
            let (cs, cc) = (trong(true), trong(false));
            HangCcdc {
                ten: x.ten.clone(),
                so: vec![Some(s), Some(c), Some(d)],
                kho: x.co_trong_kho,
                ket_qua: [s, c, d].iter().map(|n| (n - x.co_trong_kho).max(0)).collect(),
                chua_du: vec![cs, cc, cs || cc],
            }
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
            bo_phan: {
                let mut v: Vec<String> = Vec::new();
                for (bp, _) in &thieu {
                    let ten = ten_bo_phan.get(bp).cloned().unwrap_or_else(|| bp.clone());
                    if !v.contains(&ten) {
                        v.push(ten);
                    }
                }
                v
            },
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
