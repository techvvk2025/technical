//! Form đổi mật khẩu dùng chung cho thẻ "Tài khoản của tôi" và trang `/change-password` (mật khẩu tạm).

use leptos::prelude::*;

use crate::api::auth::change_password;
use crate::components::form::TextField;

#[component]
pub fn DoiMatKhauForm(
    on_done: Callback<()>,
    #[prop(optional)] on_cancel: Option<Callback<()>>,
    /// Light style of the Tài khoản của tôi card; the default is the dark style of `/change-password`.
    #[prop(optional)]
    light: bool,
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

    let error_class = if light {
        "m-0 rounded-lg bg-ui-late-bg px-2.5 py-2 text-[13px] text-ui-late-ink"
    } else {
        "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
    };
    let (form_class, row_class, cancel_class, submit_class) = if light {
        (
            "flex flex-col gap-3",
            "grid grid-cols-[minmax(0,1fr)_minmax(0,2fr)] gap-2 md:flex md:justify-end",
            "h-10 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink",
            "h-10 whitespace-nowrap rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60",
        )
    } else {
        (
            "space-y-4",
            "flex gap-2 md:justify-end",
            "h-11 flex-1 rounded-xl border border-ui-line-strong bg-ui-surface px-5 text-sm font-semibold text-ui-ink md:flex-none",
            "h-11 w-full rounded-xl bg-cyan-400 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60",
        )
    };
    view! {
        <form class=form_class on:submit=on_submit>
            <TextField label="Mật khẩu hiện tại" value=current kind="password" autocomplete="current-password" name="current_password" light=light />
            <TextField label="Mật khẩu mới" value=new_password kind="password" autocomplete="new-password" name="new_password" light=light />
            <TextField label="Nhập lại mật khẩu mới" value=confirm kind="password" autocomplete="new-password" name="confirm_password" light=light />
            <p class=error_class class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class=row_class>
                {on_cancel.map(|_| view! {
                    <button type="button" class=cancel_class on:click=cancel>"Hủy"</button>
                })}
                <button type="submit" data-main="" class=submit_class disabled=move || pending.get() || current.get().is_empty() || new_password.get().is_empty() || confirm.get().is_empty()>
                    {move || if pending.get() { "Đang lưu..." } else { "Lưu mật khẩu mới" }}
                </button>
            </div>
        </form>
    }
}
