//! Khung ảnh dùng chung cho mọi thẻ (Sửa chữa; sau này Danh sách thiết bị, vật tư). Cách dùng: `read.md` mục 9n.
//!
//! - `nen`: chọn ảnh, nén trên trình duyệt (1600 px, JPEG 0,8), gửi lên địa chỉ do thẻ truyền vào.
//! - `HangGuiAnh`: gửi ảnh ngầm sau khi form đã lưu và đóng (context, tạo ở `app.rs`).
//! - `AnhChon`: ô chọn ảnh + xem trước + bỏ ảnh, giới hạn số ảnh.
//! - `DaiAnh`: dải ảnh nhỏ (đã lưu trên server), bấm/rê chuột để phóng to.
//! - `AnhNho` + `AnhPhongTo` + `PhongTo`: phần phóng to, dùng riêng khi cần ghép ảnh nhỏ vào chỗ khác.

mod chon;
mod dai;
mod hang_gui;
pub mod nen;
mod phong_to;

pub use chon::AnhChon;
pub use dai::DaiAnh;
pub use hang_gui::HangGuiAnh;
pub use nen::Picked;
pub use phong_to::{AnhNho, AnhPhongTo, PhongTo};

/// Một ảnh để hiện: địa chỉ ảnh, tên (chữ thay ảnh, chú thích khi phóng to), nhãn phụ tùy chọn
/// (ví dụ "chờ tải lên Drive", hiện ở mép dưới ảnh nhỏ và dưới ảnh lớn).
#[derive(Clone, Debug, PartialEq)]
pub struct AnhMuc {
    pub url: String,
    pub ten: String,
    pub nhan: Option<String>,
}
