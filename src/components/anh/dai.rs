//! Dải ảnh nhỏ đã lưu; bấm hoặc rê chuột vào ảnh để phóng to (không mở tab mới).

use leptos::prelude::*;
use super::{AnhMuc, AnhNho, AnhPhongTo, PhongTo};

/// `co`: lớp Tailwind cỡ ảnh nhỏ (mặc định `size-24` = 96 px).
#[component]
pub fn DaiAnh(anh: Vec<AnhMuc>, #[prop(default = "size-24")] co: &'static str) -> impl IntoView {
    let pt = PhongTo::new();
    let ds = Signal::stored(anh.clone());
    view! {
        <div class="flex flex-wrap gap-2">
            {anh.into_iter().enumerate().map(|(i, a)| view! { <AnhNho pt i src=a.url ten=a.ten nhan=a.nhan co /> }).collect_view()}
            <AnhPhongTo pt anh=ds />
        </div>
    }
}
