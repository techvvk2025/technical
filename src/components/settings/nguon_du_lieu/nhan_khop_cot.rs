//! Nhãn khớp cột của một hàng nguồn (TASK-182): "✔ Đủ N/N cột" (xanh) hoặc "✖ Thiếu cột A, B ▾" (đỏ, bấm mở Chi tiết lỗi).
//! Chỉ đọc các trường có sẵn trong `SheetSourceItem`: không có Resource, không gọi máy chủ.

use leptos::prelude::*;
use crate::api::sheet_sources::SheetSourceItem;
use super::chung::match_label;

#[component]
pub(super) fn NhanKhopCot(item: SheetSourceItem, open: Signal<bool>, on_toggle: Callback<()>, #[prop(optional)] key_error: bool) -> impl IntoView {
    match_label(&item, key_error).map(|(ok, text)| render(&item, ok, text, open, on_toggle))
}

fn render(item: &SheetSourceItem, ok: bool, text: String, open: Signal<bool>, on_toggle: Callback<()>) -> impl IntoView {
    let rows = item.row_errors + item.row_warnings;
    let row_chip = (ok && rows > 0).then(|| {
        let mut parts = Vec::new();
        if item.row_errors > 0 {
            parts.push(format!("{} dòng lỗi", item.row_errors));
        }
        if item.row_warnings > 0 {
            parts.push(format!("{} cảnh báo", item.row_warnings));
        }
        let text = format!("⚠ {}", parts.join(", "));
        view! {
            <button
                type="button"
                class="rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs font-medium text-amber-200 transition hover:bg-amber-400/25"
                data-testid="nhan-dong-loi"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| on_toggle.run(())
            >
                {move || format!("{text}\u{a0}{}", if open.get() { "▴" } else { "▾" })}
            </button>
        }
    });
    let main = if ok {
        view! {
            <span class="rounded-full bg-emerald-400/15 px-2.5 py-0.5 text-xs font-medium text-ui-ok" data-testid="nhan-khop-cot" data-ok="true">
                "✔ "{text}
            </span>
        }
        .into_any()
    } else {
        view! {
            <button
                type="button"
                class="rounded-full bg-rose-400/15 px-2.5 py-0.5 text-xs font-medium text-ui-danger transition hover:bg-rose-400/25"
                data-testid="nhan-khop-cot"
                data-ok="false"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| on_toggle.run(())
            >
                {move || format!("✖ {text}\u{a0}{}", if open.get() { "▴" } else { "▾" })}
            </button>
        }
        .into_any()
    };
    view! { <div class="mt-1.5 flex flex-wrap items-center gap-1.5">{main}{row_chip}</div> }
}
