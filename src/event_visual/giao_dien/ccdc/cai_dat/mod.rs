//! GIAO DIỆN thẻ 2 "Cài đặt" (bản vẽ `CheckThietBi_CaiDat`), theo thứ tự trên bản vẽ:
//! ô 12 nguồn dữ liệu + người được sửa (`nguon.rs`) · ô 11 Danh mục thiết bị (`danh_muc.rs`) · ô 13 Nhóm thiết bị
//! (`nhom.rs`) · ô 14 Sảnh – số line (`sanh.rs`) · ô 6 Thông số tiêu chuẩn theo loại sự kiện (`tieu_chuan.rs`).

mod cach_tinh;
mod danh_muc;
mod loai_su_kien;
mod nguon;
mod nhom;
mod sanh;
mod tieu_chuan;
mod tu_khoa;

use crate::event_visual::api::ccdc::CcdcSettings;
use leptos::prelude::*;

#[component]
pub fn TheCaiDat(s: CcdcSettings, tai_lai: Callback<()>) -> impl IntoView {
    view! {
        <nguon::Nguon s=s.clone() tai_lai/>
        <danh_muc::DanhMuc s=s.clone() tai_lai/>
        <nhom::Nhom s=s.clone() tai_lai/>
        <sanh::Sanh s=s.clone() tai_lai/>
        <loai_su_kien::LoaiSuKien s=s.clone() tai_lai/>
        <cach_tinh::CachTinh s=s.clone() tai_lai/>
        <cach_tinh::HeSo s=s.clone() tai_lai/>
        <tieu_chuan::TieuChuan s=s.clone() tai_lai/>
        <tu_khoa::TuKhoa s=s.clone() thuc_uong=false tai_lai/>
        <tu_khoa::TuKhoa s thuc_uong=true tai_lai/>
    }
}

/// Khung dạng bảng đang mở (`true`) hay thu gọn (người dùng chọn 2c, 21/12/2026: mở trang thì thu gọn hết). Tạo ở trang
/// (`ChecksCcdcPage`) để bấm Lưu (tải lại thẻ Cài đặt) không làm khung đang mở bị thu lại.
#[derive(Clone, Copy)]
pub struct MoKhung {
    pub danh_muc: RwSignal<bool>,
    pub nhom: RwSignal<bool>,
    pub sanh: RwSignal<bool>,
    pub tieu_chuan: RwSignal<bool>,
    pub loai: RwSignal<bool>,
    pub cach_tinh: RwSignal<bool>,
    pub he_so: RwSignal<bool>,
    pub tu_khoa_mon: RwSignal<bool>,
    pub tu_khoa_thuc_uong: RwSignal<bool>,
}

impl MoKhung {
    pub fn moi() -> Self {
        let dong = || RwSignal::new(false);
        MoKhung { danh_muc: dong(), nhom: dong(), sanh: dong(), tieu_chuan: dong(), loai: dong(), cach_tinh: dong(), he_so: dong(), tu_khoa_mon: dong(), tu_khoa_thuc_uong: dong() }
    }
}

/// Câu lỗi của hàm server.
pub(super) fn loi(e: &leptos::prelude::ServerFnError) -> String {
    super::super::khung::err_text(e)
}

/// Ô chọn bộ phận của các khung theo bộ phận (Loại sự kiện riêng, Cách tính, Hệ số, Thông số tiêu chuẩn, bảng từ khóa):
/// một bộ lọc chung (`bptc` trên đường dẫn), đổi ở khung nào thì mọi khung đổi theo.
#[component]
pub fn LocBoPhan(s: CcdcSettings) -> impl IntoView {
    let navigate = leptos_router::hooks::use_navigate();
    let bp = s.bo_phan_tc.clone();
    let on_bp = move |ev: leptos::ev::Event| navigate(&format!("{}?tab=cai-dat&bptc={}", super::DUONG_DAN, event_target_value(&ev)), Default::default());
    let opts = s.bo_phan_chon.iter().map(|b| view! { <option value=b.ma.clone() selected=b.ma == bp>{b.ten.clone()}</option> }).collect_view();
    view! {
        <label class="flex min-h-9 items-center gap-2 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm">
            <span class="text-ui-muted">"Bộ phận"</span>
            <select class="cursor-pointer border-0 bg-transparent font-semibold" on:change=on_bp>{opts}</select>
        </label>
    }
}

/// Lưu một khung: gọi `f`, báo kết quả vào `msg`, tải lại thẻ khi xong.
pub(super) fn luu_khung<F, Fut>(dang: RwSignal<bool>, msg: RwSignal<Option<Result<String, String>>>, tai_lai: Callback<()>, f: F)
where
    F: FnOnce() -> Fut + 'static,
    Fut: std::future::Future<Output = Result<String, ServerFnError>> + 'static,
{
    dang.set(true);
    msg.set(None);
    leptos::task::spawn_local(async move {
        match f().await {
            Ok(m) => {
                msg.set(Some(Ok(m)));
                tai_lai.run(());
            }
            Err(e) => msg.set(Some(Err(loi(&e)))),
        }
        dang.set(false);
    });
}
