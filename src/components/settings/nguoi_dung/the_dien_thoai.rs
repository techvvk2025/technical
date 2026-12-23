//! Một tài khoản dạng thẻ (điện thoại, thay cho dòng bảng).

use leptos::prelude::*;
use crate::api::settings::AccountItem;
use super::menu_thao_tac::MenuThaoTac;
use super::nhan::{dept_pill, me_pill, role_pill, status_pill, warn_pill};

#[component]
pub(super) fn TheTaiKhoan(
    item: AccountItem,
    menu_open: RwSignal<Option<String>>,
    on_edit: Callback<AccountItem>,
    on_reset: Callback<AccountItem>,
    on_toggle: Callback<AccountItem>,
    on_unlock: Callback<AccountItem>,
    on_delete: Callback<AccountItem>,
) -> impl IntoView {
    let for_edit = item.clone();
    let for_menu = item.clone();
    let AccountItem {
        username,
        full_name,
        role,
        must_change_password,
        password_unset,
        is_active,
        last_login,
        is_me,
        lock_minutes,
        department_name,
        department_color,
        is_head,
        ..
    } = item;
    let login_text = if last_login.is_empty() { "Chưa đăng nhập".to_string() } else { last_login };
    // Line 3 only when the account has something special to say
    let has_flags = !is_active || lock_minutes > 0 || password_unset || must_change_password;

    view! {
        <article class="the-noi flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5">
            <div class="flex items-center justify-between gap-1.5">
                <span class="flex min-w-0 items-center gap-1.5">
                    <b class="min-w-0 text-[0.9375rem] [overflow-wrap:anywhere]">{full_name}</b>
                    {is_me.then(me_pill)}
                </span>
                <span class="flex shrink-0 gap-1">
                    <button
                        type="button"
                        class="min-h-[2.125rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink"
                        on:click=move |_| on_edit.run(for_edit.clone())
                    >
                        "Sửa"
                    </button>
                    {(!is_me).then(|| view! {
                        <MenuThaoTac item=for_menu open=menu_open on_reset=on_reset on_toggle=on_toggle on_unlock=on_unlock on_delete=on_delete />
                    })}
                </span>
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
                <span class="font-mono text-xs text-ui-ink-3">{username}</span>
                {role_pill(&role)}
                {dept_pill(department_name, department_color, is_head)}
            </div>
            {has_flags.then(|| view! {
                <div class="flex flex-wrap items-center gap-1.5">
                    {(!is_active).then(|| status_pill(false))}
                    {(lock_minutes > 0).then(|| warn_pill(format!("Khóa đăng nhập {lock_minutes} phút")))}
                    {if password_unset {
                        Some(warn_pill("Chưa đặt mật khẩu".to_string()))
                    } else {
                        must_change_password.then(|| warn_pill("Chờ đổi mật khẩu".to_string()))
                    }}
                </div>
            })}
            <span class="text-xs text-ui-muted">{format!("Đăng nhập gần nhất: {login_text}")}</span>
        </article>
    }
}
