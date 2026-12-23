//! Trang Chỉ số điện tòa nhà: người dùng chưa chốt tên cột (G5), để trống chờ bổ sung.

use leptos::prelude::*;

#[component]
pub fn ChiSoToaNhaPage() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-5 md:px-0 md:pt-3.5">
            <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Chỉ số điện tòa nhà"</h1>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted">"Chờ bổ sung"</p>
        </div>
    }
}
