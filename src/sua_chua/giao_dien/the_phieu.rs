//! Thẻ phiếu sửa chữa trong danh sách `/sua-chua`.

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::toast::Toasts;
use super::chung::{GHOST_BTN, PRIMARY_BTN, PhanHoi, age_border, age_label, dash, priority_pill, run_action, status_pill};
use super::thao_tac::CardAction;

/// Nút chính theo trạng thái (sua-chua.md mục 2), máy chủ quyết ai thấy (`item.allowed`):
/// Mới → Nhận sửa · Cần bổ sung → Bổ sung thông tin (người báo) · Đang sửa → Ghi kết quả + ⋯ Trả lại hàng đợi ·
/// Thiếu vật tư → Thêm vật tư · Chờ nhà thầu → Cập nhật nhà thầu · Chờ duyệt → Duyệt, Trả lại ·
/// Đang theo dõi → Ghi kết quả · Đề xuất hủy → Duyệt hủy (Admin).
#[component]
pub(super) fn RepairRow(
    item: RepairItem,
    detail: RwSignal<Option<(String, String)>>,
    action: RwSignal<Option<(CardAction, String)>>,
    busy: RwSignal<bool>,
    changed: Callback<()>,
    toasts: Toasts,
) -> impl IntoView {
    let id = item.id.clone();
    let a = item.allowed;
    let can_detail = item.can_detail;
    let title = item.category.clone();
    let open_detail = { let id = id.clone(); let title = title.clone(); move || detail.set(Some((id.clone(), title.clone()))) };
    let open_detail2 = open_detail.clone();
    let main_btn = {
        let id_btn = id.clone();
        let btn = move |label: &'static str, act: CardAction| {
            let id = id_btn.clone();
            view! { <button type="button" class=format!("{PRIMARY_BTN} flex-[2] sm:flex-none") on:click=move |_| action.set(Some((act, id.clone())))>{label}</button> }.into_any()
        };
        if a.claim {
            Some(btn("Nhận sửa", CardAction::Claim))
        } else if a.approve {
            let (id, back) = (id.clone(), id.clone());
            Some(view! {
                <button type="button" class=format!("{PRIMARY_BTN} flex-[2] sm:flex-none") disabled=move || busy.try_get().unwrap_or(true) on:click=move |_| run_action(toasts, busy, suachua_result_decide(id.clone(), true, String::new()), changed)>"Duyệt"</button>
                <button type="button" class=format!("{GHOST_BTN} flex-1 whitespace-nowrap !px-2 sm:flex-none sm:!px-4") on:click=move |_| action.set(Some((CardAction::Return, back.clone())))>"Trả lại"</button>
            }.into_any())
        } else if a.parts {
            Some(btn("Thêm vật tư", CardAction::Parts))
        } else if a.vendor {
            Some(btn("Cập nhật nhà thầu", CardAction::Vendor))
        } else if a.supplement {
            Some(btn("Bổ sung thông tin", CardAction::Supplement))
        } else if a.result {
            Some(btn("Ghi kết quả", CardAction::Result))
        } else if a.scrap_decide {
            Some(btn("Duyệt hủy", CardAction::ScrapDecide))
        } else {
            None
        }
    };
    let menu_open = RwSignal::new(false);
    let release = a.release.then(|| {
        let id = id.clone();
        view! {
            <div class="relative">
                <button type="button" class=format!("{GHOST_BTN} px-3") aria-label="Thêm thao tác" aria-expanded=move || menu_open.get().to_string() on:click=move |_| menu_open.update(|o| *o = !*o)>"⋯"</button>
                {move || menu_open.get().then(|| {
                    let id = id.clone();
                    view! {
                        <div class="absolute right-0 top-10 z-20 min-w-44 rounded-xl border border-white/10 bg-slate-900 p-1 shadow-xl">
                            <button type="button" class="w-full rounded-lg px-3 py-2 text-left text-sm text-slate-200 hover:bg-white/10" disabled=move || busy.try_get().unwrap_or(true)
                                on:click=move |_| { menu_open.set(false); run_action(toasts, busy, suachua_release(id.clone(), String::new()), changed); }>"Trả lại hàng đợi"</button>
                        </div>
                    }
                })}
            </div>
        }
    });
    let status_text = logic::status_text(&item.status, item.confirm_status.as_deref(), item.pending.as_deref());
    let at = item.claimed_at.as_ref().map(|t| format!(" · {t}")).unwrap_or_default();
    let by = match (&item.claimer, &item.assigner) {
        (Some(c), _) if !logic::is_active(&item.status) => { let _ = c; None }
        (Some(c), Some(g)) => Some(format!("Giao: {c} (bởi {g}){at}")),
        (Some(c), None) => Some(format!("Nhận sửa: {c}{at}")),
        _ => None,
    };
    let when = match &item.closed_at {
        Some(t) => format!("Đóng {t}"),
        None => format!("Báo {}", item.reported_at),
    };
    view! {
        <div class=format!("the-noi rounded-2xl border border-white/10 bg-slate-900/60 p-3.5 sm:p-4 {}", age_border(item.age_level))>
            <div class="flex flex-wrap items-start justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class=priority_pill(&item.priority)>{logic::priority_label(&item.priority)}</span>
                        <span class="font-mono text-xs text-slate-400">{item.code.clone()}</span>
                        <span class=status_pill(&item.status, item.confirm_status.as_deref())>{status_text}</span>
                        {(!item.category.is_empty()).then(|| view! { <span class="text-xs text-slate-500">{item.category.clone()}</span> })}
                        {age_label(item.age_level).map(|(text, class)| view! { <span class=class>{text}</span> })}
                    </div>
                    <button type="button" disabled=!can_detail class="mt-1.5 block max-w-full truncate text-left text-base font-medium text-white enabled:hover:text-cyan-300" on:click=move |_| open_detail()>
                        {item.target.clone()}
                        {item.equipment_code.clone().map(|c| view! { <span class="ml-2 font-mono text-xs text-slate-400">{c}</span> })}
                    </button>
                    {(!item.location.is_empty()).then(|| view! { <p class="text-sm text-slate-300">"📍 " {item.location.clone()}</p> })}
                    <p class="mt-1 line-clamp-2 text-sm text-slate-400">{item.description.clone()}</p>
                    {item.reply.clone().map(|r| view! { <PhanHoi reply=r /> })}
                    <p class="mt-1.5 text-xs text-slate-500">
                        {dash(&item.department)} " · " {dash(&item.requester)} " · " {when} " · " {format!("{} {}", item.quantity, item.unit)}
                        {(item.photos > 0).then(|| format!(" · 📷 {}", item.photos))}
                    </p>
                    {by.map(|b| view! { <p class="text-xs text-emerald-300/80">{b}</p> })}
                </div>
                // Điện thoại: hàng nút rộng hết chiều ngang dưới nội dung, nút chính rộng gấp đôi
                <div class="flex w-full gap-2 sm:w-auto sm:shrink-0">
                    {main_btn}
                    {release}
                    {can_detail.then(|| view! { <button type="button" class=format!("{GHOST_BTN} flex-1 sm:flex-none") on:click=move |_| open_detail2()>"Chi tiết"</button> })}
                </div>
            </div>
        </div>
    }
}

// ================================================================ Chọn ảnh
