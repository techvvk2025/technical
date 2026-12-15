//! Dialog frame in the light style of the spec: dim backdrop, white card, header with title and a close button.
//! Pure display: the page decides when to build it (`{move || open.get().then(|| view! { <Dialog ..> })}`), so every
//! opening is a fresh form. It reads no Resource.

use leptos::prelude::*;

/// `narrow` = 440px wide (confirmation boxes); default 560px (forms). The body is `children` and pads itself.
#[component]
pub fn Dialog(
    #[prop(into)] title: String,
    on_close: Callback<()>,
    #[prop(optional)] narrow: bool,
    children: Children,
) -> impl IntoView {
    let width = if narrow { "max-w-[440px]" } else { "max-w-[560px]" };
    let aria_title = title.clone();
    view! {
        <div class="fixed inset-0 z-[60] flex items-center justify-center bg-[rgba(22,32,42,0.45)] p-4 md:p-6">
            // Backdrop: click to close
            <div class="absolute inset-0" on:click=move |_| on_close.run(())></div>
            <div
                class=format!(
                    "relative max-h-[calc(100dvh-2rem)] w-full {width} overflow-y-auto rounded-[14px] bg-ui-surface text-ui-ink shadow-[0_20px_50px_rgba(0,0,0,0.2)]"
                )
                role="dialog"
                aria-modal="true"
                aria-label=aria_title
            >
                <div class="flex items-center justify-between gap-3 border-b border-ui-line-soft px-5 py-4">
                    <h2 class="m-0 text-lg font-bold leading-snug">{title}</h2>
                    <button
                        type="button"
                        aria-label="Đóng"
                        class="flex size-9 shrink-0 items-center justify-center rounded-lg text-xl leading-none text-ui-ink-3 hover:bg-ui-chip-soft"
                        on:click=move |_| on_close.run(())
                    >
                        "×"
                    </button>
                </div>
                {children()}
            </div>
        </div>
    }
}
