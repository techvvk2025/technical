//! Cửa sổ Thêm vật tư (`ThemVatTu`) và Cập nhật nhà thầu (`CapNhatNhaThau`): người tạo phiếu, trưởng bộ phận của phiếu,
//! người nhận sửa hoặc Admin cập nhật rồi chuyển phiếu về Đang sửa. Không có nút Lưu.

use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::anh::{AnhChon, Picked};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::date_input::DateInput;
use super::anh::gui_anh;
use super::chung::{ERROR_CLASS, FIELD, FOOTER_WIDE, GHOST_BTN, LABEL, PRIMARY_BTN, DongPhieu, PhanHoi, fail_text};
use super::vat_tu::{tu_phieu, PartsRows};

/// Gửi cập nhật rồi gửi ảnh kèm lần cập nhật đó (`UPDATE`).
fn gui<F>(id: String, fut: F, picks: RwSignal<Vec<Picked>, LocalStorage>, busy: RwSignal<bool>, error: RwSignal<String>, toasts: Toasts, on_done: Callback<()>)
where
    F: Future<Output = Result<Outcome, ServerFnError>> + 'static,
{
    busy.set(true);
    spawn_local(async move {
        let photos = picks.get_untracked();
        match fut.await {
            Ok(o) if o.ok => {
                let failed = if photos.is_empty() { 0 } else { gui_anh(&id, "UPDATE", &photos).await.0 };
                if failed == 0 {
                    toasts.push(true, o.message);
                } else {
                    toasts.push(false, format!("{} Nhưng {failed} ảnh chưa gửi được.", o.message));
                }
                on_done.run(());
                return;
            }
            Ok(o) => { let _ = error.try_set(o.message); }
            Err(e) => { let _ = error.try_set(fail_text(&e)); }
        }
        let _ = busy.try_set(false);
    });
}

#[component]
pub(super) fn PartsModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let parts = RwSignal::new(tu_phieu(&detail.parts));
    let eta = RwSignal::new(detail.parts_eta.as_deref().and_then(crate::components::ui::day::parse_dmy).map(|d| d.iso()).unwrap_or_default());
    let eta_bad = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let (error, busy) = (RwSignal::new(String::new()), RwSignal::new(false));
    let id = StoredValue::new(detail.item.id.clone());
    let submit = move |_| {
        error.set(String::new());
        if eta_bad.get_untracked() {
            error.set("Ngày dự kiến có vật tư không đúng.".to_string());
            return;
        }
        let list = parts.get_untracked().into_iter().filter(|p| !p.name.trim().is_empty()).collect();
        let input = PartsInput { parts: list, eta: eta.get_untracked(), note: note.get_untracked() };
        gui(id.get_value(), suachua_parts_ready(id.get_value(), input), picks, busy, error, toasts, on_done);
    };
    view! {
        <Modal title="Thêm vật tư" on_close=on_close>
            <div class="space-y-4">
                <DongPhieu item=detail.item.clone() />
                {detail.item.reply.clone().map(|r| view! { <PhanHoi reply=r /> })}
                <PartsRows parts=parts title="Vật tư / thiết bị cần mua" with_have=true />
                <label class="block">
                    <span class=LABEL>"Dự kiến có vật tư"</span>
                    <DateInput value=eta id="sc-vt-eta" invalid=eta_bad />
                </label>
                <div>
                    <label class=LABEL for="sc-vt-ghi-chu">"Ghi chú"</label>
                    <textarea id="sc-vt-ghi-chu" class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                </div>
                <AnhChon lop_nhan=LABEL picks=picks max=logic::MAX_PHOTOS_PER_STAGE label="Hình ảnh" />
                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER_WIDE>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    // Luôn bấm được, không cần tick hết "Đã có" (chỉ khóa trong lúc đang gửi để không gửi hai lần)
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2") disabled=move || busy.try_get().unwrap_or(true) on:click=submit>"Đủ vật tư, chuyển sửa"</button>
                </div>
            </div>
        </Modal>
    }
}

#[component]
pub(super) fn VendorModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let reply = RwSignal::new(String::new());
    let date = RwSignal::new(String::new());
    let date_bad = RwSignal::new(false);
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let (error, busy) = (RwSignal::new(String::new()), RwSignal::new(false));
    let id = StoredValue::new(detail.item.id.clone());
    let submit = move |_| {
        error.set(String::new());
        if reply.with_untracked(|r| r.trim().is_empty()) {
            error.set("Nhập phản hồi của nhà thầu.".to_string());
            return;
        }
        if date_bad.get_untracked() {
            error.set("Ngày nhà thầu hẹn không đúng.".to_string());
            return;
        }
        gui(id.get_value(), suachua_vendor_ready(id.get_value(), reply.get_untracked(), date.get_untracked()), picks, busy, error, toasts, on_done);
    };
    view! {
        <Modal title="Cập nhật nhà thầu" on_close=on_close>
            <div class="space-y-4">
                <DongPhieu item=detail.item.clone() />
                {detail.item.reply.clone().map(|r| view! { <PhanHoi reply=r /> })}
                <div>
                    <label class=LABEL for="sc-nt-phan-hoi">"Phản hồi của nhà thầu *"</label>
                    <textarea id="sc-nt-phan-hoi" class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || reply.get() on:input=move |ev| reply.set(event_target_value(&ev))></textarea>
                </div>
                <label class="block">
                    <span class=LABEL>"Ngày nhà thầu hẹn"</span>
                    <DateInput value=date id="sc-nt-ngay" invalid=date_bad />
                </label>
                <AnhChon lop_nhan=LABEL picks=picks max=logic::MAX_PHOTOS_PER_STAGE label="Hình ảnh" />
                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER_WIDE>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2 !h-auto min-h-9 py-1 !px-2 sm:!px-4") disabled=move || busy.try_get().unwrap_or(true) on:click=submit>"Nhà thầu đã phản hồi, chuyển sửa"</button>
                </div>
            </div>
        </Modal>
    }
}
