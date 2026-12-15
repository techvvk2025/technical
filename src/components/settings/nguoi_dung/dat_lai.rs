//! Cửa sổ "Đặt lại mật khẩu".

use leptos::prelude::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::settings::{reset_account_password, AccountItem};
use super::chung::{CANCEL_CLASS, ERROR_CLASS, NETWORK_ERROR, SUBMIT_CLASS};

#[component]
pub(super) fn ResetPasswordModal(
    item: AccountItem,
    on_close: Callback<()>,
    on_done: Callback<(String, String)>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let user_id = item.id.clone();
    let username = item.username.clone();
    let username_for_effect = item.username.clone();

    let action = Action::new(move |_: &()| {
        let user_id = user_id.clone();
        async move { reset_account_password(user_id).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run((username_for_effect.clone(), r.temp_password.clone()));
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Modal title="Đặt lại mật khẩu?" on_close=on_close>
            <p class="text-sm leading-relaxed text-slate-300">
                "Tạo mật khẩu tạm mới cho "
                <span class="font-medium text-white">{item.full_name.clone()}</span>
                " ("
                <span class="font-mono">{username}</span>
                "). Họ sẽ bị đăng xuất khỏi mọi thiết bị và phải đổi mật khẩu khi đăng nhập lần tới."
            </p>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    disabled=move || pending.get()
                    on:click=move |_| { action.dispatch(()); }
                >
                    {move || if pending.get() { "Đang đặt lại..." } else { "Đặt lại mật khẩu" }}
                </button>
            </div>
        </Modal>
    }
}
