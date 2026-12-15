//! Cửa sổ "Kết quả sửa chữa".

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::sua_chua::photo::{self, Picked};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use super::chung::{ERROR_CLASS, FIELD, FOOTER, GHOST_BTN, LABEL, PRIMARY_BTN, fail_text};
use super::anh::PhotoPicker;

#[component]
pub(super) fn ResultModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let waiting = matches!(detail.item.status.as_str(), "WAITING_PARTS" | "WAITING_VENDOR");
    let outcome = RwSignal::new(String::new());
    let reason = RwSignal::new(detail.reason.clone().unwrap_or_default());
    let eta = RwSignal::new(String::new());
    let parts = RwSignal::new(if detail.parts.is_empty() {
        vec![PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1 }]
    } else {
        detail.parts.iter().map(|p| PartInput { kind: p.kind.clone(), name: p.name.clone(), quantity: p.quantity as i64 }).collect()
    });
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let repair_id = detail.item.id.clone();
    let n_have = detail.photos.iter().filter(|p| p.stage == "RESULT").count();
    let room = logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_have);

    let reason_label = move || match outcome.get().as_str() {
        "NOT_DONE" => "Lý do không thực hiện * (bắt buộc)",
        "PROPOSE_SCRAP" => "Lý do đề xuất hủy * (bắt buộc: hư hỏng gì, vì sao không sửa được)",
        "WAITING_VENDOR" => "Nhà thầu / ghi chú (không bắt buộc)",
        "DONE" => "Cách xử lý (không bắt buộc)",
        _ => "Ghi chú (không bắt buộc)",
    };

    let submit = move |_| {
        error.set(String::new());
        let list: Vec<PartInput> = parts.get_untracked().into_iter().filter(|p| !p.name.trim().is_empty()).collect();
        if let Err(m) = logic::validate_result(&outcome.get_untracked(), &reason.get_untracked(), list.len()) {
            error.set(m);
            return;
        }
        let input = ResultInput { outcome: outcome.get_untracked(), reason: reason.get_untracked(), parts: list, eta: eta.get_untracked() };
        let rid = repair_id.clone();
        busy.set(true);
        spawn_local(async move {
            match suachua_result(rid.clone(), input).await {
                Ok(o) if o.ok => {
                    let list = picks.get_untracked();
                    let mut failed = 0;
                    if !list.is_empty() {
                        failed = photo::upload_all(&rid, "RESULT", &list).await.0;
                    }
                    if failed == 0 {
                        toasts.push(true, o.message);
                    } else {
                        toasts.push(false, format!("{} Nhưng {failed} ảnh chưa gửi được: bấm “Thêm ảnh kết quả” trong chi tiết.", o.message));
                    }
                    on_done.run(());
                    return;
                }
                Ok(o) => { let _ = error.try_set(o.message); }
                Err(e) => { let _ = error.try_set(fail_text(&e)); }
            }
            let _ = busy.try_set(false);
        });
    };

    view! {
        <Modal title="Kết quả sửa chữa" on_close=on_close>
            <div class="space-y-4">
                <div class="space-y-1.5">
                    {logic::OUTCOMES.iter().filter(|(k, _)| waiting || *k != "IN_PROGRESS").filter(|(k, _)| !(waiting && *k == "DONE" && false)).map(|(k, l)| {
                        let k = *k;
                        view! {
                            <button type="button"
                                class=move || if outcome.get() == k { "block w-full rounded-xl border border-cyan-400 bg-cyan-400/15 px-3.5 py-2.5 text-left text-sm font-medium text-cyan-100" } else { "block w-full rounded-xl border border-white/10 px-3.5 py-2.5 text-left text-sm text-slate-200 hover:bg-white/10" }
                                on:click=move |_| outcome.set(k.to_string())>{*l}</button>
                        }
                    }).collect_view()}
                </div>

                {move || (outcome.get() == "WAITING_PARTS").then(|| view! {
                    <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
                        <p class="text-xs font-medium text-slate-400">"Vật tư / thiết bị cần mua *"</p>
                        {move || parts.get().into_iter().enumerate().map(|(i, p)| view! {
                            <div class="flex flex-wrap items-center gap-2">
                                <select class="h-10 rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" on:change=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.kind = event_target_value(&ev); } })>
                                    <option class="bg-slate-900" value="VAT_TU" selected=p.kind == "VAT_TU">"Vật tư"</option>
                                    <option class="bg-slate-900" value="THIET_BI" selected=p.kind == "THIET_BI">"Thiết bị"</option>
                                </select>
                                <input class="order-last h-10 w-full min-w-0 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white sm:order-none sm:w-auto sm:flex-1" placeholder="Tên vật tư / thiết bị" maxlength="120" value=p.name.clone()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.name = event_target_value(&ev); } }) />
                                <input class="h-10 w-20 rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" type="number" min="1" value=p.quantity.to_string()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.quantity = event_target_value(&ev).trim().parse().unwrap_or(1); } }) />
                                <button type="button" aria-label="Xóa dòng" class="size-8 rounded-full text-slate-400 hover:bg-white/10 hover:text-white" on:click=move |_| parts.update(|v| { if v.len() > 1 { v.remove(i); } })>"×"</button>
                            </div>
                        }).collect_view()}
                        <button type="button" class="text-xs text-cyan-300 underline" on:click=move |_| parts.update(|v| if v.len() < 30 { v.push(PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1 }) })>"+ Thêm dòng"</button>
                        <div>
                            <label class=LABEL>"Dự kiến có vật tư"</label>
                            <input class=FIELD type="date" prop:value=move || eta.get() on:input=move |ev| eta.set(event_target_value(&ev)) />
                        </div>
                    </div>
                })}

                {move || (!outcome.get().is_empty()).then(|| view! {
                    <div>
                        <label class=LABEL>{reason_label}</label>
                        <textarea class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || reason.get() on:input=move |ev| reason.set(event_target_value(&ev))></textarea>
                    </div>
                })}
                {move || (outcome.get() == "PROPOSE_SCRAP").then(|| view! { <p class="text-xs text-amber-300">"Thiết bị chưa bị xóa hay ngưng ngay: Admin xem và duyệt, duyệt xong thiết bị mới chuyển sang “Ngưng sử dụng”."</p> })}

                {(room > 0).then(|| view! { <PhotoPicker picks=picks max=room label="Hình ảnh kết quả (không bắt buộc)" /> })}

                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=PRIMARY_BTN disabled=move || busy.get() || outcome.get().is_empty() on:click=submit>{move || if busy.get() { "Đang lưu…" } else { "Lưu kết quả" }}</button>
                </div>
            </div>
        </Modal>
    }
}

// ================================================================ Đặt trong trang chi tiết thiết bị
