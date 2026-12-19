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

/// Câu lỗi của hàm server.
pub(super) fn loi(e: &leptos::prelude::ServerFnError) -> String {
    super::super::khung::err_text(e)
}
