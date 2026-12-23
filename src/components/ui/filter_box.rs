//! Filter box of a list page: label on the left on desktop, no label on phones (the first option says what it is).
//! The chosen value comes from the caller (the URL), the options are plain values (build it after the data arrived,
//! inside the caller's `Suspense`).

use leptos::prelude::*;

/// Shared with pages that draw one more box of the same size (the month box of the history page).
pub const SELECT_CLASS: &str = "h-[2.375rem] w-full min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink md:h-[2.125rem] md:w-auto md:max-w-[16.25rem]";
pub const LABEL_CLASS: &str = "flex min-w-0 items-center gap-1.5 text-[0.8125rem] text-ui-ink-3 md:whitespace-nowrap";

/// First option `value=""` is `all_label`. A chosen value that is not in `options` (a link to a type that no longer
/// exists) is appended so the box still shows it.
#[component]
pub fn FilterBox(
    label: &'static str,
    all_label: &'static str,
    #[prop(into)] value: Signal<String>,
    options: Vec<String>,
    on_change: Callback<String>,
) -> impl IntoView {
    let mut options = options;
    let current = value.get_untracked();
    if !current.is_empty() && !options.contains(&current) {
        options.push(current);
    }
    let option_views = options
        .into_iter()
        .map(|o| {
            let text = o.clone();
            let selected_value = o.clone();
            view! { <option value=o selected=move || value.get() == selected_value>{text}</option> }
        })
        .collect_view();
    view! {
        <label class=LABEL_CLASS>
            <span class="hidden md:inline">{label}</span>
            <select
                class=SELECT_CLASS
                aria-label=label
                prop:value=move || value.get()
                on:change=move |ev| on_change.run(event_target_value(&ev))
            >
                <option value="" selected=move || value.get().is_empty()>{all_label}</option>
                {option_views}
            </select>
        </label>
    }
}

/// Same size as `FilterBox` while the options load, so the header does not jump.
#[component]
pub fn FilterBoxPlaceholder(label: &'static str, all_label: &'static str) -> impl IntoView {
    view! {
        <label class=LABEL_CLASS>
            <span class="hidden md:inline">{label}</span>
            <select class=SELECT_CLASS aria-label=label disabled=true>
                <option value="">{all_label}</option>
            </select>
        </label>
    }
}
