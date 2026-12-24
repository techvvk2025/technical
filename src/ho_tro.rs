//! KHỐI HỖ TRỢ (`khoi_ho_tro`): Tool hỗ trợ. Dùng khối nền, không gọi lên khối ứng dụng, không gọi sang khối thẻ.
#![recursion_limit = "256"]

pub use khoi_nen::{api, apps, browser, components, state};

pub mod tool;

#[cfg(feature = "ssr")]
pub mod server {
    pub use khoi_nen::server::*;

    pub mod chuyen_doi;
    pub mod doi_ma;
    pub mod ma_qr;
}
