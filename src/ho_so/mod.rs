//! GÓI HỒ SƠ KỸ THUẬT: danh mục hồ sơ đọc từ Google Sheet, file lưu trên Google Drive, thêm/gia hạn file ngay trong app
//! (tải lên Drive và ghi ngược vào Sheet).
//!
//! Gói đóng kín giống Lịch tiệc: phần còn lại của ứng dụng chỉ dùng qua các "cửa" dưới đây. Ranh giới được canh bằng
//! `tests/ho_so_isolation.rs`.
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/hoso/...`) và kiểu dữ liệu | `src/apps.rs` (đối chiếu tên hàm), giao diện |
//! | `pages` | trang `/ho-so`, `/ho-so/:key`, `/ho-so/:key/xem/:id` (xem file toàn màn hình), `/ho-so/huong-dan` và `/ho-so/huong-dan/xem/:id` (Hướng dẫn vận hành) | `src/app.rs` (bảng đường dẫn) |
//! | `ui` | panel Cài đặt → Nguồn dữ liệu → Hồ sơ kỹ thuật | trang Cài đặt |
//! | `http` | `GET /ho-so/tep/{id}` (xem/tải file), `POST /ho-so/them` (thêm/gia hạn), `POST /ho-so/huong-dan/them` (thêm hướng dẫn / file) | `src/main.rs` |
//! | `sync` | việc nền: đưa file đã lưu lên Drive, ghi Sheet | `src/server/scheduler.rs` |

pub mod api;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))] // phần tính cho server không dùng trên trình duyệt
mod logic;
mod giao_dien;
mod huong_dan;
mod settings;
mod upload;
#[cfg(feature = "ssr")]
mod server;

/// Các trang (gắn vào bảng đường dẫn ở `src/app.rs`).
pub mod pages {
    pub use super::giao_dien::{HoSoItemPage, HoSoListPage, HoSoViewerPage, TongQuanPage};
    pub use super::huong_dan::giao_dien::{HuongDanPage, HuongDanXemPage};
}

/// Thành phần giao diện đặt vào trang của module khác.
pub mod ui {
    pub use super::settings::HoSoSourcePanel;
    pub use super::upload::{pick, send_fields, Picked};
}

/// Việc nền: đưa file đã lưu lên Google Drive và ghi Sheet.
#[cfg(feature = "ssr")]
pub mod sync {
    pub use super::server::hang_cho::{secs_until_next, tick};
}

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::http::{add_handler, file_handler};
    pub use super::server::xuat_file::export_handler;
    pub use super::huong_dan::server::add_handler as huong_dan_add_handler;
}
