//! One database as a card (phone, mockup `MNguonDuLieu_CaiDatKhoa_Database`).

use leptos::prelude::*;

use crate::api::databases::DatabaseItem;
use super::chung::{group_chips, size_cell, status_text};
use super::hang::MAIN_BADGE;
use super::kiem_tra::use_check;
use super::menu::MenuDb;

const CARD_BTN: &str = "h-10 flex-1 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:opacity-60";

#[component]
pub(super) fn TheDb(
    item: DatabaseItem,
    on_timeout: Callback<DatabaseItem>,
    on_rename: Callback<DatabaseItem>,
    on_delete: Callback<DatabaseItem>,
) -> impl IntoView {
    let check = use_check(item.id.clone());
    let checking = check.pending();
    let failing = item.ok == Some(false);
    let (pill, text, sub) = status_text(&item);
    let border = if failing { "border-[#f2c9bb]" } else { "border-ui-line" };
    view! {
        <article class=format!("the-noi flex flex-col gap-2 rounded-xl border bg-ui-surface px-3 py-2.5 {border}") data-testid="db-the" data-db-id=item.id.clone()>
            <div class="flex items-center justify-between gap-2">
                <span class="flex items-center gap-1.5">
                    <b class="text-[0.9375rem]">{item.name.clone()}</b>
                    {item.is_main.then(|| view! { <span class=MAIN_BADGE>"Chính"</span> })}
                </span>
                <span class=format!("inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full px-2 text-[0.6875rem] font-bold {pill}")>{text}</span>
            </div>
            <div>
                <div class="break-all font-mono text-xs">{item.host.clone()}</div>
                <div class="text-xs text-ui-muted">{item.provider.clone()}{(!sub.is_empty()).then(|| format!(" · {sub}"))}</div>
            </div>
            <div class="text-[0.8125rem]">{size_cell(item.used_bytes, item.limit_bytes)}</div>
            {group_chips(&item.groups)}
            {failing.then(|| view! {
                <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink">{item.last_error.clone()}</p>
            })}
            <div class="flex items-center gap-1.5">
                <button type="button" class=CARD_BTN disabled=move || checking.get() on:click=move |_| { check.dispatch(()); }>
                    {move || if checking.get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                </button>
                <MenuDb item=item.clone() card=true on_timeout=on_timeout on_rename=on_rename on_delete=on_delete />
            </div>
        </article>
    }
}
