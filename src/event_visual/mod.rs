//! GÓI LỊCH TIỆC (Lịch tháng, Lịch tuần, chi tiết phiếu BEO, mô phỏng sân khấu, ghép tiệc ↔ phiếu, quét mail).
//!
//! Gói này đóng kín: phần còn lại của ứng dụng CHỈ được dùng Lịch tiệc qua năm "cửa" dưới đây, không với vào file bên trong.
//! Nhờ vậy sửa hay thêm module khác không làm hỏng Lịch tiệc, và sửa bên trong Lịch tiệc không buộc phải sửa chỗ khác.
//! Ranh giới được canh bằng `tests/lich_tiec_isolation.rs` (test hỏng nghĩa là có ai đó đã với vào bên trong).
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/events/...`) và kiểu dữ liệu trao đổi | trang chủ, hộp đồng bộ Google Sheet |
//! | `pages` | các trang: Lịch tháng, Lịch tuần, chi tiết, xem file BEO/layout, sân khấu | `src/app.rs` (bảng đường dẫn) |
//! | `ui` | thẻ trang chủ (`UpcomingCard`, `MonthCard`) và panel Cài đặt (`MailScanPanel`, `MatchPanel`) | trang chủ, Cài đặt |
//! | `http` | đường dẫn thuần HTTP: `GET /events/{id}/pdf` và `GET /events/{id}/layout-pdf` | `src/main.rs` |
//! | `sync` | đồng bộ lịch Banquet từ Google Sheet | test tích hợp |
//!
//! Việc của gói và các phụ thuộc được phép (danh sách trắng) nằm trong `tests/lich_tiec_isolation.rs`.

pub mod api;
mod giao_dien;
mod home;
mod settings;
mod stage_text;
#[cfg(feature = "ssr")]
mod server;

/// Các trang (gắn vào bảng đường dẫn ở `src/app.rs`).
pub mod pages {
    pub use super::giao_dien::{BeoViewerPage, EventPage, LayoutViewerPage, StageScreen};
    pub use super::giao_dien::{LichThangPage, LichTuanPage};
}

/// Thành phần giao diện đặt vào trang của module khác.
pub mod ui {
    pub use super::home::{MonthCard, UpcomingCard};
    pub use super::settings::{MailScanPanel, MatchPanel};
}

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::events::{layout_pdf_handler, pdf_handler};
}

/// Đồng bộ lịch Banquet từ Google Sheet, chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod sync {
    pub use super::server::banquet::{run_rows, run_rows_as};
    pub use super::server::mail_settings::bootstrap_from_env as bootstrap_mail_settings;
}
