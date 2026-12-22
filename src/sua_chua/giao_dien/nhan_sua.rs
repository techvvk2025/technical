//! Cửa sổ Nhận sửa (`NhanSua`: tự sửa / giao cho người theo dõi) và cửa sổ Trả lại kết quả (bắt buộc lý do).

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use super::chung::{DANGER_BTN, ERROR_CLASS, FIELD, FOOTER_WIDE, GHOST_BTN, LABEL, PRIMARY_BTN, DongPhieu, PhanHoi, fail_text, run_action};

#[component]
pub(super) fn ClaimModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let give = RwSignal::new(false);
    let person = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let people = Resource::new(|| (), |_| suachua_assignees());
    let id = StoredValue::new(detail.item.id.clone());
    let submit = move |_| {
        error.set(String::new());
        if !give.get_untracked() {
            run_action(toasts, busy, suachua_claim(id.get_value()), on_done);
        } else if person.with_untracked(String::is_empty) {
            error.set("Chọn người theo dõi.".to_string());
        } else {
            run_action(toasts, busy, suachua_assign(id.get_value(), person.get_untracked()), on_done);
        }
    };
    let choice = move |value: bool, label: &'static str| view! {
        <button type="button" role="radio" aria-checked=move || (give.get() == value).to_string()
            class=move || if give.get() == value { "block w-full rounded-xl border border-cyan-400 bg-cyan-400/15 px-3.5 py-2.5 text-left text-sm font-medium text-cyan-100" } else { "block w-full rounded-xl border border-white/10 px-3.5 py-2.5 text-left text-sm text-slate-200 hover:bg-white/10" }
            on:click=move |_| give.set(value)>{label}</button>
    };
    view! {
        <Modal title="Nhận sửa" on_close=on_close>
            <div class="space-y-4">
                <DongPhieu item=detail.item.clone() />
                <div role="radiogroup" aria-label="Người sửa">
                    <span class=LABEL>"Người sửa"</span>
                    <div class="grid gap-1.5">
                        {choice(false, "Tôi tự sửa")}
                        {choice(true, "Giao cho người theo dõi")}
                    </div>
                </div>
                {move || give.get().then(|| view! {
                    <Suspense fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                        {move || people.get().map(|r| match r {
                            Err(e) => view! { <p class=ERROR_CLASS role="alert">{fail_text(&e)}</p> }.into_any(),
                            Ok(a) if !a.configured => view! { <p class="text-sm text-amber-200">"Chưa chọn bộ phận kỹ thuật ở Cài đặt ứng dụng."</p> }.into_any(),
                            Ok(a) if a.people.is_empty() => view! { <p class="text-sm text-amber-200">"Bộ phận kỹ thuật chưa có người theo dõi."</p> }.into_any(),
                            Ok(a) => view! {
                                <select class=FIELD aria-label="Người theo dõi" on:change=move |ev| person.set(event_target_value(&ev))>
                                    <option class="bg-slate-900" value="">"Chọn người theo dõi…"</option>
                                    {a.people.into_iter().map(|p| { let sel = person.get_untracked() == p.id; view! { <option class="bg-slate-900" value=p.id.clone() selected=sel>{p.name.clone()}</option> } }).collect_view()}
                                </select>
                            }.into_any(),
                        })}
                    </Suspense>
                })}
                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER_WIDE>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2") disabled=move || busy.try_get().unwrap_or(true) on:click=submit>"Nhận sửa"</button>
                </div>
            </div>
        </Modal>
    }
}

/// Trả lại kết quả cho người được giao: Lý do trả lại *.
#[component]
pub(super) fn ReturnModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let id = StoredValue::new(detail.item.id.clone());
    let submit = move |_| {
        error.set(String::new());
        if note.with_untracked(|n| n.trim().is_empty()) {
            error.set("Nhập lý do trả lại.".to_string());
            return;
        }
        run_action(toasts, busy, suachua_result_decide(id.get_value(), false, note.get_untracked()), on_done);
    };
    view! {
        <Modal title="Trả lại" on_close=on_close>
            <div class="space-y-4">
                <DongPhieu item=detail.item.clone() />
                {detail.item.reply.clone().map(|r| view! { <PhanHoi reply=r /> })}
                <div>
                    <label class=LABEL for="sc-tra-lai">"Lý do trả lại *"</label>
                    <textarea id="sc-tra-lai" class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                </div>
                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER_WIDE>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=format!("{DANGER_BTN} col-span-2") disabled=move || busy.try_get().unwrap_or(true) on:click=submit>"Trả lại"</button>
                </div>
            </div>
        </Modal>
    }
}
