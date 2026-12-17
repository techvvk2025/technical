//! One key as table rows (desktop): the 6-cell row, and under it the error block when the key is failing.

use leptos::prelude::*;

use crate::api::google_keys::GoogleKeyItem;
use super::super::chung::{ACCENT_BTN, APP_CHIP, DeleteTarget, SMALL_BTN, app_labels, status_text};
use super::khoi_loi::KhoiLoi;
use super::kiem_tra::use_check;
use super::menu_khoa::MenuKhoa;
use super::nut_chep::NutChep;

const TD: &str = "border-b border-ui-line-soft p-2 align-middle text-[13px]";

#[component]
pub(super) fn HangKhoa(
    item: GoogleKeyItem,
    default_key: Option<GoogleKeyItem>,
    on_replace: Callback<GoogleKeyItem>,
    on_rename: Callback<GoogleKeyItem>,
    on_delete: Callback<DeleteTarget>,
) -> impl IntoView {
    let check = use_check(item.id.clone(), item.name.clone());
    let checking = check.pending();
    let failing = item.ok == Some(false);
    let (pill, text, sub) = status_text(&item);
    let labels = app_labels(&item.apps);
    let item_replace = item.clone();
    let replace_class = if failing { ACCENT_BTN } else { SMALL_BTN };
    view! {
        <tr data-testid="khoa-hang" data-key-id=item.id.clone()>
            <td class=TD>
                <span class="flex flex-col items-start gap-0.5">
                    <b class="whitespace-nowrap">{item.name.clone()}</b>
                    {item.is_default.then(|| view! {
                        <span class="inline-flex h-5 shrink-0 items-center whitespace-nowrap rounded-full bg-ui-accent-2 px-[7px] text-[11px] font-semibold text-ui-surface">"Mặc định"</span>
                    })}
                </span>
            </td>
            <td class=TD>
                <span class="inline-flex items-center gap-1.5">
                    <span class="max-w-[200px] break-all font-mono text-[11px]" data-testid="khoa-email">{item.email.clone()}</span>
                    <NutChep email=item.email.clone() />
                </span>
            </td>
            <td class=TD>
                <span class=format!("inline-flex h-[22px] items-center whitespace-nowrap rounded-full px-2 text-[11px] font-bold {pill}")>{text}</span>
                {(!sub.is_empty()).then(|| view! {
                    <div class=format!("mt-0.5 text-[11px] {}", if failing { "text-ui-late-ink" } else { "text-ui-muted" })>{sub.clone()}</div>
                })}
            </td>
            <td class=TD>
                <div class="flex max-w-[190px] flex-wrap gap-1">
                    {labels.iter().map(|l| view! { <span class=APP_CHIP>{*l}</span> }).collect_view()}
                </div>
            </td>
            <td class=format!("{TD} whitespace-nowrap !text-xs text-ui-muted")>
                {item.uploaded_at.clone()}
                {(!item.uploaded_by_name.is_empty()).then(|| view! { <br />{item.uploaded_by_name.clone()} })}
            </td>
            <td class=TD>
                <div class="flex items-center justify-end gap-1">
                    <button type="button" class=SMALL_BTN disabled=move || checking.get() on:click=move |_| { check.dispatch(()); }>
                        {move || if checking.get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                    </button>
                    <button type="button" class=replace_class on:click=move |_| on_replace.run(item_replace.clone())>"Thay khóa"</button>
                    <MenuKhoa item=item.clone() default_key=default_key on_rename=on_rename on_delete=on_delete />
                </div>
            </td>
        </tr>
        {failing.then(|| view! {
            <tr>
                <td colspan="6" class="border-b border-ui-line-soft px-2 pb-2.5"><KhoiLoi item=item.clone() /></td>
            </tr>
        })}
    }
}
