//! Dữ liệu chung, phần máy chủ. Danh sách và nguồn (`dlc_danh_sach`, `dlc_nguon`) ở database chính; các mục (`dlc_muc`)
//! thuộc nhóm dữ liệu "Bảng dùng chung", có thể nằm ở database khác nên không JOIN hai phần với nhau.
//!
//! - `danh_sach`: danh sách và cột · `nguon`: thêm / sửa nguồn (3 bước) · `doc_sheet`: đọc Sheet thành dòng
//! - `dong_bo`: Sheet → app · `muc`: xem, tìm, lọc · `xuat_file`: tải Excel, CSV
//! - `sua`: thêm, sửa, xóa, khôi phục mục trong app · `ghi`: ghi các thay đổi đó lên Sheet (nguồn Hai chiều)
//! - `lich_su`: các lần thay đổi, bản cũ của từng mục · `so_sanh`: so hai nguồn

pub mod danh_sach;
pub mod doc_sheet;
pub mod dong_bo;
pub mod ghi;
pub mod lich_su;
pub mod muc;
pub mod nguon;
#[cfg(test)]
mod pg_tests;
#[cfg(test)]
mod pg_ghi_tests;
pub mod so_sanh;
pub mod sua;
pub mod xuat_file;

use std::sync::LazyLock;

/// Nhóm dữ liệu giữ bảng `dlc_muc` (Cài đặt › D).
pub const NHOM: &str = "bang_dung_chung";

/// Biểu thức SQL bỏ dấu + chữ thường của `x`; dùng cho cả cột `tim` lẫn chữ người dùng gõ, nên hai bên luôn khớp.
pub fn bo_dau(x: &str) -> String {
    static CAP: LazyLock<(String, String)> = LazyLock::new(crate::components::ui::text_fold::sql_translate_pairs);
    format!("lower(translate({x}, '{}', '{}'))", CAP.0, CAP.1)
}
