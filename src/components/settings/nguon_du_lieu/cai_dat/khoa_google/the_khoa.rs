//! One key as a card (phone, mockup `MNguonDuLieu_KhoaGoogle`), with the error block under the card body when failing.

use leptos::prelude::*;

use crate::api::google_keys::GoogleKeyItem;
use super::super::chung::{APP_CHIP, DeleteTarget, app_labels, card_line, status_text};
use super::khoi_loi::KhoiLoi;
use super::kiem_tra::use_check;
use super::menu_khoa::MenuKhoa;
use super::nut_chep::NutChep;

const CARD_BTN: &str = "h-10 flex-1 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:opacity-60";
const CARD_ACCENT: &str = "h-10 flex-1 whitespace-nowrap rounded-[10px] border-0 bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface transition hover:bg-ui-accent disabled:opacity-60";

#[component]
pub(super) fn TheKhoa(
    item: GoogleKeyItem,
    default_key: Option<GoogleKeyItem>,
    on_replace: Callback<GoogleKeyItem>,
    on_rename: Callback<GoogleKeyItem>,
    on_delete: Callback<DeleteTarget>,
) -> impl IntoView {
    let check = use_check(item.id.clone(), item.name.clone());
    let checking = check.pending();
    let failing = item.ok == Some(false);
    let (pill, text, _) = status_text(&item);
    let labels = app_labels(&item.apps);
    let line = card_line(&item);
    let item_replace = item.clone();
    let border = if failing { "border-[#f2c9bb]" } else { "border-ui-line" };
    view! {
        <article class=format!("the-noi flex flex-col gap-2 rounded-xl border bg-ui-surface px-3 py-2.5 {border}") data-testid="khoa-the" data-key-id=item.id.clone()>
            <div class="flex items-center justify-between gap-2">
                <span class="flex items-center gap-1.5">
                    <b class="text-[0.9375rem]">{item.name.clone()}</b>
                    {item.is_default.then(|| view! {
                        <span class="inline-flex h-5 shrink-0 items-center whitespace-nowrap rounded-full bg-ui-accent-2 px-[7px] text-[0.6875rem] font-semibold text-ui-surface">"Mặc định"</span>
                    })}
                </span>
                <span class=format!("inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full px-2 text-[0.6875rem] font-bold {pill}")>{text}</span>
            </div>
            <div class="flex items-center gap-1.5">
                <span class="min-w-0 flex-1 break-all font-mono text-xs" data-testid="khoa-email">{item.email.clone()}</span>
                <NutChep email=item.email.clone() card=true />
            </div>
            <div class="flex flex-wrap gap-1">
                {labels.iter().map(|l| view! { <span class=APP_CHIP>{*l}</span> }).collect_view()}
            </div>
            <div class="text-xs text-ui-muted">
                {if failing {
                    view! { <span class="font-semibold text-ui-late-ink">{line}</span> }.into_any()
                } else {
                    view! { <span>{line}</span> }.into_any()
                }}
            </div>
            <div class="flex items-center gap-1.5">
                <button type="button" class=CARD_BTN disabled=move || checking.get() on:click=move |_| { check.dispatch(()); }>
                    {move || if checking.get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                </button>
                <button type="button" class=if failing { CARD_ACCENT } else { CARD_BTN } on:click=move |_| on_replace.run(item_replace.clone())>"Thay khóa"</button>
                <MenuKhoa item=item.clone() default_key=default_key card=true on_rename=on_rename on_delete=on_delete />
            </div>
            {failing.then(|| view! {
                <div class="-mx-3 -mb-2.5 rounded-b-xl border-t border-[#f2c9bb] bg-[#fff6f3] px-3 py-2.5"><KhoiLoi item=item.clone() flat=true /></div>
            })}
        </article>
    }
}
