//! Cửa sổ xoá nguồn.

use leptos::prelude::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::sheet_sources::{delete_sheet_source, SheetSourceItem};
use super::chung::{CANCEL_CLASS, DANGER_CLASS, ERROR_CLASS, NETWORK_ERROR, kind_label};

#[component]
pub(super) fn DeleteSourceModal(item: SheetSourceItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_sheet_source(id).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Modal title="Xóa nguồn Google Sheet?" on_close=on_close>
            <p class="text-sm leading-relaxed text-slate-300">
                {if item.kind == crate::api::du_lieu_chung::KIND {
                    "Xóa khai báo nguồn này trong ứng dụng. File Google Sheet không bị ảnh hưởng. Các mục đã đọc từ nguồn này vẫn còn trong ứng dụng nhưng chuyển sang \"Ngừng\". Nếu chỉ muốn tạm dừng, hãy dùng nút Tắt."
                } else {
                    "Chỉ xóa khai báo nguồn này trong ứng dụng. File Google Sheet và dữ liệu đã có trong ứng dụng không bị ảnh hưởng. Nếu chỉ muốn tạm dừng, hãy dùng nút Tắt."
                }}
            </p>
            <p class="mt-2 text-sm text-slate-400">
                {item.label.clone()} " · " {kind_label(&item.kind)}
            </p>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=DANGER_CLASS
                    disabled=move || pending.get()
                    on:click=move |_| { action.dispatch(()); }
                >
                    {move || if pending.get() { "Đang xóa..." } else { "Xóa nguồn" }}
                </button>
            </div>
        </Modal>
    }
}
