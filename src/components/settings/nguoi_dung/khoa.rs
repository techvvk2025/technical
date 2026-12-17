//! Cửa sổ "Khoá / Mở khoá" tài khoản.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use crate::api::settings::{set_account_active, AccountItem};
use super::chung::{ThePerson, BODY_CLASS, CANCEL_CLASS, DANGER_CLASS, ERROR_CLASS, NETWORK_ERROR, SUBMIT_CLASS};

#[component]
pub(super) fn ToggleActiveModal(item: AccountItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let user_id = item.id.clone();
    let lock = item.is_active; // đang hoạt động thì bấm là khóa
    let title = if lock { "Khóa tài khoản?" } else { "Mở khóa tài khoản?" };
    let button_text = if lock { "Khóa tài khoản" } else { "Mở khóa" };
    let button_class = if lock { DANGER_CLASS } else { SUBMIT_CLASS };

    let action = Action::new(move |_: &()| {
        let user_id = user_id.clone();
        async move { set_account_active(user_id, !lock).await }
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

    let note = if lock {
        "Đăng xuất khỏi mọi thiết bị, không đăng nhập được đến khi mở khóa. Dữ liệu vẫn giữ."
    } else {
        "Đăng nhập lại được bằng mật khẩu hiện có."
    };

    view! {
        <Dialog title=title on_close=on_close narrow=true>
            <div class=BODY_CLASS>
                <ThePerson full_name=item.full_name.clone() username=item.username.clone() />
                <p class="m-0 text-sm text-ui-ink-2">{note}</p>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-main=""
                        class=button_class
                        disabled=move || pending.get()
                        on:click=move |_| { action.dispatch(()); }
                    >
                        {move || if pending.get() { "Đang xử lý…" } else { button_text }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
