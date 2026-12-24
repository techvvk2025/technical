//! Tool hỗ trợ › Đổi ID thiết bị (người dùng chốt 24/12/2026, docs/giao-dien/tool-ho-tro.md mục 4).
//!
//! - `soan`: bảng đang soạn của từng người, gợi ý ID, nhận bảng từ Excel / Google Sheet.
//! - `kiem`: luật kiểm tra và gợi ý, không đụng database.
//! - `chay`: xem trước, đổi, làm tiếp, trả lại như cũ, lịch sử.
//! - `tep`: nhận file Excel, trả file tải về.
//!
//! ID cũ được nhớ ở `ma_thiet_bi` (khối nền), nơi đồng bộ Sheet, quét QR, tìm kiếm cùng đọc.

pub mod chay;
pub mod kiem;
pub mod soan;
pub mod tep;
#[cfg(test)]
mod pg_tests;
