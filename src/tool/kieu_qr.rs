//! Kiểu dữ liệu của Tạo mã QR code, dùng chung cho máy chủ và giao diện.

use serde::{Deserialize, Serialize};

use super::kieu::Loai;

/// Số mã nhiều nhất trong một lần in, tải.
pub const IN_TOI_DA: usize = 1000;
pub const MOI_TRANG: usize = 50;

/// Nơi lấy danh sách mã.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NguonQr {
    pub loai: Loai,
    /// Mã bảng trên Database
    #[serde(default)]
    pub bang: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub tab: String,
    /// Tên hiện cho người dùng, máy chủ điền sau khi đọc
    #[serde(default)]
    pub ten: String,
}

impl Default for NguonQr {
    fn default() -> Self {
        NguonQr { loai: Loai::Db, bang: String::new(), link: String::new(), tab: String::new(), ten: String::new() }
    }
}

/// Toàn bộ cài đặt của một mẫu QR; mỗi lần lưu giữ lại một bản.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CauHinh {
    pub nguon: NguonQr,
    pub cot_ma: String,
    pub cot_ten: String,
    /// Khóa các form gắn với mẫu (`FORM`)
    pub form: Vec<String>,
}

/// Form có sẵn gắn được vào mẫu: (khóa, tên). Quyền và đường dẫn: `api/quet_qr.rs`.
pub use crate::api::quet_qr::FORM;

pub fn ten_form(khoa: &str) -> &str {
    FORM.iter().find(|f| f.0 == khoa).map_or(khoa, |f| f.1)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MauDong {
    pub id: String,
    pub ten: String,
    pub nguon: String,
    pub loai: String,
    pub so_ma: i64,
    pub form: Vec<String>,
    pub ban: i32,
    pub nguoi: String,
    pub luc: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MauChiTiet {
    pub id: String,
    pub ten: String,
    pub ban: i32,
    pub cau_hinh: CauHinh,
    pub da_xoa: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CotNguon {
    pub ten: String,
    /// Vài giá trị đầu
    pub vi_du: Vec<String>,
}

/// Kết quả "Kiểm tra nguồn".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KiemNguon {
    pub ok: bool,
    pub message: String,
    /// Các tab để chọn, khi file có nhiều tab
    pub tab: Vec<String>,
    pub ten: String,
    pub so_dong: usize,
    pub cot: Vec<CotNguon>,
    /// Cột nên dùng làm mã, làm tên
    pub goi_y: (String, String),
}

/// Mã QR hiện ở trang Chi tiết thiết bị.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QrThietBi {
    pub mau_id: String,
    pub mau: String,
    /// Đúng mã đang lưu trong mẫu
    pub ma: String,
    /// Ảnh mã (SVG), do máy chủ vẽ
    pub svg: String,
}

/// Một dòng của "Kiểm tra trước khi lưu".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MucKiem {
    pub ok: bool,
    pub ten: String,
    pub chi_tiet: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KiemMau {
    pub muc: Vec<MucKiem>,
    pub dat: bool,
    pub so_ma: usize,
    /// Tem mẫu của mã đầu tiên (SVG)
    pub tem: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocMa {
    pub mau: String,
    #[serde(default)]
    pub tim: String,
    /// Giá trị đang lọc của tối đa 3 cột; rỗng = tất cả
    #[serde(default)]
    pub cot: [String; 3],
    #[serde(default)]
    pub trang: i64,
}

/// Một cột lọc: tên và các giá trị còn chọn được theo những ô lọc khác.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CotLoc {
    pub ten: String,
    pub gia_tri: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongMa {
    pub ma: String,
    pub ten: String,
    pub cot: [String; 3],
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangMa {
    pub mau: MauDong,
    pub loc: Vec<CotLoc>,
    pub dong: Vec<DongMa>,
    pub tong: i64,
    /// Lúc đọc nguồn gần nhất
    pub doc_luc: String,
}

/// Xuất ra gì.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cach {
    #[default]
    In,
    Pdf,
    Anh,
}

impl Cach {
    pub const HET: [Cach; 3] = [Cach::In, Cach::Pdf, Cach::Anh];
    pub fn khoa(self) -> &'static str {
        match self {
            Cach::In => "in",
            Cach::Pdf => "pdf",
            Cach::Anh => "anh",
        }
    }
    pub fn ten(self) -> &'static str {
        match self {
            Cach::In => "In",
            Cach::Pdf => "Tải trang tem (PDF)",
            Cach::Anh => "Tải ảnh từng mã (ZIP: PNG + SVG)",
        }
    }
    pub fn tu(s: &str) -> Option<Cach> {
        Self::HET.into_iter().find(|c| c.khoa() == s)
    }
}

/// Khổ giấy: (khóa, tên, rộng, cao) theo mm.
pub const KHO: [(&str, &str, f64, f64); 4] = [("a4", "A4 đứng", 210.0, 297.0), ("a4n", "A4 ngang", 297.0, 210.0), ("a5", "A5 đứng", 148.0, 210.0), ("a5n", "A5 ngang", 210.0, 148.0)];

/// Cài đặt trang tem; cỡ tem tính bằng mm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaiTem {
    pub kho: String,
    pub rong: f64,
    pub cao: f64,
    pub cot: usize,
    pub hang: usize,
}

impl Default for CaiTem {
    fn default() -> Self {
        CaiTem { kho: "a4".into(), rong: 60.0, cao: 50.0, cot: 3, hang: 5 }
    }
}

impl CaiTem {
    pub fn giay(&self) -> Option<(f64, f64)> {
        KHO.iter().find(|k| k.0 == self.kho).map(|k| (k.2, k.3))
    }
    /// Vì sao không xếp được; `None` = được.
    pub fn loi(&self) -> Option<String> {
        let Some((w, h)) = self.giay() else { return Some("Chọn khổ giấy.".into()) };
        if !(self.rong.is_finite() && self.cao.is_finite()) || self.rong < 20.0 || self.cao < 20.0 {
            return Some("Cỡ tem mỗi chiều ít nhất 20 mm.".into());
        }
        if self.cot == 0 || self.hang == 0 {
            return Some("Số cột và số hàng ít nhất là 1.".into());
        }
        let (tw, th) = (self.rong * self.cot as f64, self.cao * self.hang as f64);
        if tw > w || th > h {
            return Some(format!("Tem không vừa giấy: {} cột × {} hàng cần {tw} × {th} mm, giấy {w} × {h} mm.", self.cot, self.hang));
        }
        None
    }
    pub fn moi_trang(&self) -> usize {
        self.cot * self.hang
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YeuCauIn {
    pub mau: String,
    pub ma: Vec<String>,
    pub cach: Cach,
    pub tem: CaiTem,
}

/// Kết quả đọc lại và trang xem trước.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct XemIn {
    /// Lỗi chung (cỡ tem không vừa, không có mã…); rỗng = không có
    pub chan: String,
    pub canh_bao: Vec<String>,
    pub dat: usize,
    /// (mã, lý do) đọc lại không đúng
    pub hong: Vec<(String, String)>,
    pub so_trang: usize,
    /// Trang đầu (SVG)
    pub trang: String,
    /// Địa chỉ app nằm trong mã
    pub dia_chi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocQr {
    pub mau: String,
    pub nguoi: String,
    pub tu: String,
    pub den: String,
    pub trang: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangLs<T> {
    pub dong: Vec<T>,
    pub tong: i64,
    /// (id, tên) các mẫu, người có trong lịch sử, để lọc
    pub mau: Vec<(String, String)>,
    pub nguoi: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BanMau {
    pub mau: String,
    pub ban: i32,
    pub ten: String,
    pub viec: String,
    /// Bản được khôi phục hoặc sao chép
    pub tu_ban: String,
    pub cau_hinh: CauHinh,
    pub nguoi: String,
    pub luc: String,
}

pub fn ten_viec(v: &str) -> &'static str {
    match v {
        "tao" => "Tạo",
        "sao" => "Tạo bản sao",
        "sua" => "Sửa",
        "khoi_phuc" => "Khôi phục",
        "xoa" => "Xóa",
        "in" => "In tem",
        "pdf" => "Tải PDF",
        "anh" => "Tải ảnh",
        _ => "Khác",
    }
}

impl BanMau {
    /// Các dòng cài đặt để xem và so hai bản.
    pub fn cac_dong(&self) -> Vec<(&'static str, String)> {
        let (c, n) = (&self.cau_hinh, &self.cau_hinh.nguon);
        vec![
            ("Tên mẫu", self.ten.clone()),
            ("Loại nguồn", n.loai.ten().to_string()),
            ("Nguồn mã", n.ten.clone()),
            ("Cột làm mã", c.cot_ma.clone()),
            ("Cột tên in trên tem", c.cot_ten.clone()),
            ("Form mở ra khi quét", c.form.iter().map(|f| ten_form(f)).collect::<Vec<_>>().join(", ")),
        ]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanQuet {
    pub luc: String,
    pub nguoi: String,
    pub ma: String,
    pub ten: String,
    pub mau: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanIn {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub mau: String,
    pub viec: String,
    pub so_ma: i32,
    pub cai_dat: String,
    pub ma: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tem_phai_vua_giay() {
        assert_eq!(CaiTem::default().loi(), None);
        assert_eq!(CaiTem::default().moi_trang(), 15);
        assert!(CaiTem { cot: 4, ..Default::default() }.loi().unwrap().contains("không vừa"));
        assert!(CaiTem { rong: f64::NAN, ..Default::default() }.loi().is_some());
        assert!(CaiTem { hang: 0, ..Default::default() }.loi().is_some());
        assert!(CaiTem { kho: "x".into(), ..Default::default() }.loi().is_some());
        assert_eq!(CaiTem { kho: "a4n".into(), rong: 99.0, cao: 70.0, cot: 3, hang: 3 }.loi(), None);
    }
}
