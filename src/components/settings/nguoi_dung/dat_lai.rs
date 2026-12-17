//! Cửa sổ "Đặt lại mật khẩu".

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use crate::api::settings::{reset_account_password, AccountItem};
use super::chung::{ThePerson, BODY_CLASS, CANCEL_CLASS, ERROR_CLASS, NETWORK_ERROR, SUBMIT_CLASS};

#[component]
pub(super) fn ResetPasswordModal(
    item: AccountItem,
    on_close: Callback<()>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let user_id = item.id.clone();

    let action = Action::new(move |_: &()| {
        let user_id = user_id.clone();
        async move {
            let result = reset_account_password(user_id).await;
            // Report here, not in an Effect: the dialog may already be closed (x pressed while resetting)
            match &result {
                Ok(r) if r.ok => {
                    toasts.push(true, r.message.clone());
                    refresh.update(|n| *n += 1);
                }
                Ok(r) => toasts.push(false, r.message.clone()),
                Err(_) => toasts.push(false, NETWORK_ERROR),
            }
            result
        }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => on_close.run(()),
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Dialog title="Đặt lại mật khẩu?" on_close=on_close narrow=true>
            <div class=BODY_CLASS>
                <ThePerson full_name=item.full_name.clone() username=item.username.clone() />
                <p class="m-0 text-sm text-ui-ink-2">"Đăng xuất khỏi mọi thiết bị. Người dùng tự đặt mật khẩu mới ở lần đăng nhập tới."</p>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-main=""
                        class=SUBMIT_CLASS
                        disabled=move || pending.get()
                        on:click=move |_| { action.dispatch(()); }
                    >
                        {move || if pending.get() { "Đang đặt lại…" } else { "Đặt lại mật khẩu" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
