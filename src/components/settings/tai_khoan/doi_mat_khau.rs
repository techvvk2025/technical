//! Form đổi mật khẩu dùng chung cho thẻ "Tài khoản của tôi" và trang `/change-password` (mật khẩu tạm).

use leptos::prelude::*;

use crate::api::auth::change_password;
use crate::components::form::TextField;

#[component]
pub fn DoiMatKhauForm(
    on_done: Callback<()>,
    #[prop(optional)] on_cancel: Option<Callback<()>>,
) -> impl IntoView {
    let current = RwSignal::new(String::new());
    let new_password = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    let action = Action::new(|input: &(String, String, String)| {
        let (current, new_password, confirm) = input.clone();
        async move { change_password(current, new_password, confirm).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            current.set(String::new());
            new_password.set(String::new());
            confirm.set(String::new());
            on_done.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        if current.get().is_empty() || new_password.get().is_empty() || confirm.get().is_empty() {
            error.set(Some("Vui lòng nhập đầy đủ các ô.".to_string()));
            return;
        }
        if new_password.get() != confirm.get() {
            error.set(Some("Mật khẩu xác nhận không khớp.".to_string()));
            return;
        }
        action.dispatch((current.get(), new_password.get(), confirm.get()));
    };

    let cancel = move |_| {
        current.set(String::new());
        new_password.set(String::new());
        confirm.set(String::new());
        error.set(None);
        if let Some(cb) = on_cancel {
            cb.run(());
        }
    };

    view! {
        <form class="flex flex-col gap-3" on:submit=on_submit>
            <TextField label="Mật khẩu hiện tại" value=current kind="password" autocomplete="current-password" name="current_password" />
            <TextField label="Mật khẩu mới" value=new_password kind="password" autocomplete="new-password" name="new_password" />
            <TextField label="Nhập lại mật khẩu mới" value=confirm kind="password" autocomplete="new-password" name="confirm_password" />
            <p class="m-0 rounded-lg bg-ui-late-bg px-2.5 py-2 text-[0.8125rem] text-ui-late-ink" class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="grid gap-2 has-[:nth-child(2)]:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:flex md:justify-end">
                {on_cancel.map(|_| view! {
                    <button type="button" class="h-10 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink" on:click=cancel>"Hủy"</button>
                })}
                <button type="submit" data-main="" class="h-10 whitespace-nowrap rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60" disabled=move || pending.get() || current.get().is_empty() || new_password.get().is_empty() || confirm.get().is_empty()>
                    {move || if pending.get() { "Đang lưu..." } else { "Lưu mật khẩu mới" }}
                </button>
            </div>
        </form>
    }
}
