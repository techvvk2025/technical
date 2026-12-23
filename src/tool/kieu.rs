//! Kiểu dữ liệu của Chuyển đổi dữ liệu, dùng chung cho máy chủ và giao diện.
//! Số thứ tự dòng, cột luôn là vị trí trong nội dung đã đọc (từ 0, tính cả các dòng trước tiêu đề).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub const MOI_TRANG: usize = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loai {
    #[default]
    Sheet,
    Excel,
    Db,
}

impl Loai {
    pub fn ten(self) -> &'static str {
        match self {
            Loai::Sheet => "Google Sheet",
            Loai::Excel => "File Excel",
            Loai::Db => "Database",
        }
    }
    pub fn ma(self) -> &'static str {
        match self {
            Loai::Sheet => "sheet",
            Loai::Excel => "excel",
            Loai::Db => "db",
        }
    }
    pub fn doc(s: &str) -> Loai {
        [Loai::Sheet, Loai::Excel].into_iter().find(|l| l.ma() == s).unwrap_or(Loai::Db)
    }
}

/// Khi hai bên khác nhau thì điền gì vào bảng cần điền kết quả.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cach {
    #[default]
    GiuChinh,
    OTrong,
    LayPhu,
}

impl Cach {
    pub const ALL: [Cach; 3] = [Cach::GiuChinh, Cach::OTrong, Cach::LayPhu];
    pub fn ten(self) -> &'static str {
        match self {
            Cach::GiuChinh => "Giữ bảng cần điền",
            Cach::OTrong => "Chỉ điền ô trống",
            Cach::LayPhu => "Lấy bảng dữ liệu",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cap {
    pub chinh: usize,
    pub phu: usize,
    /// true = dùng để nhận dạng; false = chỉ báo lệch
    pub nhan_dang: bool,
    pub cach: Cach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quyet {
    /// Cùng món với dòng này của bảng cần điền kết quả
    Cung(usize),
    Khac,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CauHinhPhu {
    /// `None` = chưa khớp cột lần nào, app tự đề xuất
    pub cap: Option<Vec<Cap>>,
    pub quyet: BTreeMap<usize, Quyet>,
    /// Dòng chỉ có ở bảng dữ liệu được chọn để thêm vào bảng cần điền kết quả
    pub them: BTreeSet<usize>,
    /// Cột của bảng dữ liệu được lấy thêm vào bảng mới hoặc file xuất ra (không ghi vào bảng cần điền kết quả)
    #[serde(default)]
    pub lay_them: BTreeSet<usize>,
    pub sua_theo: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dich {
    #[default]
    BangChinh,
    BangMoi,
    File,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CotMoi {
    /// Vị trí cột trong bảng cần điền kết quả
    pub cot: usize,
    pub ten: String,
    pub la_so: bool,
    pub tao: bool,
    #[serde(default)]
    pub vi_du: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CauHinh {
    pub chinh: String,
    pub phu: BTreeMap<String, CauHinhPhu>,
    pub dich: Dich,
    pub ten_bang_moi: String,
    pub cot_moi: Option<Vec<CotMoi>>,
    /// Ô bảng cần điền kết quả người dùng tự sửa: (dòng, cột, nội dung)
    pub sua_tay: Vec<(usize, usize, String)>,
}

/// Một việc người dùng làm trên bản nháp của mình.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Lenh {
    Chinh(String),
    TieuDe(String, usize),
    BoNguon(String),
    Cap(String, Vec<Cap>),
    Quyet(String, usize, Option<Quyet>),
    /// Cùng món cho mọi dòng gần giống chưa duyệt có lý do này (rỗng = mọi lý do)
    QuyetHet(String, String),
    /// `None` = mọi dòng chỉ có ở bảng dữ liệu
    Them(String, Option<usize>, bool),
    SuaTheo(String, bool),
    /// Lấy thêm cột này của bảng dữ liệu
    LayThem(String, usize, bool),
    Dich(Dich),
    BangMoi(String, Vec<CotMoi>),
    /// `None` = bỏ phần sửa tay
    SuaTay(usize, usize, Option<String>),
    LuuMau(String, String),
    DungMau(String, String),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NguonXem {
    pub id: String,
    pub loai: Loai,
    pub ten: String,
    pub phu_de: String,
    pub so_dong: usize,
    pub tieu_de: usize,
    /// (vị trí, tên); cột không có tên thì "Cột C"
    pub cot: Vec<(usize, String)>,
    pub dau: Vec<Vec<String>>,
    /// 10 dòng đầu, để chọn dòng tiêu đề
    pub dong_dau: Vec<String>,
    /// Rỗng = ghi được; không thì là lý do
    pub khong_ghi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PhuXem {
    pub id: String,
    pub sua_theo: bool,
    pub da_khop: bool,
    /// Cột chưa ghép với cột nào của bảng cần điền kết quả: (vị trí, tên, đã chọn lấy thêm)
    pub con_lai: Vec<(usize, String, bool)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Phien {
    pub id: String,
    pub nguon: Vec<NguonXem>,
    pub chinh: String,
    pub phu: Vec<PhuXem>,
    pub dich: Dich,
    pub co_sua_tay: usize,
    pub mau: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CapXem {
    pub cap: Cap,
    /// 0..100
    pub trung: u32,
    /// Có cột khác khớp gần bằng: chưa rõ
    pub chua_ro: bool,
    pub vi_du: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KhopXem {
    pub cap: Vec<CapXem>,
    /// Phần trăm dòng bảng cần điền kết quả mà các cột nhận dạng nhận ra riêng
    pub nhan_ra: u32,
    pub du: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NhomXem {
    #[default]
    GanGiong,
    ChiPhu,
    Giong,
    ChiChinh,
}

impl NhomXem {
    pub const ALL: [NhomXem; 4] = [NhomXem::Giong, NhomXem::GanGiong, NhomXem::ChiPhu, NhomXem::ChiChinh];
    pub fn ten(self) -> &'static str {
        match self {
            NhomXem::Giong => "Giống",
            NhomXem::GanGiong => "Gần giống",
            NhomXem::ChiPhu => "Chỉ có ở bảng dữ liệu",
            NhomXem::ChiChinh => "Chỉ có ở bảng cần điền",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocSo {
    pub phien: String,
    pub phu: String,
    pub nhom: NhomXem,
    pub ly_do: String,
    /// Từ 1
    pub trang: usize,
}

/// Một dòng ở bước So sánh. `chinh`, `phu` là các ô ở những cột đã khớp, cùng thứ tự; `khac` = ô nào khác nhau.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongSo {
    pub dong_phu: Option<usize>,
    pub dong_chinh: Option<usize>,
    pub chinh: Vec<String>,
    pub phu: Vec<String>,
    pub khac: Vec<bool>,
    pub ly_do: Vec<String>,
    pub quyet: Option<Quyet>,
    pub them: bool,
    /// Vài dòng chính gần nhất: (dòng, nội dung, phần trăm)
    pub goi_y: Vec<(usize, String, u32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SoXem {
    /// Theo thứ tự `NhomXem::ALL`
    pub dem: [usize; 4],
    pub chua_duyet: usize,
    pub ly_do: Vec<String>,
    /// Số dòng của nhóm đang xem, sau khi lọc
    pub tong: usize,
    pub cot: Vec<String>,
    pub dong: Vec<DongSo>,
    pub du: bool,
}

/// Một ô khác nhau ở bước Điền.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OKhac {
    pub dong: usize,
    pub cot: usize,
    pub ten_dong: String,
    pub ten_cot: String,
    pub ten_phu: String,
    pub chinh: String,
    pub phu: String,
    pub se_thanh: String,
    pub sua_tay: bool,
    pub phu_theo: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeXem {
    pub phien_ban: i32,
    pub them: usize,
    pub sua_chinh: usize,
    /// (nguồn, số ô sẽ đổi)
    pub sua_phu: Vec<(String, usize)>,
    pub chua_duyet: usize,
    /// (bảng dữ liệu, cặp cột, số ô sẽ đổi)
    pub cot: Vec<(String, Cap, usize)>,
    pub tong_o: usize,
    pub o: Vec<OKhac>,
    pub dich: Dich,
    pub ten_bang_moi: String,
    /// Số dòng sẽ có khi tạo bảng mới; nơi ghi khác thì 0
    pub dong_moi: usize,
    pub cot_moi: Vec<CotMoi>,
    /// Rỗng = chạy được
    pub chan: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BangDb {
    pub ma: String,
    pub ten: String,
    pub so_dong: i64,
    /// Bảng do tool này tạo
    pub tu_tao: bool,
    pub cho_ghi: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KetQua {
    pub ok: bool,
    pub message: String,
    /// Mã nguồn, mã lần chạy… tùy việc
    pub ma: String,
    /// Các tab để chọn, khi file có nhiều tab
    pub tab: Vec<String>,
    /// Làm được nhưng còn chỗ phải xem lại
    pub canh_bao: bool,
}

/// Đuôi tên bảng cần điền kết quả trong lịch sử.
pub const CAN_DIEN: &str = " (cần điền)";

impl KetQua {
    pub fn loi(m: impl Into<String>) -> Self {
        KetQua { message: m.into(), ..Default::default() }
    }
    pub fn xong(m: impl Into<String>, ma: impl Into<String>) -> Self {
        KetQua { ok: true, message: m.into(), ma: ma.into(), ..Default::default() }
    }
}

pub const VIEC: [(&str, &str); 4] = [("dien", "Điền vào bảng"), ("bang_moi", "Tạo bảng mới"), ("file", "Chỉ xuất file"), ("tra_lai", "Trả lại như cũ")];

pub fn ten_viec(ma: &str) -> &'static str {
    VIEC.iter().find(|v| v.0 == ma).map_or("", |v| v.1)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocLichSu {
    pub viec: String,
    pub nguoi: String,
    pub bang: String,
    /// `2026-12-23`, rỗng = không giới hạn
    pub tu: String,
    pub den: String,
    pub trang: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lan {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub viec: String,
    pub bang: Vec<String>,
    pub them: i32,
    pub sua_chinh: i32,
    pub sua_phu: i32,
    pub chua_duoc: i32,
    pub xong: bool,
    pub da_tra_lai: bool,
    /// Còn nội dung nguồn để tải file
    pub con_file: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangLichSu {
    pub tong: usize,
    pub lan: Vec<Lan>,
    pub nguoi: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DoiXem {
    pub bang: String,
    pub ten_dong: String,
    pub ten_cot: String,
    pub truoc: String,
    pub sau: String,
    pub do_dau: String,
    pub ket_qua: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MotLan {
    pub tong: usize,
    pub doi: Vec<DoiXem>,
    pub cach: Vec<String>,
}
