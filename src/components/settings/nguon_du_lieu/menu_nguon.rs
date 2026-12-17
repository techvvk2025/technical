//! Nút "⋯" của một hàng nguồn: menu Sửa / Tắt nguồn (Bật nguồn) / Xóa nguồn.

use leptos::prelude::*;

const ITEM_CLASS: &str = "block w-full px-3.5 py-2 text-left text-sm text-white transition hover:bg-white/5";

#[component]
pub(super) fn MenuNguon(
    is_active: bool,
    busy: Signal<bool>,
    on_edit: Callback<()>,
    on_toggle: Callback<()>,
    on_delete: Callback<()>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    // Chọn một mục: đóng menu rồi chạy việc
    let pick = move |cb: Callback<()>| move |_| {
        open.set(false);
        cb.run(());
    };
    view! {
        <div class="relative">
            <button
                type="button"
                aria-label="Thêm thao tác"
                aria-haspopup="menu"
                class="h-9 w-9 rounded-lg border border-white/10 text-base leading-none text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60"
                disabled=move || busy.get()
                on:click=move |_| open.update(|o| *o = !*o)
            >
                "⋯"
            </button>
            {move || open.get().then(|| view! {
                // Lớp trong suốt phủ cả màn hình: bấm ra ngoài thì đóng menu
                <div class="fixed inset-0 z-40" on:click=move |_| open.set(false)></div>
                <div role="menu" class="absolute right-0 top-10 z-50 w-44 overflow-hidden rounded-xl border border-white/10 bg-slate-900 py-1 shadow-xl">
                    <button type="button" role="menuitem" class=ITEM_CLASS on:click=pick(on_edit)>"Sửa"</button>
                    <button type="button" role="menuitem" class=ITEM_CLASS on:click=pick(on_toggle)>
                        {if is_active { "Tắt nguồn" } else { "Bật nguồn" }}
                    </button>
                    <button type="button" role="menuitem" class=format!("{ITEM_CLASS} !text-rose-300") on:click=pick(on_delete)>"Xóa nguồn"</button>
                </div>
            })}
        </div>
    }
}
