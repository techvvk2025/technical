//! Trang "Hướng dẫn vận hành" của Hồ sơ (chốt 22/12/2026, `docs/giao-dien/ho-so.md`):
//! nguồn là tab "HUONG DAN VAN HANH" trong file Sheet của Hồ sơ và thư mục Drive "Huong dan van hanh" trong thư mục gốc
//! Hồ sơ; nhóm lọc là Nhóm thiết bị của Danh sách thiết bị.
//!
//! | File | Nội dung |
//! |---|---|
//! | `api.rs` | kiểu dữ liệu, hàm server (lộ ra qua `ho_so::api`) |
//! | `logic.rs` | đọc cột, lọc, đếm nhóm, kế hoạch ghi ô (hàm thuần, có test) |
//! | `server.rs` | đọc Sheet/Drive/database, thêm hướng dẫn, `POST /ho-so/huong-dan/them` (chỉ server) |
//! | `giao_dien/` | trang danh sách (`trang.rs`), một dòng/thẻ (`hang.rs`), cửa sổ thêm (`them.rs`), xem file (`xem.rs`) |

pub mod api;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
mod logic;
pub(super) mod giao_dien;
#[cfg(feature = "ssr")]
pub(super) mod server;
