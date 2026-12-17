//! Đầu trang + bộ lọc của tab Nhật ký thay đổi.

use leptos::html;
use leptos::prelude::*;
use crate::api::settings::{action_label, AuditFilter, AssigneeOption, AUDIT_ACTIONS, AUDIT_ENTITY_FILTERS};
use crate::components::ui::date_input::DateInput;

const SELECT_CLASS: &str = "min-h-10 w-full min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink md:w-auto";
const CLEAR_CLASS: &str = "h-10 whitespace-nowrap bg-transparent px-3 text-sm text-ui-ink-3 underline";

/// Title row (title, search box, clear button) and the filter row. Filters live in `filter` (not in the URL).
#[component]
pub(super) fn BoLocNhatKy(
    filter: RwSignal<AuditFilter>,
    actors: Resource<Result<Vec<AssigneeOption>, ServerFnError>>,
) -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let from = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());

    // Browser only: push a changed date into the filter and go back to page 1.
    Effect::new(move |_| {
        let (a, b) = (from.get(), to.get());
        filter.update(|f| {
            if f.from != a || f.to != b {
                f.from = a;
                f.to = b;
                f.page = 1;
            }
        });
    });

    // `selected` on <option> does not move a <select> the user already changed by hand, so mirror the filter
    // into each select's value (browser only; the Effect reruns when the select node appears).
    let user_ref = NodeRef::<html::Select>::new();
    let entity_ref = NodeRef::<html::Select>::new();
    let action_ref = NodeRef::<html::Select>::new();
    Effect::new(move |_| {
        let v = filter.with(|f| f.user_id.clone());
        if let Some(el) = user_ref.get() {
            el.set_value(&v);
        }
    });
    Effect::new(move |_| {
        let v = filter.with(|f| f.entity.clone());
        if let Some(el) = entity_ref.get() {
            el.set_value(&v);
        }
    });
    Effect::new(move |_| {
        let v = filter.with(|f| f.action.clone());
        if let Some(el) = action_ref.get() {
            el.set_value(&v);
        }
    });

    let on_search = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = draft.get_untracked();
        filter.update(|f| {
            f.search = text;
            f.page = 1;
        });
    };
    let clear = move |_| {
        draft.set(String::new());
        from.set(String::new());
        to.set(String::new());
        filter.set(AuditFilter::default());
    };

    let entity_options = AUDIT_ENTITY_FILTERS
        .iter()
        .map(|&(key, label)| {
            view! { <option value=key selected=move || filter.with(|f| f.entity == key)>{label}</option> }
        })
        .collect_view();
    let action_options = AUDIT_ACTIONS
        .iter()
        .map(|&a| {
            view! { <option value=a selected=move || filter.with(|f| f.action == a)>{action_label(a)}</option> }
        })
        .collect_view();

    view! {
        <div class="flex flex-wrap items-center justify-between gap-2.5">
            <h1 class="w-full text-xl font-bold text-ui-ink md:w-auto md:text-[28px]">"Nhật ký thay đổi"</h1>
            <div class="flex w-full flex-1 items-center justify-end gap-2 md:max-w-[520px]">
                <form class="flex-1" on:submit=on_search>
                    <input
                        type="search"
                        enterkeyhint="search"
                        aria-label="Tìm trong nội dung"
                        placeholder="Tìm trong nội dung (mã thiết bị, tên đăng nhập…)"
                        class="min-h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                </form>
                <button type="button" class=format!("hidden md:block {CLEAR_CLASS}") on:click=clear>
                    "Xóa bộ lọc"
                </button>
            </div>
        </div>
        <div class="grid grid-cols-2 gap-1.5 md:flex md:flex-wrap md:items-center md:gap-2">
            // The whole Resource-dependent <select> must live inside Transition so SSR and hydrate agree;
            // reading `actors` outside hung the server under concurrent SSR (TASK-110 QA-1-01).
            <Transition fallback=|| view! {
                <select class=SELECT_CLASS aria-label="Người thực hiện" disabled=true>
                    <option value="">"Tất cả người thực hiện"</option>
                </select>
            }>
                {move || actors.get().map(|r| {
                    // Load error: keep only "Tất cả" + "Hệ thống".
                    let list = r.unwrap_or_default();
                    let options = list
                        .into_iter()
                        .map(|a| {
                            let value = a.id.clone();
                            let current = a.id.clone();
                            view! {
                                <option value=value selected=move || filter.with(|f| f.user_id == current)>
                                    {a.label}
                                </option>
                            }
                        })
                        .collect_view();
                    view! {
                        <select
                            node_ref=user_ref
                            class=SELECT_CLASS
                            aria-label="Người thực hiện"
                            on:change=move |ev| filter.update(|f| {
                                f.user_id = event_target_value(&ev);
                                f.page = 1;
                            })
                        >
                            <option value="">"Tất cả người thực hiện"</option>
                            <option value="SYSTEM" selected=move || filter.with(|f| f.user_id == "SYSTEM")>
                                "Hệ thống / dòng lệnh"
                            </option>
                            {options}
                        </select>
                    }
                })}
            </Transition>
            <select
                node_ref=entity_ref
                class=SELECT_CLASS
                aria-label="Đối tượng"
                on:change=move |ev| filter.update(|f| {
                    f.entity = event_target_value(&ev);
                    f.page = 1;
                })
            >
                <option value="">"Tất cả đối tượng"</option>
                {entity_options}
            </select>
            <select
                node_ref=action_ref
                class=SELECT_CLASS
                aria-label="Hành động"
                on:change=move |ev| filter.update(|f| {
                    f.action = event_target_value(&ev);
                    f.page = 1;
                })
            >
                <option value="">"Tất cả hành động"</option>
                {action_options}
            </select>
            <button type="button" class=format!("md:hidden justify-self-start text-left {CLEAR_CLASS}") on:click=clear>
                "Xóa bộ lọc"
            </button>
            <span class="flex min-w-0 items-center gap-1 text-[13px] text-ui-ink-3">
                <span class="min-w-0 flex-1 md:w-[148px] md:flex-none"><DateInput value=from id="nk-tu" /></span>
                <span class="hidden md:inline">"–"</span>
            </span>
            <span class="min-w-0 md:w-[148px]"><DateInput value=to id="nk-den" /></span>
        </div>
    }
}
