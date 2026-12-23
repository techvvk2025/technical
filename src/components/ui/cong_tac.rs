use leptos::prelude::*;

/// Công tắc bật / tắt theo một signal.
#[component]
pub fn CongTac(#[prop(into)] on: Signal<bool>, #[prop(into)] busy: Signal<bool>, on_click: Callback<()>, #[prop(into)] label: String) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            aria-label=label
            aria-checked=move || on.get().to_string()
            class=move || format!("inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full border-0 px-[3px] disabled:opacity-60 {}", if on.get() { "justify-end bg-ui-accent-2" } else { "justify-start bg-ui-line-strong" })
            disabled=move || busy.get()
            on:click=move |_| on_click.run(())
        >
            <span class="size-[1.125rem] rounded-full bg-ui-surface"></span>
        </button>
    }
}
