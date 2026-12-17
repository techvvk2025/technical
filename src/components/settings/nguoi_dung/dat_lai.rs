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
    on_done: Callback<(String, String, String)>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let user_id = item.id.clone();
    let username_for_effect = item.username.clone();
    let full_name_for_effect = item.full_name.clone();

    let action = Action::new(move |_: &()| {
        let user_id = user_id.clone();
        async move { reset_account_password(user_id).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run((full_name_for_effect.clone(), username_for_effect.clone(), r.temp_password.clone()));
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Dialog title="Đặt lại mật khẩu?" on_close=on_close narrow=true>
            <div class=BODY_CLASS>
                <ThePerson full_name=item.full_name.clone() username=item.username.clone() />
                <p class="m-0 text-sm text-ui-ink-2">"Đăng xuất khỏi mọi thiết bị, tạo mật khẩu tạm mới."</p>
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
