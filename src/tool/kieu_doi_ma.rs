//! Kiểu dữ liệu của Đổi ID thiết bị, dùng chung cho máy chủ và giao diện.

use serde::{Deserialize, Serialize};

pub const MOI_TRANG: usize = 50;

/// Bộ lọc của bảng đang soạn. `xem`: rỗng = tất cả, "doi" = có thay đổi, "loi" = có lỗi, "nhac" = có lời nhắc.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocDoi {
    #[serde(default)]
    pub tim: String,
    #[serde(default)]
    pub nhom: String,
    #[serde(default)]
    pub xem: String,
    #[serde(default)]
    pub trang: usize,
}

/// Một thiết bị trong bảng đang soạn. `ma_moi`, `ten_moi` rỗng = giữ nguyên.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongDoi {
    pub id: String,
    pub ma: String,
    pub ten: String,
    pub nhom: String,
    pub vi_tri: String,
    pub ma_moi: String,
    pub ten_moi: String,
    pub loi: String,
    /// Không chặn, chỉ nhắc
    pub nhac: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangDoi {
    pub dong: Vec<DongDoi>,
    /// Số thiết bị theo bộ lọc, và trên toàn bảng
    pub tong: usize,
    pub tat_ca: usize,
    pub so_doi: usize,
    pub so_loi: usize,
    pub so_nhac: usize,
    pub nhom: Vec<String>,
    /// Lần đổi dở dang, phải làm tiếp trước khi đổi lần khác
    pub do_dang: bool,
}

/// Xem trước: sẽ đổi những gì. `dau` = dấu của đúng bảng này, gửi lại khi bấm đồng ý.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct XemDoi {
    pub dau: String,
    pub so_ma: usize,
    pub so_ten: usize,
    pub bao_tri: i64,
    pub sua_chua: i64,
    pub anh: i64,
    pub qr: i64,
    /// Các nguồn Google Sheet sẽ có dòng chờ duyệt
    pub sheet: Vec<String>,
    /// Lý do chưa đổi được; rỗng = đổi được
    pub chan: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanDoi {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub so_ma: i64,
    pub so_ten: i64,
    pub tra_lai: bool,
    pub da_tra_lai: bool,
    pub xong: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongLan {
    pub ma_cu: String,
    pub ma_moi: String,
    pub ten_cu: String,
    pub ten_moi: String,
}
