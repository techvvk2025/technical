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
use super::vat_tu::{tu_phieu, PartsRows};

#[component]
pub(super) fn ResultModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let outcome = RwSignal::new(String::new());
    let reason = RwSignal::new(String::new());
    let eta = RwSignal::new(String::new());
    let eta_bad = RwSignal::new(false);
    let today = crate::components::ui::day::parse_iso(&detail.today);
    // Điền sẵn 7 ngày (người dùng chốt 22/12/2026), đổi được bằng nút gợi ý hoặc ô ngày
    let follow = RwSignal::new(today.map(|t| logic::add_days(t, logic::FOLLOW_DEFAULT).iso()).unwrap_or_default());
    let follow_bad = RwSignal::new(false);
    let parts = RwSignal::new(tu_phieu(&detail.parts));
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let repair_id = detail.item.id.clone();
    let n_have = detail.photos.iter().filter(|p| p.stage == "RESULT").count();
    let room = logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_have);

    let choices: Vec<_> = logic::OUTCOMES.iter().filter(|(k, _)| detail.outcomes.iter().any(|o| o == k)).collect();
    // Phiếu Đang theo dõi có thể do người không giữ phiếu ghi kết quả: gửi ảnh trước khi lưu như các kết quả trả phiếu
    let monitoring = detail.item.status == "MONITORING";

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
            let photos_first = monitoring || logic::outcome_releases(&out);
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
                        {choices.into_iter().map(|(k, l)| {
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

                {move || (outcome.get() == "WAITING_PARTS").then(|| view! { <PartsRows parts=parts title="Vật tư / thiết bị cần mua *" /> })}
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
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2") disabled=move || busy.try_get().unwrap_or(true) || outcome.get().is_empty() on:click=submit>{move || if busy.try_get().unwrap_or(false) { "Đang lưu…" } else { "Lưu kết quả" }}</button>
                </div>
            </div>
        </Modal>
    }
}
