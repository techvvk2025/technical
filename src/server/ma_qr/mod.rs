//! Tool hỗ trợ › Tạo mã QR code, phần máy chủ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.
//!
//! - `ve`: tạo mã trong app, đọc lại để kiểm, ảnh PNG, SVG · `chu`: chữ trên tem vẽ bằng nét của phông có sẵn trong app
//! - `trang`: xếp tem lên trang, ra SVG và PDF · `mau`: mẫu, các bản đã lưu, danh sách mã · `lich_su`: quét, in, các bản
//! - `tai`: đọc lại trước khi xuất, đường dẫn tải ảnh, in, tải PDF, ZIP · `thiet_bi`: ô Mã QR ở Chi tiết thiết bị
//!
//! Mã chỉ chứa địa chỉ app + mã ngắn của mẫu + mã; không chứa dữ liệu của thiết bị.

pub mod chu;
pub mod lich_su;
pub mod mau;
#[cfg(test)]
mod pg_tests;
pub mod tai;
pub mod thiet_bi;
pub mod trang;
pub mod ve;
