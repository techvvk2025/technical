//! "Đặt mật khẩu lần đầu" step of /login: the account has no password yet, so the user chooses one (twice).
//! Dark style like /login and /change-password. The password never leaves the two signals (no log/console).

use leptos::prelude::*;

use crate::api::auth::setup_first_password;
use crate::browser::hard_navigate;
use crate::components::form::TextField;

/// `username` is the account being set up (read-only); `new_password` may be pre-filled from the login form.
/// `on_back` returns to the login form.
#[component]
pub fn DatMatKhauLanDau(
    username: String,
    new_password: RwSignal<String>,
    on_back: Callback<()>,
) -> impl IntoView {
    let confirm = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    let account = username.clone();
    let action = Action::new(move |input: &(String, String)| {
        let (new_password, confirm) = input.clone();
        let username = account.clone();
        async move { setup_first_password(username, new_password, confirm).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            new_password.set(String::new());
            confirm.set(String::new());
            hard_navigate("/");
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        if new_password.get().is_empty() || confirm.get().is_empty() {
            error.set(Some("Vui lòng nhập đầy đủ các ô.".to_string()));
            return;
        }
        if new_password.get() != confirm.get() {
            error.set(Some("Mật khẩu xác nhận không khớp.".to_string()));
            return;
        }
        action.dispatch((new_password.get(), confirm.get()));
    };

    let back = move |_| {
        new_password.set(String::new());
        confirm.set(String::new());
        error.set(None);
        on_back.run(());
    };

    view! {
        <form class="space-y-4" on:submit=on_submit>
            <div class="block">
                <span class="mb-1.5 block text-xs font-medium text-slate-300">"Tên đăng nhập"</span>
                <p
                    id="setup-username"
                    class="m-0 flex h-11 w-full items-center rounded-xl border border-white/10 bg-slate-900/40 px-3.5 font-mono text-sm text-slate-300"
                >
                    {username}
                </p>
            </div>
            <TextField label="Mật khẩu mới" value=new_password kind="password" autocomplete="new-password" name="new_password" />
            <TextField label="Nhập lại mật khẩu mới" value=confirm kind="password" autocomplete="new-password" name="confirm_password" />

            <p
                class="rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
                class:hidden=move || error.get().is_none()
                role="alert"
            >
                {move || error.get()}
            </p>

            <button
                type="submit"
                class="h-11 w-full rounded-xl bg-cyan-400 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60"
                disabled=move || pending.get() || new_password.with(|p| p.is_empty()) || confirm.with(|c| c.is_empty())
            >
                {move || if pending.get() { "Đang lưu…" } else { "Đặt mật khẩu và đăng nhập" }}
            </button>
            <button type="button" class="block w-full text-center text-sm text-cyan-300 hover:text-cyan-200" on:click=back>
                "← Quay lại"
            </button>
        </form>
    }
}
