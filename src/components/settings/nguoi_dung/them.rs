//! Cửa sổ "Tạo tài khoản".

use leptos::prelude::*;
use crate::components::form::TextField;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::settings::create_account;
use crate::api::validate::{check_full_name, check_username};
use super::chung::{CANCEL_CLASS, ERROR_CLASS, LABEL_CLASS, NETWORK_ERROR, SELECT_CLASS, SUBMIT_CLASS, role_options};

#[component]
pub(super) fn CreateAccountModal(on_close: Callback<()>, on_created: Callback<(String, String)>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let username = RwSignal::new(String::new());
    let full_name = RwSignal::new(String::new());
    let role = RwSignal::new("VIEWER".to_string());
    let error = RwSignal::new(None::<String>);

    let action = Action::new(move |input: &(String, String, String)| {
        let (username, full_name, role) = input.clone();
        async move { create_account(username, full_name, role).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_created.run((username.get_untracked().trim().to_lowercase(), r.temp_password.clone()));
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        let name = username.get().trim().to_lowercase();
        if let Err(m) = check_username(&name) {
            error.set(Some(m));
            return;
        }
        if let Err(m) = check_full_name(&full_name.get()) {
            error.set(Some(m));
            return;
        }
        action.dispatch((name, full_name.get(), role.get()));
    };

    let options = role_options(role);

    view! {
        <Modal title="Thêm tài khoản" on_close=on_close>
            <form class="space-y-4" on:submit=on_submit>
                <TextField label="Tên đăng nhập (chữ thường không dấu)" value=username />
                <TextField label="Họ tên" value=full_name />
                <label class="block">
                    <span class=LABEL_CLASS>"Vai trò"</span>
                    <select class=SELECT_CLASS on:change=move |ev| role.set(event_target_value(&ev))>
                        {options}
                    </select>
                </label>
                <p class="text-xs text-slate-500">
                    "Hệ thống tự tạo mật khẩu tạm và chỉ hiện một lần sau khi tạo."
                </p>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <div class="flex justify-end gap-2 pt-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang tạo..." } else { "Tạo tài khoản" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}
