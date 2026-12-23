//! "Sửa cấu hình hộp thư" dialog (mockup `SuaCauHinhMail`): 7 fields in a 2-column grid + one checkbox.
//! The password field starts empty; empty on save = keep the old password. It is cleared once saved.

use leptos::prelude::*;

use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, MAIN_BTN, NETWORK_ERROR};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions, DialogSize};
use crate::event_visual::api::{mail_settings_save, MailSettingsInput, MailSettingsView};

const LABEL: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";

/// Parse the two number boxes; `Err` is the sentence shown in the dialog.
pub(super) fn parse_numbers(port: &str, days: &str) -> Result<(u32, i64), String> {
    let port: u32 = port.trim().parse().ok().filter(|p| (1..=65535).contains(p)).ok_or("Cổng phải từ 1 đến 65535.")?;
    let days: i64 = days.trim().parse().ok().filter(|d| (1..=365).contains(d)).ok_or("Số ngày lấy mail lần đầu phải từ 1 đến 365.")?;
    Ok((port, days))
}

#[component]
pub(super) fn SuaCauHinhMail(current: MailSettingsView, rev: RwSignal<u32>, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    // First setup (no row yet): start from the defaults of the old code.
    let fresh = !current.configured;
    let host = RwSignal::new(current.host.clone());
    let port = RwSignal::new(if fresh { "995".to_string() } else { current.port.to_string() });
    let tls = RwSignal::new(if fresh { "ssl".to_string() } else { current.tls.clone() });
    let prefix = RwSignal::new(if fresh { "[beo.np.vvk]".to_string() } else { current.subject_prefix.clone() });
    let user = RwSignal::new(current.user.clone());
    let password = RwSignal::new(String::new());
    let days = RwSignal::new(if fresh { "7".to_string() } else { current.initial_days.to_string() });
    let accept = RwSignal::new(current.accept_invalid_certs);
    let error = RwSignal::new(None::<String>);
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026); mật khẩu: gõ mới là thay đổi
    let snap = move || (host.get(), port.get(), tls.get(), prefix.get(), user.get(), days.get(), accept.get());
    let goc = untrack(snap);
    let doi = Memo::new(move |_| snap() != goc || !password.get().is_empty());
    let has_password = current.has_password;

    let action = Action::new(move |input: &MailSettingsInput| {
        let input = input.clone();
        async move { mail_settings_save(input).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            password.try_set(String::new());
            toasts.push(true, r.message);
            rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => {
            error.try_set(Some(r.message));
        }
        Some(Err(_)) => {
            error.try_set(Some(NETWORK_ERROR.to_string()));
        }
        None => {}
    });

    let submit = move || {
        let (Some(h), Some(p), Some(t), Some(pre), Some(u), Some(pw), Some(d), Some(a)) = (
            host.try_get_untracked(),
            port.try_get_untracked(),
            tls.try_get_untracked(),
            prefix.try_get_untracked(),
            user.try_get_untracked(),
            password.try_get_untracked(),
            days.try_get_untracked(),
            accept.try_get_untracked(),
        ) else {
            return;
        };
        if h.trim().is_empty() {
            error.set(Some("Nhập máy chủ.".into()));
            return;
        }
        let (port_n, days_n) = match parse_numbers(&p, &d) {
            Ok(v) => v,
            Err(m) => {
                error.set(Some(m));
                return;
            }
        };
        if pre.trim().is_empty() {
            error.set(Some("Nhập tiền tố tiêu đề.".into()));
            return;
        }
        if u.trim().is_empty() {
            error.set(Some("Nhập tên đăng nhập.".into()));
            return;
        }
        if !has_password && pw.is_empty() {
            error.set(Some("Nhập mật khẩu hộp thư.".into()));
            return;
        }
        error.set(None);
        action.dispatch(MailSettingsInput {
            host: h,
            port: port_n,
            tls: t,
            user: u,
            subject_prefix: pre,
            initial_days: days_n,
            accept_invalid_certs: a,
            password: pw,
        });
    };

    let placeholder = if has_password { "•••••••• (để trống = giữ mật khẩu cũ)" } else { "Nhập mật khẩu hộp thư" };
    view! {
        <Dialog title="Sửa cấu hình hộp thư" size=DialogSize::Xl on_close=on_close>
            <form
                class="flex flex-col gap-3.5 px-3 pb-4 pt-3 md:px-5 md:pb-[1.125rem] md:pt-3.5"
                data-testid="sua-cau-hinh-mail"
                on:submit=move |ev| {
                    ev.prevent_default();
                    submit();
                }
            >
                <div class="grid grid-cols-1 gap-x-4 gap-y-3 md:grid-cols-2">
                    <label class=LABEL>
                        <span>"Máy chủ *"</span>
                        <input type="text" class=FIELD autocomplete="off" prop:value=move || host.get() on:input=move |ev| { host.try_set(event_target_value(&ev)); } />
                    </label>
                    <label class=LABEL>
                        <span>"Cổng *"</span>
                        <input type="text" inputmode="numeric" class=FIELD autocomplete="off" prop:value=move || port.get() on:input=move |ev| { port.try_set(event_target_value(&ev)); } />
                    </label>
                    <label class=LABEL>
                        <span>"Bảo mật *"</span>
                        <select class=FIELD prop:value=move || tls.get() on:change=move |ev| { tls.try_set(event_target_value(&ev)); }>
                            <option value="ssl" selected=move || tls.get() == "ssl">"ssl"</option>
                            <option value="starttls" selected=move || tls.get() == "starttls">"starttls"</option>
                            <option value="none" selected=move || tls.get() == "none">"none"</option>
                        </select>
                    </label>
                    <label class=LABEL>
                        <span>"Tiền tố tiêu đề *"</span>
                        <input type="text" class=FIELD autocomplete="off" prop:value=move || prefix.get() on:input=move |ev| { prefix.try_set(event_target_value(&ev)); } />
                    </label>
                    <label class=LABEL>
                        <span>"Tên đăng nhập *"</span>
                        <input type="text" class=FIELD autocomplete="off" prop:value=move || user.get() on:input=move |ev| { user.try_set(event_target_value(&ev)); } />
                    </label>
                    <label class=LABEL>
                        <span>"Mật khẩu *"</span>
                        <input
                            type="password"
                            class=FIELD
                            autocomplete="new-password"
                            placeholder=placeholder
                            prop:value=move || password.get()
                            on:input=move |ev| { password.try_set(event_target_value(&ev)); }
                        />
                    </label>
                    <label class=LABEL>
                        <span>"Lần quét đầu lấy mail (ngày)"</span>
                        <input type="text" inputmode="numeric" class=FIELD autocomplete="off" prop:value=move || days.get() on:input=move |ev| { days.try_set(event_target_value(&ev)); } />
                    </label>
                </div>
                <label class="flex items-center gap-2 text-sm text-ui-ink">
                    <input
                        type="checkbox"
                        class="m-0 size-[1.125rem]"
                        prop:checked=move || accept.get()
                        on:change=move |ev| { accept.try_set(event_target_checked(&ev)); }
                    />
                    "Chấp nhận chứng chỉ không hợp lệ"
                </label>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=MAIN_BTN disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::parse_numbers;

    #[test]
    fn number_boxes() {
        assert_eq!(parse_numbers("995", "7"), Ok((995, 7)));
        assert_eq!(parse_numbers(" 110 ", " 30 "), Ok((110, 30)));
        for bad in ["", "0", "65536", "abc", "-1"] {
            assert_eq!(parse_numbers(bad, "7").unwrap_err(), "Cổng phải từ 1 đến 65535.");
        }
        for bad in ["", "0", "366", "x"] {
            assert_eq!(parse_numbers("995", bad).unwrap_err(), "Số ngày lấy mail lần đầu phải từ 1 đến 365.");
        }
    }
}
