//! "⋯" menu of a department card (phone). Only one menu is open at a time (`open` holds the department id).

use leptos::prelude::*;
use crate::api::departments::DepartmentItem;

const ITEM_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[13px] text-ui-ink hover:bg-ui-chip-soft";
const ITEM_DANGER_CLASS: &str = "block min-h-9 w-full whitespace-nowrap px-3 py-2 text-left text-[13px] text-ui-late-ink hover:bg-ui-chip-soft";

#[component]
pub(super) fn MenuBoPhan(
    item: DepartmentItem,
    open: RwSignal<Option<String>>,
    on_toggle: Callback<DepartmentItem>,
    on_delete: Callback<DepartmentItem>,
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
    let toggle_text = if item.is_active { "Ngừng bộ phận" } else { "Bật lại bộ phận" };
    let can_delete = item.members == 0;
    let (for_toggle, for_delete) = (item.clone(), item);

    view! {
        <span class="relative inline-flex" on:keydown=close_on_esc>
            <button
                type="button"
                class="inline-flex h-[34px] w-8 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-xs text-ui-ink hover:bg-ui-chip-soft"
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
                    let (t, d) = (for_toggle.clone(), for_delete.clone());
                    view! {
                        // Transparent layer over the screen: a click outside closes the menu
                        <div class="fixed inset-0 z-20" on:click=move |_| open.set(None)></div>
                        <div
                            role="menu"
                            class="absolute right-0 top-[38px] z-30 min-w-[170px] rounded-[10px] border border-ui-line-strong bg-ui-surface py-1 shadow-[0_8px_24px_rgba(0,0,0,0.12)]"
                        >
                            <button type="button" role="menuitem" class=ITEM_CLASS
                                on:click=move |_| { open.set(None); on_toggle.run(t.clone()); }>
                                {toggle_text}
                            </button>
                            {can_delete.then(|| view! {
                                <button type="button" role="menuitem" class=ITEM_DANGER_CLASS
                                    on:click=move |_| { open.set(None); on_delete.run(d.clone()); }>
                                    "Xóa bộ phận"
                                </button>
                            })}
                        </div>
                    }
                })
            }}
        </span>
    }
}
