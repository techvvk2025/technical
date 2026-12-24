//! Giao diện Năng Lượng: Tổng quan, 4 trang số liệu, Chỉ số điện tòa nhà (chờ bổ sung).

mod nhap;
mod so_lieu;
mod so_sanh;
mod toa_nha;
mod tong_quan;

pub use so_lieu::{DienPage, DienWCafePage, NuocThaiPage, NuocThuyCucPage};
pub use so_sanh::SoSanhText;
pub use toa_nha::ChiSoToaNhaPage;
pub use tong_quan::TongQuanPage;
