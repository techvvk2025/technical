//! Overview block frame: white box, title (h2) on the left and a short scope text on the right. Pure display.

use leptos::prelude::*;

use super::card_frame::APP_STRIP;
use super::mau::mau_theo_ten;

/// `scope_phone` (optional) replaces `scope` on phones, for example "5 việc" instead of "5 việc · xếp theo số ngày trễ".
/// `scope` is a plain String (blocks are built after the data arrived, no Signal).
#[component]
pub fn SectionCard(
    #[prop(into)] title: String,
    #[prop(into)] scope: String,
    #[prop(optional, into)] scope_phone: Option<String>,
    /// Nút ở góc phải, sau `scope`
    #[prop(optional)] action: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let mau = mau_theo_ten(&title);
    let scope_view = match scope_phone {
        Some(phone) => view! {
            <span class="hidden md:inline">{scope}</span>
            <span class="md:hidden">{phone}</span>
        }
        .into_any(),
        None => view! { <span>{scope}</span> }.into_any(),
    };
    view! {
        <section class=format!("flex min-w-0 flex-col overflow-hidden rounded-xl border border-[var(--app,#e4e2dc)] bg-ui-surface {mau}")>
            <div class=format!("flex min-h-12 flex-wrap items-center justify-between gap-2 px-4 py-2 md:px-5 {APP_STRIP}")>
                <h2 class="m-0 text-base font-bold leading-[normal]">{title}</h2>
                <div class="ml-auto flex items-center gap-3">
                    <span class="text-right text-[0.8125rem] font-medium">{scope_view}</span>
                    {action}
                </div>
            </div>
            {children()}
        </section>
    }
}
