use leptos::prelude::*;

use crate::api::auth::login;
use crate::browser::{hard_navigate, sau_dang_nhap};
use crate::components::auth_shell::AuthShell;
use crate::components::dat_mat_khau_lan_dau::DatMatKhauLanDau;
use crate::components::form::TextField;

#[component]
pub fn LoginPage() -> impl IntoView {
    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    // Some(username) once the server says the account has no password yet
    let setup = RwSignal::new(None::<String>);

    let login_action = Action::new(|input: &(String, String)| {
        let (username, password) = input.clone();
        async move { login(username, password).await }
    });
    let pending = login_action.pending();

    // Phản ứng với kết quả đăng nhập (chỉ chạy phía trình duyệt)
    Effect::new(move |_| match login_action.value().get() {
        Some(Ok(r)) if r.ok => {
            if r.must_change_password {
                hard_navigate("/change-password");
            } else {
                hard_navigate(&sau_dang_nhap());
            }
        }
        Some(Ok(r)) if r.needs_password_setup => {
            // Keep what was typed in the password box as the first new password
            setup.set(Some(username.get_untracked().trim().to_lowercase()));
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        if username.get().trim().is_empty() {
            error.set(Some("Vui lòng nhập tên đăng nhập.".to_string()));
            return;
        }
        login_action.dispatch((username.get(), password.get()));
    };

    view! {
        {move || match setup.get() {
            Some(name) => view! {
                <AuthShell title="Đặt mật khẩu lần đầu" subtitle="Tài khoản của bạn chưa có mật khẩu. Hãy tự đặt mật khẩu (nhập hai lần) để đăng nhập.">
                    <DatMatKhauLanDau
                        username=name
                        new_password=password
                        on_back=Callback::new(move |_| setup.set(None))
                    />
                </AuthShell>
            }
            .into_any(),
            None => view! {
                <AuthShell title="Đăng nhập" subtitle="Lần đầu đăng nhập: nhập tên đăng nhập, bấm Đăng nhập rồi tự đặt mật khẩu.">
                    <form class="flex flex-col gap-4" on:submit=on_submit>
                        <TextField label="Tên đăng nhập" value=username autocomplete="username" name="username" />
                        <TextField label="Mật khẩu" value=password kind="password" autocomplete="current-password" name="password" />

                        <p
                            class="m-0 rounded-lg bg-ui-late-bg px-2.5 py-2 text-[0.8125rem] text-ui-late-ink"
                            class:hidden=move || error.get().is_none()
                            role="alert"
                        >
                            {move || error.get()}
                        </p>

                        <button
                            type="submit"
                            class="nut-chinh h-11 w-full cursor-pointer rounded-[10px] text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60"
                            disabled=move || pending.get()
                        >
                            {move || if pending.get() { "Đang đăng nhập..." } else { "Đăng nhập" }}
                        </button>
                    </form>
                    <p class="mt-5 text-center text-xs text-ui-muted">
                        "Quên mật khẩu? Liên hệ quản trị viên để được đặt lại."
                    </p>
                </AuthShell>
            }
            .into_any(),
        }}
    }
}
