//! Một dòng tài khoản trong bảng Người dùng.

use leptos::prelude::*;
use crate::api::settings::{role_badge_class, role_label, AccountItem};

#[component]
pub(super) fn AccountRow(
    item: AccountItem,
    on_edit: Callback<AccountItem>,
    on_reset: Callback<AccountItem>,
    on_toggle: Callback<AccountItem>,
    on_unlock: Callback<AccountItem>,
    on_delete: Callback<AccountItem>,
) -> impl IntoView {
    let for_delete = item.clone();
    let for_edit = item.clone();
    let for_reset = item.clone();
    let for_toggle = item.clone();
    let for_unlock = item.clone();
    let AccountItem {
        username,
        full_name,
        role,
        must_change_password,
        is_active,
        last_login,
        is_me,
        lock_minutes,
        department_name,
        department_color,
        is_head,
        ..
    } = item;

    let role_text = role_label(&role);
    let role_class = role_badge_class(&role);
    let status_class = if is_active {
        "inline-flex items-center whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300"
    } else {
        "inline-flex items-center whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-1 text-xs font-medium text-rose-300"
    };
    let status_text = if is_active { "Hoạt động" } else { "Đã khóa" };
    let login_text = if last_login.is_empty() { "Chưa đăng nhập".to_string() } else { last_login };
    let toggle_text = if is_active { "Khóa" } else { "Mở khóa" };
    let toggle_class = if is_active {
        "rounded-full border border-rose-400/30 px-3 py-1.5 text-xs text-rose-300 transition hover:bg-rose-400/10"
    } else {
        "rounded-full border border-emerald-400/30 px-3 py-1.5 text-xs text-emerald-300 transition hover:bg-emerald-400/10"
    };
    let is_locked_out = lock_minutes > 0;

    view! {
        <tr class="border-t border-white/5 transition hover:bg-white/[0.03]">
            <td class="px-3 py-3">
                <div class="flex items-center gap-2">
                    <span class="text-slate-100">{full_name}</span>
                    {is_me.then(|| view! {
                        <span class="rounded-full bg-cyan-400/15 px-2 py-0.5 text-[11px] font-medium text-cyan-300">"Bạn"</span>
                    })}
                </div>
            </td>
            <td class="px-3 py-3 font-mono text-xs text-slate-300">{username}</td>
            <td class="px-3 py-3"><span class=role_class>{role_text}</span></td>
            <td class="px-3 py-3">
                {if department_name.is_empty() {
                    view! { <span class="text-xs text-slate-500">"— Chưa phân —"</span> }.into_any()
                } else {
                    view! {
                        <span
                            class="inline-flex items-center whitespace-nowrap rounded-full px-2.5 py-1 text-xs font-medium text-white"
                            style=format!("background-color:{}", department_color)
                        >
                            {format!("{}{}", department_name, if is_head { " ★" } else { "" })}
                        </span>
                    }
                    .into_any()
                }}
            </td>
            <td class="px-3 py-3">
                <span class=status_class>{status_text}</span>
                {is_locked_out.then(|| view! {
                    <span class="ml-2 rounded-full bg-amber-400/15 px-2 py-0.5 text-[11px] text-amber-300">
                        {format!("Khóa đăng nhập {lock_minutes} phút")}
                    </span>
                })}
            </td>
            <td class="px-3 py-3 text-xs text-slate-300">
                {login_text}
                {must_change_password.then(|| view! {
                    <span class="ml-2 rounded-full bg-amber-400/15 px-2 py-0.5 text-[11px] text-amber-300">"Chờ đổi mật khẩu"</span>
                })}
            </td>
            <td class="px-3 py-3">
                <div class="flex flex-wrap justify-end gap-2">
                    {is_locked_out.then(|| view! {
                        <button
                            type="button"
                            class="rounded-full border border-amber-400/30 px-3 py-1.5 text-xs text-amber-300 transition hover:bg-amber-400/10"
                            on:click=move |_| on_unlock.run(for_unlock.clone())
                        >
                            "Mở khóa đăng nhập"
                        </button>
                    })}
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 hover:text-white"
                        on:click=move |_| on_edit.run(for_edit.clone())
                    >
                        "Sửa"
                    </button>
                    {(!is_me).then(|| view! {
                        <button
                            type="button"
                            class="rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 hover:text-white"
                            on:click=move |_| on_reset.run(for_reset.clone())
                        >
                            "Đặt lại mật khẩu"
                        </button>
                        <button type="button" class=toggle_class on:click=move |_| on_toggle.run(for_toggle.clone())>
                            {toggle_text}
                        </button>
                        <button
                            type="button"
                            class="rounded-full border border-rose-400/30 px-3 py-1.5 text-xs text-rose-300 transition hover:bg-rose-400/10"
                            on:click=move |_| on_delete.run(for_delete.clone())
                        >
                            "Xóa"
                        </button>
                    })}
                </div>
            </td>
        </tr>
    }
}
