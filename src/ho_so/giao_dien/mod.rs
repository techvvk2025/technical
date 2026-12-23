//! Trang `/ho-so` (danh sách theo hạn) và `/ho-so/:key` (xem file của một hạng mục), cùng cửa sổ "Thêm file / hồ sơ".
//! Mỗi thẻ/cửa sổ một file riêng (xem `pipelines/knowledge/tech-gop-new-ui-spec.md`).

mod chi_tiet;
pub(in crate::ho_so) mod cho_ghi;
mod chon_thu_muc;
mod danh_sach;
mod hang;
pub(in crate::ho_so) mod khung;
mod them_file;
mod tong_quan;

pub use chi_tiet::{HoSoItemPage, HoSoViewerPage};
pub use danh_sach::HoSoListPage;
pub use tong_quan::TongQuanPage;

