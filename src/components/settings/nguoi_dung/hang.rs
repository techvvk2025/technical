//! Một dòng tài khoản trong bảng Người dùng (màn hình rộng).

use leptos::prelude::*;
use crate::api::settings::AccountItem;
use super::menu_thao_tac::MenuThaoTac;
use super::nhan::{dept_pill, me_pill, role_pill, status_pill, warn_pill};

#[component]
pub(super) fn AccountRow(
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

    view! {
        <tr class="group border-t border-ui-line-soft transition hover:bg-ui-chip-soft">
            <td class="whitespace-nowrap px-2 py-1.5 text-[0.8125rem]">
                <span class="inline-flex items-center gap-1">
                    <b>{full_name}</b>
                    {is_me.then(me_pill)}
                </span>
            </td>
            <td class="px-2 py-1.5 font-mono text-xs text-ui-ink-3">{username}</td>
            <td class="px-2 py-1.5">{role_pill(&role)}</td>
            <td class="px-2 py-1.5">{dept_pill(department_name, department_color, is_head)}</td>
            <td class="whitespace-nowrap px-2 py-1.5">
                <span class="inline-flex items-center gap-1">
                    {status_pill(is_active)}
                    {(lock_minutes > 0).then(|| warn_pill(format!("Khóa đăng nhập {lock_minutes} phút")))}
                </span>
            </td>
            <td class="whitespace-nowrap px-2 py-1.5 text-xs">
                <span class="inline-flex items-center gap-1">
                    {login_text}
                    {if password_unset {
                        Some(warn_pill("Chưa đặt mật khẩu".to_string()))
                    } else {
                        must_change_password.then(|| warn_pill("Chờ đổi mật khẩu".to_string()))
                    }}
                </span>
            </td>
            // Menu "⋯" đang mở: ô này phải nằm trên ô cùng cột của các dòng dưới, không thì menu bị che (L044)
            <td class="sticky right-0 has-[[role=menu]]:z-30 whitespace-nowrap bg-ui-surface px-2 transition group-hover:bg-ui-chip-soft py-1.5 shadow-[-6px_0_6px_-6px_rgba(0,0,0,0.15)]">
                <div class="flex justify-end gap-1">
                    <button
                        type="button"
                        class="min-h-[1.875rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft"
                        on:click=move |_| on_edit.run(for_edit.clone())
                    >
                        "Sửa"
                    </button>
                    {(!is_me).then(|| view! {
                        <MenuThaoTac item=for_menu open=menu_open on_reset=on_reset on_toggle=on_toggle on_unlock=on_unlock on_delete=on_delete />
                    })}
                </div>
            </td>
        </tr>
    }
}
