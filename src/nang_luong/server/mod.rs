//! Phần máy chủ của Năng Lượng: đọc Sheet, đồng bộ, đọc số liệu, xuất file.

pub mod doc;
pub mod doc_sheet;
pub mod dong_bo;
pub mod ghi;
#[cfg(test)]
mod ghi_tests;
pub mod nhap;
#[cfg(test)]
mod pg_tests;
pub mod xuat_file;

/// Nhóm dữ liệu giữ bảng `nang_luong_ngay` (Cài đặt › D).
pub const NHOM: &str = "so_lieu_nang_luong";

fn loi_he_thong(e: sqlx::Error) -> leptos::prelude::ServerFnError {
    tracing::error!("Năng Lượng: lỗi database: {e}");
    leptos::prelude::ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}
