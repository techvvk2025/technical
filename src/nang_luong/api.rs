//! Kiểu dữ liệu và hàm server của Năng Lượng. Mỗi trang số liệu một hàm riêng để công tắc tính năng chặn đúng từng trang.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
pub use crate::nang_luong::server::dong_bo::bong_bong;

use crate::api::equipment::MutationResult;
use crate::api::sheet_sync::SyncPreview;

/// So với kỳ trước hoặc cùng kỳ năm trước.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoSanh {
    /// Phần trăm tăng (dương) / giảm (âm), đã làm tròn 1 số lẻ; `None` = kỳ kia chưa có số để so
    pub phan_tram: Option<f64>,
    /// "tháng 11/2026", "quý 3/2026"
    pub voi: String,
    /// Số ngày kỳ kia thiếu số liệu, tính cả kỳ (phần trăm khi đó chỉ để tham khảo)
    pub thieu: u32,
}

/// Một số kèm hai dòng so sánh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OSo {
    pub ten: String,
    pub don_vi: String,
    /// `None` = kỳ này chưa có số liệu
    pub gia_tri: Option<f64>,
    /// Số ngày kỳ này thiếu số liệu (kỳ đang chạy: tính tới ngày có số gần nhất)
    pub thieu: u32,
    pub ky_truoc: SoSanh,
    pub nam_truoc: SoSanh,
}

/// Một dòng biểu đồ thanh ngang.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Dong {
    /// Ngày hoặc tháng có số
    So { nhan: String, gia_tri: f64, hom_nay: bool },
    /// Một ngày hoặc một đoạn ngày chưa có số liệu
    Trong { nhan: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BieuDo {
    pub ten: String,
    /// "Tháng 12/2026 · Kw"
    pub pham_vi: String,
    pub don_vi: String,
    pub dong: Vec<Dong>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TongQuan {
    /// Đã khai báo ít nhất một nguồn Google Sheet
    pub co_nguon: bool,
    pub o_so: Vec<OSo>,
    pub bieu_do: Vec<BieuDo>,
}

/// Thẻ Năng Lượng ở Trang chủ (tháng này).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TheTrangChu {
    pub co_nguon: bool,
    pub nhan: String,
    /// Điện, W Cafe, Nước
    pub so: Vec<OSo>,
}

/// Một ngày của trang số liệu; `so` theo thứ tự cột ở `cot.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ngay {
    /// "14/12/2026"
    pub ngay: String,
    pub su_kien: String,
    pub nguoi_nhap: String,
    pub so: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoLieu {
    pub co_nguon: bool,
    /// "Tháng 12/2026"
    pub ky: String,
    /// Mới nhất trên cùng
    pub ngay: Vec<Ngay>,
    /// Nhập, sửa được trong app: có đúng một nguồn loại này đang bật
    pub nhap: bool,
    /// Hôm nay theo giờ Việt Nam, yyyy-mm-dd
    pub hom_nay: String,
    /// Số liệu đã nhập hoặc sửa trong app, chưa lên Sheet
    pub cho: Vec<DongCho>,
}

/// Một việc đang chờ ghi lên Google Sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongCho {
    pub id: String,
    /// "24/12/2026"
    pub ngay: String,
    /// Ngày mới (tự ghi); không thì là sửa (chờ duyệt)
    pub moi: bool,
    pub xung_dot: bool,
    /// "Chỉ số mới: 3.379" hoặc "Chỉ số mới: 3.379 → 3.380"
    pub noi_dung: String,
    pub loi: String,
}

/// Form Thêm ngày / Sửa: giá trị các ô theo khóa `cot::ONhap::khoa`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NhapNgay {
    /// `FileNangLuong::slug`
    pub loai: String,
    /// yyyy-mm-dd
    pub ngay: String,
    pub sua: bool,
    pub o: BTreeMap<String, String>,
}

/// Số liệu ngày gần nhất trước một ngày.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NgayTruoc {
    pub ngay: String,
    pub so: Vec<Option<f64>>,
}

/// Trang Tổng quan. `None` = không có quyền.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuan>, ServerFnError> {
    crate::nang_luong::server::doc::tong_quan(ky, nam).await
}

/// Thẻ Trang chủ. `None` = không có quyền Tổng quan (không hiện thẻ).
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_home() -> Result<Option<TheTrangChu>, ServerFnError> {
    crate::nang_luong::server::doc::the_trang_chu().await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_dien(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::DIEN, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_nuoc_cap(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::NUOC_CAP, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_w_cafe(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::W_CAFE, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_nuoc_thai(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::NUOC_THAI, ky, nam).await
}

/// Xem trước đồng bộ một nguồn Năng Lượng (chỉ ADMIN). Không ghi gì.
#[server(prefix = "/api/nangluong")]
pub async fn preview_energy_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    crate::nang_luong::server::dong_bo::bam_tay(source_id, false, false).await
}

/// Đồng bộ thật: đọc lại Sheet, kiểm tra lại từ đầu rồi lưu (chỉ ADMIN). `confirm` = đã xem và đồng ý khi mất nhiều dòng.
#[server(prefix = "/api/nangluong")]
pub async fn commit_energy_sync(source_id: String, #[server(default)] confirm: bool) -> Result<SyncPreview, ServerFnError> {
    crate::nang_luong::server::dong_bo::bam_tay(source_id, true, confirm).await
}

/// Lưu form Thêm ngày / Sửa: ngày mới tự ghi lên Sheet, sửa chờ Admin duyệt.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_luu(nhap: NhapNgay) -> Result<MutationResult, ServerFnError> {
    crate::nang_luong::server::nhap::bam_luu(nhap).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_truoc(loai: String, ngay: String) -> Result<Option<NgayTruoc>, ServerFnError> {
    crate::nang_luong::server::nhap::ngay_truoc(loai, ngay).await
}

/// Bỏ một ngày mới chưa ghi được lên Sheet.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_bo(id: String) -> Result<MutationResult, ServerFnError> {
    crate::nang_luong::server::nhap::bo(id).await
}
