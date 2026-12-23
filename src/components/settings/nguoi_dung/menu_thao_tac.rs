//! "⋯" menu of an account: the less used actions. Only one menu is open at a time (`open` holds the account id).

use leptos::prelude::*;
use crate::api::settings::AccountItem;

const ITEM_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[0.8125rem] text-ui-ink hover:bg-ui-chip-soft";
const ITEM_DANGER_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[0.8125rem] text-ui-late-ink hover:bg-ui-chip-soft";

/// Height the menu needs (4 items); below this much room under the button the menu opens upwards.
#[cfg(feature = "hydrate")]
const MENU_HEIGHT: f64 = 170.0;

/// Inline style placing the menu under the "⋯" button (right edges aligned), or above it near the bottom of the screen.
#[cfg(feature = "hydrate")]
fn menu_place(ev: &leptos::ev::MouseEvent) -> String {
    use leptos::wasm_bindgen::JsCast;
    let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok()) else {
        return String::new();
    };
    let Some(win) = leptos::web_sys::window() else { return String::new() };
    let rect = el.get_bounding_client_rect();
    let view_w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
    // On phones the bottom navigation bar covers the lowest ~72 px of the screen
    let bottom_bar = if view_w < 1024.0 { 72.0 } else { 0.0 };
    let view_h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(768.0) - bottom_bar;
    let cao = MENU_HEIGHT * crate::browser::he_so_chu(view_w);
    let right = (view_w - rect.right()).max(0.0);
    if rect.bottom() + 4.0 + cao > view_h && rect.top() > cao {
        format!("right:{right}px;bottom:{}px", view_h + bottom_bar - rect.top() + 4.0)
    } else {
        format!("right:{right}px;top:{}px", rect.bottom() + 4.0)
    }
}

/// Server side never handles clicks.
#[cfg(not(feature = "hydrate"))]
fn menu_place(_ev: &leptos::ev::MouseEvent) -> String {
    String::new()
}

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
    // Where the menu is drawn (fixed, computed from the button when it opens, so no table/page edge can clip it)
    let place = RwSignal::new(String::new());
    let close_on_esc = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            open.set(None);
        }
    };
    let locked_out = item.lock_minutes > 0;
    let toggle_text = if item.is_active { "Khóa tài khoản" } else { "Mở khóa tài khoản" };
    let (for_unlock, for_reset, for_toggle, for_delete) = (item.clone(), item.clone(), item.clone(), item);

    view! {
        <span class="relative inline-flex" data-menu-root on:keydown=close_on_esc>
            <button
                type="button"
                class="inline-flex h-[1.875rem] w-8 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-xs text-ui-ink hover:bg-ui-chip-soft"
                aria-label="Thao tác khác"
                aria-haspopup="menu"
                aria-expanded=move || if is_open_aria() { "true" } else { "false" }
                on:click=move |ev| {
                    place.set(menu_place(&ev));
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
                        <div
                            role="menu"
                            style=move || place.get()
                            class="fixed z-30 min-w-[11.875rem] rounded-[10px] border border-ui-line-strong bg-ui-surface py-1 shadow-[0_8px_24px_rgba(0,0,0,0.12)]"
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
