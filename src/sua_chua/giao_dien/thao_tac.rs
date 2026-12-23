//! Cửa sổ mở từ nút chính trên thẻ phiếu: Nhận sửa, Ghi kết quả, Bổ sung thông tin, Thêm vật tư,
//! Cập nhật nhà thầu, Trả lại, Duyệt hủy thiết bị.
//! Mỗi cửa sổ tải chi tiết phiếu mới nhất trước khi hiện (máy chủ kiểm lại quyền khi lưu).

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::components::equipment_table::ErrorNotice;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use super::bao_sua::ReportModal;
use super::chung::{DANGER_BTN, ERROR_CLASS, FIELD, FOOTER_WIDE, GHOST_BTN, LABEL, PRIMARY_BTN, dash, run_action};
use super::cap_nhat::{PartsModal, VendorModal};
use super::ket_qua::ResultModal;
use super::nhan_sua::{ClaimModal, ReturnModal};

/// Nút chính trên thẻ phiếu mở cửa sổ nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CardAction {
    /// Nhận sửa: tự sửa / giao người theo dõi
    Claim,
    /// Thêm vật tư
    Parts,
    /// Cập nhật nhà thầu
    Vendor,
    /// Trả lại kết quả chờ duyệt
    Return,
    /// Kết quả sửa chữa
    Result,
    /// Bổ sung thông tin (form Báo sửa chữa điền sẵn)
    Supplement,
    /// Duyệt hủy thiết bị
    ScrapDecide,
}

#[component]
pub(super) fn CardActionHost(id: String, action: CardAction, options: Option<Options>, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let data = Resource::new(move || id.clone(), suachua_detail);
    view! {
        <Suspense fallback=|| ()>
            {move || data.get().map(|r| match r {
                Err(e) => view! { <Modal title="Không tải được yêu cầu" on_close=on_close><ErrorNotice message=crate::components::ui::err_text(&e) /></Modal> }.into_any(),
                Ok(None) => view! { <Modal title="Không tìm thấy yêu cầu" on_close=on_close><p class="text-sm text-slate-300">"Không tìm thấy yêu cầu (có thể bạn không có quyền xem)."</p></Modal> }.into_any(),
                Ok(Some(d)) => match action {
                    CardAction::Claim => view! { <ClaimModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                    CardAction::Parts => view! { <PartsModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                    CardAction::Vendor => view! { <VendorModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                    CardAction::Return => view! { <ReturnModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                    CardAction::Result => view! { <ResultModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                    CardAction::Supplement => match options.clone() {
                        Some(o) => view! { <ReportModal options=o prefill=None supplement=d on_close=on_close on_done=on_done /> }.into_any(),
                        None => view! { <Modal title="Bổ sung thông tin" on_close=on_close><p class="text-sm text-slate-300">"Đang tải danh mục, thử lại sau giây lát."</p></Modal> }.into_any(),
                    },
                    CardAction::ScrapDecide => view! { <ScrapDecideModal detail=d on_close=on_close on_done=on_done /> }.into_any(),
                },
            })}
        </Suspense>
    }
}

/// Cửa sổ Duyệt hủy thiết bị (`DuyetHuy`, Admin): lý do đề xuất · Ghi chú / lý do (bắt buộc khi từ chối) · Hủy / Từ chối hủy / Duyệt hủy thiết bị.
#[component]
fn ScrapDecideModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let id = StoredValue::new(detail.item.id.clone());
    let decide = move |approve: bool| {
        error.set(String::new());
        if !approve && note.with_untracked(|n| n.trim().is_empty()) {
            error.set("Nhập ghi chú / lý do khi từ chối hủy.".to_string());
            return;
        }
        run_action(toasts, busy, suachua_scrap_decide(id.get_value(), approve, note.get_untracked()), on_done);
    };
    let what = match &detail.device {
        Some(dv) => format!("{} · {}", dv.code, dv.name),
        None => detail.item.target.clone(),
    };
    view! {
        <Modal title="Duyệt hủy thiết bị" on_close=on_close>
            <div class="space-y-4">
                <p class="text-sm text-slate-200"><span class="font-mono text-xs text-slate-400">{detail.item.code.clone()}</span>" · "{what}</p>
                <div>
                    <span class=LABEL>"Lý do đề xuất"</span>
                    <p class="whitespace-pre-wrap rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-sm text-slate-200">{dash(detail.reason.as_deref().unwrap_or(""))}</p>
                </div>
                <div>
                    <label class=LABEL for="sc-duyet-huy">"Ghi chú / lý do"</label>
                    <textarea id="sc-duyet-huy" class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                </div>
                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                // Điện thoại: nút rộng hết chiều ngang; Hủy · Từ chối hủy một hàng, nút chính "Duyệt hủy thiết bị" hàng dưới rộng gấp đôi
                <div class=FOOTER_WIDE.replace("grid-cols-3", "grid-cols-2")>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=DANGER_BTN disabled=move || busy.try_get().unwrap_or(true) on:click=move |_| decide(false)>"Từ chối hủy"</button>
                    <button type="button" class=format!("{PRIMARY_BTN} col-span-2") disabled=move || busy.try_get().unwrap_or(true) on:click=move |_| decide(true)>"Duyệt hủy thiết bị"</button>
                </div>
            </div>
        </Modal>
    }
}
