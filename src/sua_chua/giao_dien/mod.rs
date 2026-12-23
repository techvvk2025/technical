//! Trang `/sua-chua`: danh sách yêu cầu theo trạng thái, form báo sửa (kèm ảnh), cửa sổ chi tiết và ghi kết quả.
//! Mọi cửa sổ nằm giữa màn hình (dùng `Modal`); giao diện tự co theo điện thoại. Quyền do máy chủ quyết định (`allowed`).
//! Mỗi thẻ/cửa sổ một file riêng (xem `pipelines/knowledge/tech-gop-new-ui-spec.md`).

mod anh;
mod bao_sua;
mod cai_dat_ky_thuat;
mod cap_nhat;
mod chi_tiet;
mod chung;
mod danh_sach;
mod ket_qua;
mod nhan_sua;
mod thao_tac;
mod the_phieu;
mod thiet_bi_links;
mod tong_quan;
mod vat_tu;

pub use cai_dat_ky_thuat::{SupportDepartmentBox, TechDepartmentBox};
pub use danh_sach::SuaChuaPage;
pub use tong_quan::TongQuanPage;
pub use thiet_bi_links::DeviceRepairLinks;
