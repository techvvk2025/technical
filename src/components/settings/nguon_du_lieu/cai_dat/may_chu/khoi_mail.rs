//! The "Mail" block of section E: status, Kiểm tra kết nối, Sửa cấu hình, and the 8 facts about the mailbox setting.
//! The password is never shown (the server only says whether one is set).

use leptos::prelude::*;

use super::super::chung::{ERROR_BOX, NETWORK_ERROR, SMALL_BTN};
use crate::components::toast::Toasts;
use crate::event_visual::api::{mail_settings_check, MailActionResult, MailSettingsView};

const PILL: &str = "inline-flex min-h-[1.375rem] items-center rounded-full px-2 py-0.5 text-[0.6875rem] font-semibold";
const PHONE_CHECK_BTN: &str = "min-h-10 flex-1 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
const PHONE_EDIT_BTN: &str = "min-h-10 flex-1 whitespace-nowrap rounded-[10px] border border-[#0f5f63] bg-ui-surface px-3 text-[0.8125rem] font-semibold text-ui-accent transition hover:bg-ui-accent-bg-soft";
const EDIT_BTN: &str = "min-h-[1.875rem] whitespace-nowrap rounded-lg border border-[#0f5f63] bg-ui-surface px-2.5 text-xs font-semibold text-ui-accent transition hover:bg-ui-accent-bg-soft";

/// Pill class, pill text for the mailbox status.
pub(super) fn status_pill(v: &MailSettingsView) -> (&'static str, String) {
    if !v.configured {
        return ("bg-ui-chip text-ui-muted", "Chưa cấu hình".into());
    }
    match v.last_check_ok {
        Some(true) => ("bg-[#e5f2ea] text-[#1d5e37]", "✔ Kết nối được".into()),
        Some(false) => ("bg-ui-late-bg text-ui-late-ink", format!("✖ {}", v.last_check_message)),
        None => ("bg-ui-chip text-ui-muted", "Chưa kiểm tra".into()),
    }
}

fn port_text(v: &MailSettingsView) -> String {
    if v.configured { v.port.to_string() } else { "—".into() }
}

/// The 8 facts: (label, value, monospace?). A missing setting shows "—".
pub(super) fn facts(v: &MailSettingsView) -> Vec<(&'static str, String, bool)> {
    let dash = |s: &str| if v.configured && !s.is_empty() { s.to_string() } else { "—".to_string() };
    let password = if !v.configured {
        "—".to_string()
    } else if v.has_password {
        "••••••••".to_string()
    } else {
        "Chưa đặt".to_string()
    };
    vec![
        ("Máy chủ", dash(&v.host), true),
        ("Cổng", port_text(v), false),
        ("Bảo mật", dash(&v.tls), false),
        ("Tên đăng nhập", dash(&v.user), true),
        ("Mật khẩu", password, false),
        ("Tiền tố tiêu đề", dash(&v.subject_prefix), true),
        ("Lần quét đầu lấy mail", if v.configured { format!("{} ngày", v.initial_days) } else { "—".into() }, false),
        (
            "Chứng chỉ không hợp lệ",
            if !v.configured {
                "—".into()
            } else if v.accept_invalid_certs {
                "Chấp nhận".into()
            } else {
                "Không chấp nhận".into()
            },
            false,
        ),
    ]
}

#[component]
pub(super) fn KhoiMail(
    mail: Resource<Result<MailSettingsView, ServerFnError>>,
    rev: RwSignal<u32>,
    on_edit: Callback<MailSettingsView>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let check = Action::new(move |_: &()| async move { mail_settings_check().await });
    let pending = check.pending();
    Effect::new(move |_| match check.value().get() {
        Some(Ok(MailActionResult { ok: true, .. })) => {
            toasts.push(true, "Mail: kết nối được.");
            rev.update(|n| *n += 1);
        }
        Some(Ok(r)) => {
            toasts.push(false, r.message);
            rev.update(|n| *n += 1);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    view! {
        <Transition fallback=|| view! { <p class="m-0 py-2 text-[0.8125rem] text-ui-muted">"Đang tải…"</p> }>
            {move || Suspend::new(async move {
                match mail.await {
                    Err(e) => view! { <p class=ERROR_BOX role="alert">{format!("Không tải được cấu hình mail. {}", crate::components::ui::err_text(&e))}</p> }.into_any(),
                    Ok(v) => {
                        let (pill_class, pill_text) = status_pill(&v);
                        let configured = v.configured;
                        let label = v.last_check_label.clone();
                        let show_time = configured && !label.is_empty();
                        let edit_view = v.clone();
                        let edit_view_2 = v.clone();
                        let rows = facts(&v);
                        let buttons = move |mobile: bool| {
                            let v = if mobile { edit_view.clone() } else { edit_view_2.clone() };
                            let (cls_a, cls_b) = if mobile {
                                (PHONE_CHECK_BTN, PHONE_EDIT_BTN)
                            } else {
                                (SMALL_BTN, EDIT_BTN)
                            };
                            view! {
                                <button type="button" class=cls_a disabled=move || !configured || pending.get() on:click=move |_| { check.dispatch(()); }>
                                    "Kiểm tra kết nối"
                                </button>
                                <button type="button" class=cls_b on:click=move |_| on_edit.run(v.clone())>"Sửa cấu hình"</button>
                            }
                        };
                        let desktop_buttons = buttons(false);
                        let mobile_buttons = buttons(true);
                        view! {
                            <div class="flex flex-col gap-2" data-testid="khoi-mail">
                                <div class="flex flex-wrap items-center justify-between gap-2 pt-1">
                                    <span class="flex min-w-0 flex-wrap items-center gap-2">
                                        <b class="text-sm">"Mail"</b>
                                        <span
                                            class=move || format!("{PILL} {}", if pending.get() { "bg-ui-chip text-ui-muted" } else { pill_class })
                                            data-testid="mail-trang-thai"
                                        >
                                            {move || if pending.get() { "Đang kiểm tra…".to_string() } else { pill_text.clone() }}
                                        </span>
                                        {show_time.then(|| view! { <span class="hidden text-[0.6875rem] text-ui-muted md:inline">{label.clone()}</span> })}
                                    </span>
                                    <span class="hidden items-center gap-1 md:flex">{desktop_buttons}</span>
                                </div>
                                {show_time.then(|| view! { <div class="-mt-1.5 text-[0.6875rem] text-ui-muted md:hidden">{format!("Kiểm tra {label}")}</div> })}
                                <div class="flex flex-col md:grid md:grid-cols-4 md:gap-x-4 md:gap-y-3 md:py-1" data-testid="mail-thong-tin">
                                    {rows
                                        .into_iter()
                                        .map(|(name, value, mono)| {
                                            let mono_class = if mono { "font-mono text-xs break-all" } else { "" };
                                            let password_note = (name == "Mật khẩu" && value == "••••••••")
                                                .then(|| view! { <span class="text-xs text-ui-muted">" (không hiển thị lại)"</span> });
                                            view! {
                                                <div class="flex justify-between gap-2.5 border-t border-ui-line-soft py-1.5 text-[0.8125rem] first:border-t-0 md:flex-col md:justify-start md:gap-0.5 md:border-0 md:py-0">
                                                    <span class="shrink-0 text-ui-muted md:text-xs">{name}</span>
                                                    <span class="min-w-0 text-right md:text-left">
                                                        <span class=mono_class>{value}</span>
                                                        {password_note}
                                                    </span>
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                                <div class="text-xs text-ui-muted">
                                    "Dùng cho: " <b class="text-ui-ink">"Quét mail phiếu BEO"</b>
                                    " (Nguồn dữ liệu → Lịch tiệc). Hộp thư đọc qua POP3."
                                    <span class="hidden md:inline">" \"Sửa cấu hình\" mở cửa sổ Sửa cấu hình hộp thư."</span>
                                </div>
                                <div class="flex items-center gap-1.5 md:hidden">{mobile_buttons}</div>
                            </div>
                        }
                        .into_any()
                    }
                }
            })}
        </Transition>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(configured: bool) -> MailSettingsView {
        MailSettingsView {
            host: if configured { "mail.example.test".into() } else { String::new() },
            port: if configured { 995 } else { 0 },
            tls: if configured { "ssl".into() } else { String::new() },
            user: if configured { "box@example.test".into() } else { String::new() },
            subject_prefix: if configured { "[beo.np.vvk]".into() } else { String::new() },
            initial_days: if configured { 7 } else { 0 },
            accept_invalid_certs: false,
            has_password: configured,
            configured,
            last_check_ok: None,
            last_check_label: String::new(),
            last_check_message: String::new(),
        }
    }

    #[test]
    fn status_texts() {
        assert_eq!(status_pill(&view(false)).1, "Chưa cấu hình");
        assert_eq!(status_pill(&view(true)).1, "Chưa kiểm tra");
        let mut v = view(true);
        v.last_check_ok = Some(true);
        assert_eq!(status_pill(&v).1, "✔ Kết nối được");
        v.last_check_ok = Some(false);
        v.last_check_message = "Đăng nhập mail thất bại".into();
        assert_eq!(status_pill(&v).1, "✖ Đăng nhập mail thất bại");
    }

    #[test]
    fn eight_facts_in_mockup_order() {
        let f = facts(&view(true));
        let names: Vec<_> = f.iter().map(|x| x.0).collect();
        assert_eq!(
            names,
            ["Máy chủ", "Cổng", "Bảo mật", "Tên đăng nhập", "Mật khẩu", "Tiền tố tiêu đề", "Lần quét đầu lấy mail", "Chứng chỉ không hợp lệ"]
        );
        assert_eq!(f[4].1, "••••••••");
        assert_eq!(f[6].1, "7 ngày");
        assert_eq!(f[7].1, "Không chấp nhận");
        let mut v = view(true);
        v.has_password = false;
        v.accept_invalid_certs = true;
        let f = facts(&v);
        assert_eq!((f[4].1.as_str(), f[7].1.as_str()), ("Chưa đặt", "Chấp nhận"));
        assert!(facts(&view(false)).iter().all(|x| x.1 == "—"));
    }
}
