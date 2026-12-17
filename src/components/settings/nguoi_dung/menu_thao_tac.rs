//! "⋯" menu of an account: the less used actions. Only one menu is open at a time (`open` holds the account id).

use leptos::prelude::*;
use crate::api::settings::AccountItem;

const ITEM_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[13px] text-ui-ink hover:bg-ui-chip-soft";
const ITEM_DANGER_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[13px] text-ui-late-ink hover:bg-ui-chip-soft";

#[component]
pub(super) fn MenuThaoTac(
    item: AccountItem,
    open: RwSignal<Option<String>>,
    on_reset: Callback<AccountItem>,
    on_toggle: Callback<AccountItem>,
    on_unlock: Callback<AccountItem>,
    on_delete: Callback<AccountItem>,
) -> impl IntoView {
    let id = item.id.clone();
    let is_open = {
        let id = id.clone();
        move || open.get().as_deref() == Some(id.as_str())
    };
    let is_open_aria = is_open.clone();
    let toggle_id = id.clone();
    let close_on_esc = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            open.set(None);
        }
    };
    let locked_out = item.lock_minutes > 0;
    let toggle_text = if item.is_active { "Khóa tài khoản" } else { "Mở khóa tài khoản" };
    let (for_unlock, for_reset, for_toggle, for_delete) = (item.clone(), item.clone(), item.clone(), item);

    view! {
        <span class="relative inline-flex" on:keydown=close_on_esc>
            <button
                type="button"
                class="inline-flex h-[30px] w-8 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-xs text-ui-ink hover:bg-ui-chip-soft"
                aria-label="Thao tác khác"
                aria-haspopup="menu"
                aria-expanded=move || if is_open_aria() { "true" } else { "false" }
                on:click=move |_| {
                    let now = open.get_untracked();
                    open.set(if now.as_deref() == Some(toggle_id.as_str()) { None } else { Some(toggle_id.clone()) });
                }
            >
                "⋯"
            </button>
            {move || {
                is_open().then(|| {
                    let (u, r, t, d) = (for_unlock.clone(), for_reset.clone(), for_toggle.clone(), for_delete.clone());
                    view! {
                        // Transparent layer over the screen: a click outside closes the menu
                        <div class="fixed inset-0 z-20" on:click=move |_| open.set(None)></div>
                        <div
                            role="menu"
                            class="absolute right-0 top-[34px] z-30 min-w-[190px] rounded-[10px] border border-ui-line-strong bg-ui-surface py-1 shadow-[0_8px_24px_rgba(0,0,0,0.12)]"
                        >
                            {locked_out.then(|| view! {
                                <button type="button" role="menuitem" class=ITEM_CLASS
                                    on:click=move |_| { open.set(None); on_unlock.run(u.clone()); }>
                                    "Mở khóa đăng nhập"
                                </button>
                            })}
                            <button type="button" role="menuitem" class=ITEM_CLASS
                                on:click=move |_| { open.set(None); on_reset.run(r.clone()); }>
                                "Đặt lại mật khẩu"
                            </button>
                            <button type="button" role="menuitem" class=ITEM_DANGER_CLASS
                                on:click=move |_| { open.set(None); on_toggle.run(t.clone()); }>
                                {toggle_text}
                            </button>
                            <button type="button" role="menuitem" class=ITEM_DANGER_CLASS
                                on:click=move |_| { open.set(None); on_delete.run(d.clone()); }>
                                "Xóa tài khoản"
                            </button>
                        </div>
                    }
                })
            }}
        </span>
    }
}
