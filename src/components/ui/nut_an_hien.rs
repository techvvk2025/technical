use leptos::prelude::*;

/// Nút thu gọn của khung dạng bảng, biểu đồ (người dùng 21/12/2026: "dạng bảng đều thu gọn hết"): "Ẩn ▴" khi đang mở, "Hiện ▾" khi
/// đang thu gọn. Mở trang thì mọi khung thu gọn (`mo` khởi tạo `false`).
#[component]
pub fn NutAnHien(mo: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="inline-flex min-h-8 cursor-pointer items-center rounded-md border border-ui-line-strong bg-ui-surface px-2 text-xs text-ui-ink-2 hover:bg-ui-chip-soft"
            aria-expanded=move || mo.get().to_string()
            data-testid="nut-an-hien"
            on:click=move |_| mo.update(|m| *m = !*m)
        >
            {move || if mo.get() { "Ẩn ▴" } else { "Hiện ▾" }}
        </button>
    }
}
