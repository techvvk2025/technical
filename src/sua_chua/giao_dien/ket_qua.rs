//! Cửa sổ "Kết quả sửa chữa": ô "Kết quả *" (các lựa chọn ở `logic::OUTCOMES`, lưới 2 cột; điện thoại 1 cột) và các ô
//! hiện thêm theo lựa chọn (bảng "Kết quả sửa chữa" ở `docs/giao-dien/sua-chua.md`).

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::anh::{AnhChon, Picked};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::date_input::DateInput;
use super::chung::{ERROR_CLASS, FIELD, FOOTER_WIDE, GHOST_BTN, LABEL, PRIMARY_BTN, fail_text};
use super::anh::gui_anh;

#[component]
pub(super) fn ResultModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let outcome = RwSignal::new(String::new());
    let reason = RwSignal::new(String::new());
    let eta = RwSignal::new(String::new());
    let eta_bad = RwSignal::new(false);
    let follow = RwSignal::new(String::new());
    let follow_bad = RwSignal::new(false);
    let today = crate::components::ui::day::parse_iso(&detail.today);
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

    let submit = move |_| {
        error.set(String::new());
        if eta_bad.get_untracked() {
            error.set("Ngày dự kiến có vật tư không đúng.".to_string());
            return;
        }
        let list: Vec<PartInput> = parts.get_untracked().into_iter().filter(|p| !p.name.trim().is_empty()).collect();
        let out = outcome.get_untracked();
        if let Err(m) = logic::validate_result(&out, &reason.get_untracked(), list.len()) {
            error.set(m);
            return;
        }
        if out == "MONITORING" {
            let checked = match (follow_bad.get_untracked(), today) {
                (true, _) => Err("Thời hạn theo dõi không đúng.".to_string()),
                (false, Some(t)) => logic::validate_follow(&follow.get_untracked(), t).map(|_| ()),
                // Không đọc được ngày của máy chủ: để máy chủ kiểm
                (false, None) => Ok(()),
            };
            if let Err(m) = checked {
                error.set(m);
                return;
            }
        }
        let input = ResultInput { outcome: out.clone(), reason: reason.get_untracked(), parts: list, eta: eta.get_untracked(), follow_until: follow.get_untracked() };
        let rid = repair_id.clone();
        busy.set(true);
        spawn_local(async move {
            let photos = picks.get_untracked();
            // Kết quả đưa phiếu về Chờ xử lý thì người ghi không còn là người nhận: gửi ảnh trước khi lưu kết quả
            let photos_first = logic::outcome_releases(&out);
            let mut failed = 0;
            if photos_first && !photos.is_empty() {
                failed = gui_anh(&rid, "RESULT", &photos).await.0;
            }
            match suachua_result(rid.clone(), input).await {
                Ok(o) if o.ok => {
                    if !photos_first && !photos.is_empty() {
                        failed = gui_anh(&rid, "RESULT", &photos).await.0;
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
                <div>
                    <span class=LABEL>"Kết quả *"</span>
                    <div class="grid gap-1.5 sm:grid-cols-2">
                        {logic::OUTCOMES.iter().map(|(k, l)| {
                            let k = *k;
                            view! {
                                <button type="button"
                                    class=move || if outcome.get() == k { "block w-full rounded-xl border border-cyan-400 bg-cyan-400/15 px-3.5 py-2.5 text-left text-sm font-medium text-cyan-100" } else { "block w-full rounded-xl border border-white/10 px-3.5 py-2.5 text-left text-sm text-slate-200 hover:bg-white/10" }
                                    on:click=move |_| outcome.set(k.to_string())>{*l}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                {move || (outcome.get() == "MONITORING").then(|| view! {
                    <div class="space-y-2">
                        <span class=LABEL>"Thời hạn theo dõi *"</span>
                        // Điện thoại: 4 nút một hàng, ô ngày ở dòng dưới
                        <div class="grid grid-cols-4 gap-1.5">
                            {logic::FOLLOW_DAYS.iter().map(|n| {
                                let n = *n;
                                let iso = today.map(|t| logic::add_days(t, n).iso()).unwrap_or_default();
                                let iso2 = iso.clone();
                                view! {
                                    <button type="button" disabled=today.is_none()
                                        class=move || if !iso.is_empty() && follow.get() == iso { "h-10 rounded-xl bg-cyan-400 px-1 text-xs font-semibold text-slate-950" } else { "h-10 rounded-xl border border-white/10 px-1 text-xs text-slate-200 hover:bg-white/10" }
                                        on:click=move |_| follow.set(iso2.clone())>{format!("{n} ngày")}</button>
                                }
                            }).collect_view()}
                        </div>
                        <DateInput value=follow id="sc-theo-doi" invalid=follow_bad />
                    </div>
                })}

                {move || (outcome.get() == "WAITING_PARTS").then(|| view! {
                    <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
                        <p class="text-xs font-medium text-slate-400">"Vật tư / thiết bị cần mua *"</p>
                        {move || parts.get().into_iter().enumerate().map(|(i, p)| view! {
                            // Điện thoại: Loại 88px · Tên co giãn · Số lượng 52px · ×
                            <div class="grid grid-cols-[88px_minmax(0,1fr)_52px_2rem] items-center gap-1.5 sm:grid-cols-[110px_minmax(0,1fr)_80px_2rem] sm:gap-2">
                                <select class="h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" on:change=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.kind = event_target_value(&ev); } })>
                                    <option class="bg-slate-900" value="VAT_TU" selected=p.kind == "VAT_TU">"Vật tư"</option>
                                    <option class="bg-slate-900" value="THIET_BI" selected=p.kind == "THIET_BI">"Thiết bị"</option>
                                </select>
                                <input class="h-10 w-full min-w-0 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white" placeholder="Tên vật tư / thiết bị" maxlength="120" value=p.name.clone()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.name = event_target_value(&ev); } }) />
                                <input class="h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" type="number" min="1" value=p.quantity.to_string()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.quantity = event_target_value(&ev).trim().parse().unwrap_or(1); } }) />
                                <button type="button" aria-label="Xóa dòng" class="size-8 rounded-full text-slate-400 hover:bg-white/10 hover:text-white" on:click=move |_| parts.update(|v| { if v.len() > 1 { v.remove(i); } })>"×"</button>
                            </div>
                        }).collect_view()}
                        <button type="button" class="text-xs text-cyan-300 underline" on:click=move |_| parts.update(|v| if v.len() < 30 { v.push(PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1 }) })>"+ Thêm dòng"</button>
                    </div>
                })}
                // S9: "Dự kiến có vật tư" là ô riêng, ngoài khung vật tư, không bắt buộc
                {move || (outcome.get() == "WAITING_PARTS").then(|| view! {
                    <label class="block">
                        <span class=LABEL>"Dự kiến có vật tư"</span>
                        <DateInput value=eta id="sc-eta" invalid=eta_bad />
                    </label>
                })}

                {move || { let o = outcome.get(); (!o.is_empty()).then(|| view! {
                    <div>
                        <label class=LABEL>{logic::reason_label(&o)}</label>
                        <textarea class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || reason.get() on:input=move |ev| reason.set(event_target_value(&ev))></textarea>
                    </div>
                }) }}

                {move || { let o = outcome.get(); (!o.is_empty() && room > 0).then(|| view! {
                    <AnhChon lop_nhan=LABEL picks=picks max=room label=if o == "DONE" { "Hình ảnh kết quả" } else { "Hình ảnh" } />
                }) }}

                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER_WIDE>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2") disabled=move || busy.get() || outcome.get().is_empty() on:click=submit>{move || if busy.get() { "Đang lưu…" } else { "Lưu kết quả" }}</button>
                </div>
            </div>
        </Modal>
    }
}
