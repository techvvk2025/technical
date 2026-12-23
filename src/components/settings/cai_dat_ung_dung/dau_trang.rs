//! Page head: title "Cài đặt ứng dụng" and the "Xem thử như…" box (pick a person, the result frame opens below).

use leptos::prelude::*;

use crate::api::settings::{role_label, AccountItem};

#[component]
pub(super) fn DauTrang(accounts: Vec<AccountItem>, person: RwSignal<String>) -> impl IntoView {
    let options = accounts
        .iter()
        .filter(|a| a.is_active)
        .map(|a| {
            let id = a.id.clone();
            let sel = a.id.clone();
            view! {
                <option value=id selected=move || person.get() == sel>
                    {format!("{} ({}) · {}", a.full_name, a.username, role_label(&a.role))}
                </option>
            }
        })
        .collect_view();
    view! {
        <header class="dau-co-dinh flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
            <h1 class="m-0 whitespace-nowrap text-xl font-bold md:text-[1.75rem]">"Cài đặt ứng dụng"</h1>
            <select
                aria-label="Xem thử như"
                class="min-h-[2.375rem] w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink md:min-h-10 md:w-auto md:min-w-56"
                prop:value=move || person.get()
                on:change=move |ev| person.set(event_target_value(&ev))
            >
                <option value="" selected=move || person.get().is_empty()>"Xem thử như…"</option>
                {options}
            </select>
        </header>
    }
}
