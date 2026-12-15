//! Cửa sổ "Khoá / Mở khoá" tài khoản.

use leptos::prelude::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::settings::{set_account_active, AccountItem};
use super::chung::{CANCEL_CLASS, DANGER_CLASS, ERROR_CLASS, NETWORK_ERROR, SUBMIT_CLASS};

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

    view! {
        <Modal title=title on_close=on_close>
            <p class="text-sm leading-relaxed text-slate-300">
                {if lock {
                    "Người này sẽ bị đăng xuất khỏi mọi thiết bị và không đăng nhập được cho đến khi bạn mở khóa. Dữ liệu và lịch sử của họ vẫn được giữ nguyên."
                } else {
                    "Người này sẽ đăng nhập được trở lại bằng mật khẩu hiện có."
                }}
            </p>
            <p class="mt-2 text-sm text-slate-400">
                {item.full_name.clone()} " (" <span class="font-mono">{item.username.clone()}</span> ")"
            </p>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=button_class
                    disabled=move || pending.get()
                    on:click=move |_| { action.dispatch(()); }
                >
                    {move || if pending.get() { "Đang xử lý..." } else { button_text }}
                </button>
            </div>
        </Modal>
    }
}
