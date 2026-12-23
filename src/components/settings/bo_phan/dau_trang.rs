//! Page header of the Bộ phận tab: title, search box, "+ Thêm bộ phận". Reads no Resource.
//! Desktop: one wrapping row. Phone: [title | button] on the first row, the search box full width below.

use leptos::prelude::*;

#[component]
pub(super) fn DauTrangBoPhan(text: RwSignal<String>, on_create: Callback<()>) -> impl IntoView {
    view! {
        <header class="mb-2 grid grid-cols-[1fr_auto] items-center gap-x-3 gap-y-2 md:flex md:flex-wrap md:gap-2.5">
            <h1 class="m-0 text-xl font-bold md:text-[1.75rem]">"Bộ phận"</h1>
            <input
                type="search"
                placeholder="Tìm bộ phận…"
                aria-label="Tìm bộ phận"
                class="order-3 col-span-2 h-[2.375rem] w-full min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink md:order-2 md:ml-auto md:h-10 md:w-[12.5rem] md:px-3"
                prop:value=move || text.get()
                on:input=move |ev| text.set(event_target_value(&ev))
            />
            <button
                type="button"
                class="order-2 min-h-[2.375rem] whitespace-nowrap rounded-lg bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface md:order-3 md:min-h-10 md:rounded-[10px] md:px-4 md:text-sm"
                on:click=move |_| on_create.run(())
            >
                "+ Thêm bộ phận"
            </button>
        </header>
    }
}
