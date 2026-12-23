//! Tool hỗ trợ › Chuyển đổi dữ liệu, phần máy chủ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.
//!
//! - `chu`: đưa giá trị ô về cùng dạng để so · `cot`: tìm dòng tiêu đề, cột nào ứng với cột nào · `dong`: dòng nào là một món
//! - `nguon`: đọc Google Sheet, Excel, Database · `phien`: bản nháp đang làm và mọi lệnh sửa nó · `tinh`: ô nào sẽ đổi
//! - `ghi`: ghi thật, kiểm lại từng ô · `chay`: chạy và trả lại như cũ · `lich_su`, `xuat`: xem lại và tải file
//!
//! Không ghi gì ra ngoài cho tới khi bấm chạy; trước khi ghi luôn đọc lại nguồn, ô nào đã đổi thì bỏ qua và báo.

pub mod chay;
pub mod chu;
pub mod cot;
pub mod dong;
pub mod ghi;
pub mod lich_su;
pub mod nguon;
#[cfg(test)]
mod pg_tests;
pub mod phien;
pub mod tinh;
pub mod xuat;

/// Một bảng đã đọc: mỗi dòng cùng số ô, ô trống là chuỗi rỗng.
pub type Bang = [Vec<String>];
