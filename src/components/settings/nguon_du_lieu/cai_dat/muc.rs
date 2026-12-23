//! One lettered section of the Cài đặt tab (A–E): a framed box with a title, an optional count and action buttons, and
//! a Hiện ▾ / Ẩn ▴ button. The body is built only while the section is open. The page opens with every section closed
//! and does not remember the state. Reused by sections C, D, E (TASK-218, 221, 227).

use leptos::prelude::*;

#[component]
pub(in crate::components::settings::nguon_du_lieu) fn MucCaiDat(
    letter: &'static str,
    title: &'static str,
    /// Part of the title hidden on a phone, e.g. " (Service Account)".
    #[prop(optional)]
    extra: &'static str,
    /// Count next to the title. It reads a Resource, so the caller wraps it in its own `<Suspense>`.
    #[prop(optional)]
    count: Option<ViewFn>,
    open: RwSignal<bool>,
    /// Buttons next to the toggle, shown only while the section is open (as in the mockups).
    #[prop(optional)]
    actions: Option<ViewFn>,
    children: ChildrenFn,
) -> impl IntoView {
    let toggle_label = move || {
        let verb = if open.get() { "Ẩn" } else { "Hiện" };
        format!("{verb} mục {letter}")
    };
    view! {
        <section class="rounded-xl border border-ui-line bg-ui-surface" data-muc=letter>
            <div class="flex items-center justify-between gap-2 px-3 py-2 md:py-2.5">
                <h2 class="m-0 flex min-w-0 flex-wrap items-baseline gap-x-1.5 text-[0.9375rem] font-bold">
                    <span>{format!("{letter}. {title}")}<span class="hidden md:inline">{extra}</span></span>
                    {count.map(|c| c.run())}
                </h2>
                <span class="flex shrink-0 items-center gap-1.5">
                    {move || {
                        let a = actions.clone();
                        open.get().then(|| a.map(|a| a.run()))
                    }}
                    <button
                        type="button"
                        class="min-h-9 w-10 rounded-[10px] border border-ui-line-strong bg-ui-surface p-0 text-[0.8125rem] text-ui-ink transition hover:bg-ui-chip-soft md:min-h-[1.875rem] md:w-auto md:rounded-lg md:px-2.5 md:text-xs"
                        aria-expanded=move || open.get().to_string()
                        aria-label=toggle_label
                        on:click=move |_| open.update(|o| *o = !*o)
                    >
                        <span class="hidden md:inline">{move || if open.get() { "Ẩn " } else { "Hiện " }}</span>
                        {move || if open.get() { "▴" } else { "▾" }}
                    </button>
                </span>
            </div>
            {move || open.get().then(|| view! { <div class="border-t border-ui-line-soft px-3 pb-3 pt-2.5">{children()}</div> })}
        </section>
    }
}
