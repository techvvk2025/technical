//! "Xóa database khỏi danh sách" confirmation: only the entry in the app goes; the data on that server stays.

use leptos::prelude::*;

use crate::api::databases::{delete_database, DatabaseItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, DANGER_BTN, ERROR_BOX, NETWORK_ERROR};
use super::chung::DbCtx;

#[component]
pub(in super::super) fn XoaDb(item: DatabaseItem, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<DbCtx>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_database(id).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            ctx.rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    view! {
        <Dialog title=format!("Xóa database \"{}\"?", item.name) on_close=on_close narrow=true>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-sm">
                <div>"Máy chủ: " <span class="break-all font-mono text-xs">{item.host.clone()}</span></div>
                <p class="m-0 text-xs text-ui-muted">
                    "Chỉ xóa database này khỏi app (gồm địa chỉ kết nối đã cất). Dữ liệu trên máy chủ database vẫn còn — xóa ở trang của nhà cung cấp nếu không dùng nữa."
                </p>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=DANGER_BTN disabled=move || pending.get()
                        on:click=move |_| { error.set(None); action.dispatch(()); }>
                        {move || if pending.get() { "Đang xóa…" } else { "Xóa database" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
