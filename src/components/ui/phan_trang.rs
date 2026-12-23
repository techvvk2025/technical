//! Thanh phân trang và ô chọn dùng chung cho các bảng dài.

use leptos::prelude::*;

use crate::api::du_lieu_chung::cac_trang;
use crate::components::format::fmt_int;

pub const CHON: &str = "h-9 max-w-[13.75rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";
const NUT_TRANG: &str = "inline-flex h-8 min-w-8 items-center justify-center rounded-lg border px-2 text-xs disabled:cursor-not-allowed disabled:opacity-50";

#[component]
pub fn PhanTrang(trang: i64, tong: i64, on_toi: Callback<i64>) -> impl IntoView {
    let toi = move |t: i64| on_toi.run(t);
    let (het_truoc, het_sau) = (trang <= 1, trang >= tong);
    let thuong = "border-ui-line-strong bg-ui-surface text-ui-ink";
    (tong > 1).then(|| view! {
        <nav class="flex flex-wrap items-center justify-end gap-1" aria-label="Trang">
            <button type="button" class=format!("{NUT_TRANG} {thuong}") aria-label="Trang trước" disabled=het_truoc on:click=move |_| toi(trang - 1)>"‹"</button>
            {cac_trang(trang, tong).into_iter().map(|t| if t == 0 {
                view! { <span class="px-1 text-xs text-ui-muted">"…"</span> }.into_any()
            } else {
                let c = if t == trang { "border-ui-accent-2 font-semibold text-ui-accent" } else { thuong };
                view! { <button type="button" class=format!("{NUT_TRANG} {c}") aria-current=(t == trang).then_some("page") on:click=move |_| toi(t)>{fmt_int(t)}</button> }.into_any()
            }).collect_view()}
            <button type="button" class=format!("{NUT_TRANG} {thuong}") aria-label="Trang sau" disabled=het_sau on:click=move |_| toi(trang + 1)>"›"</button>
        </nav>
    })
}
