//! GIAO DIỆN thẻ 2 "Cài đặt" (bản vẽ `CheckThietBi_CaiDat`), theo thứ tự trên bản vẽ:
//! ô 12 nguồn dữ liệu + người được sửa (`nguon.rs`) · ô 11 Danh mục thiết bị (`danh_muc.rs`) · ô 14 Sảnh – số line
//! (`sanh.rs`) · ô 6 Thông số tiêu chuẩn theo loại sự kiện (`tieu_chuan.rs`). Ô 13 Nhóm thiết bị: tính sau (chưa làm).

mod danh_muc;
mod nguon;
mod sanh;
mod tieu_chuan;

use crate::event_visual::api::ccdc::CcdcSettings;
use leptos::prelude::*;

#[component]
pub fn TheCaiDat(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    view! {
        <nguon::Nguon s=s.clone() tai_lai/>
        <danh_muc::DanhMuc s=s.clone() tai_lai/>
        <sanh::Sanh s=s.clone() tai_lai/>
        <tieu_chuan::TieuChuan s tai_lai/>
    }
}

/// Khung dạng bảng đang mở (`true`) hay thu gọn (người dùng chọn 2c, 21/12/2026: mở trang thì thu gọn hết). Tạo ở trang
/// (`ChecksCcdcPage`) để bấm Lưu (tải lại thẻ Cài đặt) không làm khung đang mở bị thu lại.
#[derive(Clone, Copy)]
pub struct MoKhung {
    pub danh_muc: RwSignal<bool>,
    pub sanh: RwSignal<bool>,
    pub tieu_chuan: RwSignal<bool>,
}

impl MoKhung {
    pub fn moi() -> Self {
        MoKhung { danh_muc: RwSignal::new(false), sanh: RwSignal::new(false), tieu_chuan: RwSignal::new(false) }
    }
}

/// Câu lỗi của hàm server.
pub(super) fn loi(e: &leptos::prelude::ServerFnError) -> String {
    super::super::khung::err_text(e)
}
