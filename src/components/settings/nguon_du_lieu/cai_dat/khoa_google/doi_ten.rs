//! "Đổi tên khóa" dialog (no mockup of its own: the narrow G2 dialog with one field).

use leptos::prelude::*;

use crate::api::google_keys::{rename_google_key, GoogleKeyItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, KeysCtx, LABEL, MAIN_BTN, NETWORK_ERROR};

#[component]
pub(in super::super) fn DoiTenKhoa(item: GoogleKeyItem, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let name = RwSignal::new(item.name.clone());
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let goc = item.name.trim().to_string();
    let doi = Memo::new(move |_| name.get().trim() != goc);
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |new_name: &String| {
        let id = id.clone();
        let new_name = new_name.clone();
        async move { rename_google_key(id, new_name).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, "Đã đổi tên khóa");
            ctx.keys_rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let submit = move || {
        let Some(value) = name.try_get_untracked() else { return };
        let value = value.trim().to_string();
        if value.is_empty() {
            error.set(Some("Tên khóa không được để trống.".to_string()));
            return;
        }
        error.set(None);
        action.dispatch(value);
    };
    view! {
        <Dialog title="Đổi tên khóa" on_close=on_close narrow=true>
            <form
                class="flex flex-col gap-3.5 px-5 pb-5 pt-4"
                on:submit=move |ev| {
                    ev.prevent_default();
                    submit();
                }
            >
                <label class="block">
                    <span class=LABEL>"Tên khóa"</span>
                    <input
                        type="text"
                        class=FIELD
                        maxlength="60"
                        autocomplete="off"
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(event_target_value(&ev))
                    />
                </label>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=MAIN_BTN disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
