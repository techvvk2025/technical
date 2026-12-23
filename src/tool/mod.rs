//! TOOL HỖ TRỢ: các công cụ không dùng hằng ngày. Mỗi công cụ một mục con ở menu trái, chỉ dùng trên máy tính, ai được cấp
//! quyền mới thấy, không có thẻ ở Trang chủ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.
//!
//! - Chuyển đổi dữ liệu (`/tool/chuyen-doi`): đọc nhiều nguồn, so sánh, điền, lịch sử. Phần xử lý ở `server/chuyen_doi`.
//! - Dữ liệu chung (không có trên menu, `/tool/du-lieu-chung`): So sánh nguồn, Lịch sử, Đồng bộ lại. Phần xử lý ở `server/du_lieu_chung`.
//! - Tạo mã QR code: chưa có.

pub mod api;
pub mod kieu;
mod giao_dien;

pub mod pages {
    pub use super::giao_dien::{chuyen_doi::ChuyenDoiPage, DuLieuChungPage};
}

pub mod ui {
    pub use super::giao_dien::{href_muc, HREF};
}
