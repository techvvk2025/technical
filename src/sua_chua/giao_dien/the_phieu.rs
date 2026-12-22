//! Thẻ phiếu sửa chữa trong danh sách `/sua-chua`.

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::toast::Toasts;
use super::chung::{GHOST_BTN, PRIMARY_BTN, age_border, dash, priority_pill, run_action, status_pill};

#[component]
pub(super) fn RepairRow(item: RepairItem, me: Me, detail: RwSignal<Option<String>>, busy: RwSignal<bool>, changed: Callback<()>, toasts: Toasts) -> impl IntoView {
    let id = item.id.clone();
    let id2 = item.id.clone();
    let can_claim = me.can_handle && item.status == "OPEN" && item.confirm_status.as_deref() != Some("NEED_INFO");
    let status_text = logic::status_label(&item.status, item.confirm_status.as_deref());
    let by = match (&item.claimer, item.status.as_str()) {
        (Some(c), "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP" | "MONITORING") => Some(format!("Nhận sửa: {c}{}", item.claimed_at.as_ref().map(|t| format!(" · {t}")).unwrap_or_default())),
        _ => None,
    };
    let when = match &item.closed_at {
        Some(t) => format!("Đóng {t}"),
        None => format!("Báo {}", item.reported_at),
    };
    view! {
        <div class=format!("rounded-2xl border border-white/10 bg-slate-900/60 p-3.5 sm:p-4 {}", age_border(item.age_level))>
            <div class="flex flex-wrap items-start justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class=priority_pill(&item.priority)>{logic::priority_label(&item.priority)}</span>
                        <span class="font-mono text-xs text-slate-400">{item.code.clone()}</span>
                        <span class=status_pill(&item.status, item.confirm_status.as_deref())>{status_text}</span>
                        {(!item.category.is_empty()).then(|| view! { <span class="text-xs text-slate-500">{item.category.clone()}</span> })}
                    </div>
                    <button type="button" class="mt-1.5 block max-w-full truncate text-left text-base font-medium text-white hover:text-cyan-300" on:click=move |_| detail.set(Some(id.clone()))>
                        {item.target.clone()}
                        {item.equipment_code.clone().map(|c| view! { <span class="ml-2 font-mono text-xs text-slate-400">{c}</span> })}
                    </button>
                    {(!item.location.is_empty()).then(|| view! { <p class="text-sm text-slate-300">"📍 " {item.location.clone()}</p> })}
                    <p class="mt-1 line-clamp-2 text-sm text-slate-400">{item.description.clone()}</p>
                    <p class="mt-1.5 text-xs text-slate-500">
                        {dash(&item.department)} " · " {dash(&item.requester)} " · " {when} " · " {format!("{} {}", item.quantity, item.unit)}
                        {(item.photos > 0).then(|| format!(" · 📷 {}", item.photos))}
                    </p>
                    {by.map(|b| view! { <p class="text-xs text-emerald-300/80">{b}</p> })}
                </div>
                <div class="flex shrink-0 flex-wrap gap-2">
                    {can_claim.then(|| view! {
                        <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| run_action(toasts, busy, suachua_claim(id2.clone()), changed)>"Nhận sửa"</button>
                    })}
                    <button type="button" class=GHOST_BTN on:click={ let id = item.id.clone(); move |_| detail.set(Some(id.clone())) }>"Chi tiết"</button>
                </div>
            </div>
        </div>
    }
}

// ================================================================ Chọn ảnh
