//! The "⋯" button of a database: Sửa thời gian chờ · Đổi tên · Xóa database. The main database has only
//! "Sửa thời gian chờ" (fixed name, cannot be removed). Same floating menu as section A.

use leptos::prelude::*;

use crate::api::databases::DatabaseItem;

const ITEM: &str = "block w-full px-3.5 py-2 text-left text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:text-ui-muted disabled:hover:bg-transparent";

#[component]
pub(super) fn MenuDb(
    item: DatabaseItem,
    #[prop(optional)] card: bool,
    on_timeout: Callback<DatabaseItem>,
    on_rename: Callback<DatabaseItem>,
    on_delete: Callback<DatabaseItem>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            open.try_set(false);
        }
    });
    on_cleanup(move || esc.remove());
    // later phases: a database that still holds a data group cannot be removed
    let has_groups = !item.groups.is_empty();
    let is_main = item.is_main;
    let btn_class = if card {
        "h-10 w-11 rounded-[10px] border border-ui-line-strong bg-ui-surface p-0 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft"
    } else {
        "min-h-[1.875rem] w-8 rounded-lg border border-ui-line-strong bg-ui-surface p-0 text-xs text-ui-ink transition hover:bg-ui-chip-soft"
    };
    view! {
        <div class="relative">
            <button type="button" class=btn_class aria-label="Thao tác khác" aria-haspopup="menu"
                aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
                "⋯"
            </button>
            {move || open.get().then(|| {
                let item_timeout = item.clone();
                let item_rename = item.clone();
                let item_delete = item.clone();
                let timeout_label = format!("Sửa thời gian chờ ({} giây)", item.timeout_secs);
                view! {
                    <div class="fixed inset-0 z-40" on:click=move |_| open.set(false)></div>
                    <div role="menu" class="absolute right-0 top-full z-50 mt-1 w-56 overflow-hidden rounded-xl border border-ui-line bg-ui-surface py-1 shadow-[0_8px_24px_rgba(0,0,0,0.15)]">
                        <button type="button" role="menuitem" class=ITEM on:click=move |_| {
                            open.set(false);
                            on_timeout.run(item_timeout.clone());
                        }>{timeout_label}</button>
                        {(!is_main).then(move || view! {
                            <button type="button" role="menuitem" class=ITEM on:click=move |_| {
                                open.set(false);
                                on_rename.run(item_rename.clone());
                            }>"Đổi tên"</button>
                            {if has_groups {
                                view! {
                                    <button type="button" role="menuitem" class=ITEM disabled=true aria-disabled="true">
                                        "Xóa database"
                                        <span class="block text-[0.6875rem] font-normal">"Chuyển hết nhóm dữ liệu đi trước"</span>
                                    </button>
                                }.into_any()
                            } else {
                                view! {
                                    <button type="button" role="menuitem" class=format!("{ITEM} !text-[#b42318]") on:click=move |_| {
                                        open.set(false);
                                        on_delete.run(item_delete.clone());
                                    }>"Xóa database"</button>
                                }.into_any()
                            }}
                        })}
                    </div>
                }
            })}
        </div>
    }
}
