//! The "⋯" button of a key and its floating menu: Đổi tên khóa · Đặt làm mặc định · Xóa khóa.
//! The Default key has no "Đặt làm mặc định", and "Xóa khóa" is greyed with the reason (the Default key cannot be deleted).

use leptos::prelude::*;

use crate::api::google_keys::{set_default_google_key, GoogleKeyItem};
use crate::components::toast::Toasts;
use super::super::chung::{DeleteTarget, KeysCtx, NETWORK_ERROR};

const ITEM: &str = "block w-full px-3.5 py-2 text-left text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:text-ui-muted disabled:hover:bg-transparent";

#[component]
pub(super) fn MenuKhoa(
    item: GoogleKeyItem,
    default_key: Option<GoogleKeyItem>,
    /// Phone card: bigger button (44 px wide).
    #[prop(optional)]
    card: bool,
    on_rename: Callback<GoogleKeyItem>,
    on_delete: Callback<DeleteTarget>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let open = RwSignal::new(false);
    let is_default = item.is_default;
    // Esc closes the menu. The listener lives on `window`, so it is removed explicitly when the row goes away
    // (the handle does not remove itself when dropped).
    let esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            open.try_set(false);
        }
    });
    on_cleanup(move || esc.remove());

    let id = item.id.clone();
    let name = item.name.clone();
    let set_default = Action::new(move |_: &()| {
        let id = id.clone();
        async move { set_default_google_key(id).await }
    });
    let pending = set_default.pending();
    Effect::new(move |_| match set_default.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, format!("Đã đặt \"{name}\" làm khóa Mặc định"));
            ctx.keys_rev.update(|n| *n += 1);
        }
        Some(Ok(r)) => toasts.push(false, r.message),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let item_rename = item.clone();
    let item_delete = item.clone();
    let btn_class = if card {
        "h-10 w-11 rounded-[10px] border border-ui-line-strong bg-ui-surface p-0 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft disabled:opacity-60"
    } else {
        "min-h-[1.875rem] w-8 rounded-lg border border-ui-line-strong bg-ui-surface p-0 text-xs text-ui-ink transition hover:bg-ui-chip-soft disabled:opacity-60"
    };
    view! {
        <div class="relative">
            <button
                type="button"
                class=btn_class
                aria-label="Thao tác khác"
                aria-haspopup="menu"
                aria-expanded=move || open.get().to_string()
                disabled=move || pending.get()
                on:click=move |_| open.update(|o| *o = !*o)
            >
                "⋯"
            </button>
            {move || open.get().then(|| {
                let item_rename = item_rename.clone();
                let item_delete = item_delete.clone();
                let default_key = default_key.clone();
                view! {
                    // Transparent layer over the screen: a click outside closes the menu
                    <div class="fixed inset-0 z-40" on:click=move |_| open.set(false)></div>
                    <div role="menu" class="absolute right-0 top-full z-50 mt-1 w-52 overflow-hidden rounded-xl border border-ui-line bg-ui-surface py-1 shadow-[0_8px_24px_rgba(0,0,0,0.15)]">
                        <button
                            type="button"
                            role="menuitem"
                            class=ITEM
                            on:click=move |_| {
                                open.set(false);
                                on_rename.run(item_rename.clone());
                            }
                        >
                            "Đổi tên khóa"
                        </button>
                        {(!is_default).then(|| view! {
                            <button
                                type="button"
                                role="menuitem"
                                class=ITEM
                                on:click=move |_| {
                                    open.set(false);
                                    set_default.dispatch(());
                                }
                            >
                                "Đặt làm mặc định"
                            </button>
                        })}
                        {if is_default {
                            view! {
                                <button
                                    type="button"
                                    role="menuitem"
                                    class=ITEM
                                    disabled=true
                                    aria-disabled="true"
                                    title="Đặt khóa khác làm Mặc định trước"
                                >
                                    "Xóa khóa"
                                    <span class="block text-[0.6875rem] font-normal">"Đặt khóa khác làm Mặc định trước"</span>
                                </button>
                            }
                            .into_any()
                        } else {
                            view! {
                                <button
                                    type="button"
                                    role="menuitem"
                                    class=format!("{ITEM} !text-[#b42318]")
                                    on:click=move |_| {
                                        open.set(false);
                                        on_delete.run(DeleteTarget { item: item_delete.clone(), default_key: default_key.clone() });
                                    }
                                >
                                    "Xóa khóa"
                                </button>
                            }
                            .into_any()
                        }}
                    </div>
                }
            })}
        </div>
    }
}
