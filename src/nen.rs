//! KHỐI NỀN (`khoi_nen`): phần dùng chung và phần máy chủ của Bảo trì. Không được gọi lên khối thẻ, khối hỗ trợ hay khối ứng dụng.
//!
//! App dựng thành 4 khối, lần lượt từng khối, để mỗi lần dựng cần ít RAM (người dùng chốt tối đa 4 GB, 23/12/2026):
//! `src/nen.rs` (khối nền) → `src/the.rs` (các thẻ), `src/ho_tro.rs` (Tool hỗ trợ) → `src/lib.rs` (ứng dụng). Cách thêm tool, thẻ mới: `docs/quy-trinh-repo.md` mục 5.1.
#![recursion_limit = "256"]

pub mod api;
pub mod apps;
pub mod browser;
pub mod components;
pub mod state;

/// Danh sách file Sheet và cột của Năng Lượng: Nguồn dữ liệu và Khóa Google cũng cần.
pub mod nang_luong {
    pub mod cot;
}

/// Tên app.
pub mod home {
    pub mod config;
}

#[cfg(feature = "ssr")]
pub mod server;
