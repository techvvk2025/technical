//! "⧉" button: copies the service account email to the clipboard (toast tells the result).

use leptos::prelude::*;

use crate::browser::copy_text;
use crate::components::toast::Toasts;

#[component]
pub(super) fn NutChep(
    email: String,
    /// Phone card: bigger button.
    #[prop(optional)]
    card: bool,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let class = if card {
        "min-h-9 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-2.5 text-[0.8125rem] text-ui-accent transition hover:bg-ui-chip-soft"
    } else {
        "min-h-[1.625rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-1.5 text-xs text-ui-accent transition hover:bg-ui-chip-soft"
    };
    view! {
        <button
            type="button"
            class=class
            aria-label="Chép email"
            title="Chép email"
            on:click=move |_| {
                copy_text(&email, move |ok| {
                    if ok {
                        toasts.push(true, "Đã chép email");
                    } else {
                        toasts.push(false, "Không chép được. Hãy chọn email rồi chép bằng tay.");
                    }
                });
            }
        >
            "⧉"
        </button>
    }
}
