//! One database as a table row (desktop), with the error line under it when it fails.

use leptos::prelude::*;

use crate::api::databases::DatabaseItem;
use super::super::chung::SMALL_BTN;
use super::chung::{group_chips, size_cell, status_text};
use super::kiem_tra::use_check;
use super::menu::MenuDb;

const TD: &str = "border-b border-ui-line-soft p-2 align-middle text-[0.8125rem]";
pub(super) const MAIN_BADGE: &str = "inline-flex h-5 shrink-0 items-center whitespace-nowrap rounded-full bg-ui-accent-2 px-[7px] text-[0.6875rem] font-semibold text-ui-surface";

#[component]
pub(super) fn HangDb(
    item: DatabaseItem,
    on_timeout: Callback<DatabaseItem>,
    on_rename: Callback<DatabaseItem>,
    on_delete: Callback<DatabaseItem>,
) -> impl IntoView {
    let check = use_check(item.id.clone());
    let checking = check.pending();
    let failing = item.ok == Some(false);
    let (pill, text, sub) = status_text(&item);
    view! {
        <tr data-testid="db-hang" data-db-id=item.id.clone()>
            <td class=TD>
                <span class="flex flex-col items-start gap-0.5">
                    <b class="whitespace-nowrap">{item.name.clone()}</b>
                    {item.is_main.then(|| view! { <span class=MAIN_BADGE>"Chính"</span> })}
                </span>
            </td>
            <td class=TD>
                <div class="max-w-[15rem] break-all font-mono text-[0.6875rem]">{item.host.clone()}</div>
                <div class="text-[0.6875rem] text-ui-muted">{item.provider.clone()}</div>
            </td>
            <td class=TD>
                <span class=format!("inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full px-2 text-[0.6875rem] font-bold {pill}")>{text}</span>
                {(!sub.is_empty()).then(|| view! {
                    <div class=format!("mt-0.5 text-[0.6875rem] {}", if failing { "text-ui-late-ink" } else { "text-ui-muted" })>{sub.clone()}</div>
                })}
            </td>
            <td class=TD>{size_cell(item.used_bytes, item.limit_bytes)}</td>
            <td class=TD>{group_chips(&item.groups)}</td>
            <td class=TD>
                <div class="flex items-center justify-end gap-1">
                    <button type="button" class=SMALL_BTN disabled=move || checking.get() on:click=move |_| { check.dispatch(()); }>
                        {move || if checking.get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                    </button>
                    <MenuDb item=item.clone() on_timeout=on_timeout on_rename=on_rename on_delete=on_delete />
                </div>
            </td>
        </tr>
        {failing.then(|| view! {
            <tr>
                <td colspan="6" class="border-b border-ui-line-soft px-2 pb-2.5">
                    <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink">{item.last_error.clone()}</p>
                </td>
            </tr>
        })}
    }
}
