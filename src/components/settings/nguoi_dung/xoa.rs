//! Cửa sổ "Xoá" tài khoản.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use crate::api::settings::{delete_account, AccountItem};
use super::chung::{delete_mismatch, ThePerson, BODY_CLASS, CANCEL_CLASS, DANGER_CLASS, ERROR_CLASS, LABEL_CLASS, NETWORK_ERROR};

#[component]
pub(super) fn DeleteAccountModal(item: AccountItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let typed = RwSignal::new(String::new());
    let user_id = item.id.clone();
    let expected = item.username.clone();
    let open_repairs = item.open_repairs;
    let expected_for_mismatch = expected.clone();
    let mismatch = move || delete_mismatch(&typed.get(), &expected_for_mismatch);

    let action = Action::new(move |confirm: &String| {
        let user_id = user_id.clone();
        let confirm = confirm.clone();
        async move { delete_account(user_id, confirm).await }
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
        <Dialog title="Xóa tài khoản?" on_close=on_close narrow=true>
            <div class=BODY_CLASS>
                <ThePerson full_name=item.full_name.clone() username=item.username.clone() />
                <p class="m-0 text-sm text-ui-ink-2">"Không hoàn tác."</p>
                {(open_repairs > 0).then(|| view! {
                    <p class="m-0 rounded-lg bg-ui-warn-bg px-2.5 py-2 text-[0.8125rem] text-ui-warn-ink">
                        {format!("Đang nhận {open_repairs} yêu cầu sửa chữa chưa xong.")}
                    </p>
                })}
                <label class=LABEL_CLASS>
                    "Gõ lại tên đăng nhập"
                    <input
                        type="text"
                        autocomplete="off"
                        class="h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 font-mono text-sm text-ui-ink"
                        class=("!border-[#c2410c]", mismatch.clone())
                        prop:value=move || typed.get()
                        on:input=move |ev| typed.set(event_target_value(&ev))
                    />
                </label>
                {move || mismatch().then(|| view! {
                    <p class="m-0 text-[0.8125rem] text-[#c2410c]" role="alert">"Tên đăng nhập chưa khớp."</p>
                })}
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-main=""
                        class=DANGER_CLASS
                        disabled=move || pending.get() || typed.get().trim() != expected
                        on:click=move |_| { action.dispatch(typed.get()); }
                    >
                        {move || if pending.get() { "Đang xóa…" } else { "Xóa vĩnh viễn" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
