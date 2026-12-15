//! Card frame shared by the home page and the overview pages: name, scope (top right), 3 numbers, one note line.
//! Pure display (props + children, no Resource): a page card wraps its own `<Suspense>`.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::format::fmt_int;

const FRAME_CLASS: &str = "flex flex-col gap-3 rounded-xl border border-ui-line bg-ui-surface p-4 text-ui-ink md:gap-4 md:p-5";
const LINK_CLASS: &str = "no-underline hover:border-ui-accent focus-visible:outline-2 focus-visible:outline-ui-accent";

/// The frame. With `href` the whole card is a link (no "Xem tổng quan ›" text).
#[component]
pub fn CardFrame(
    #[prop(into)] title: String,
    #[prop(into)] scope: Signal<String>,
    #[prop(optional, into)] href: Option<String>,
    children: Children,
) -> impl IntoView {
    let head = view! {
        <div class="flex items-baseline justify-between gap-2">
            <h2 class="m-0 text-base font-bold">{title}</h2>
            // `scope` may come from a Resource: read it inside Suspense (hydrate rule), same size while loading
            <Suspense fallback=|| view! { <span class="text-xs text-ui-muted">"\u{a0}"</span> }>
                <span class="text-xs text-ui-muted">{move || scope.get()}</span>
            </Suspense>
        </div>
    };
    match href {
        Some(href) => view! {
            <A href=href attr:class=format!("{FRAME_CLASS} {LINK_CLASS}")>
                {head}
                {children()}
            </A>
        }
        .into_any(),
        None => view! {
            <section class=FRAME_CLASS>
                {head}
                {children()}
            </section>
        }
        .into_any(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardStat {
    pub label: String,
    pub value: i64,
    /// Warning number (for example "Trễ hạn"), drawn in the danger colour.
    pub warn: bool,
}

/// Three numbers side by side.
#[component]
pub fn CardStats(stats: Vec<CardStat>) -> impl IntoView {
    view! {
        // Columns grow only when a number is wider than its third (for example 1.500 in a 220px card).
        <div class="grid grid-cols-[repeat(3,minmax(min-content,1fr))] gap-2 md:gap-2.5">
            {stats
                .into_iter()
                .map(|s| {
                    let number = if s.warn {
                        "text-2xl font-bold leading-[1.1] text-ui-danger md:text-[28px]"
                    } else {
                        "text-2xl font-bold leading-[1.1] md:text-[28px]"
                    };
                    view! {
                        <div>
                            <div class=number>{fmt_int(s.value)}</div>
                            <div class="text-xs text-ui-muted">{s.label}</div>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Grey note line under the numbers.
#[component]
pub fn CardNote(children: Children) -> impl IntoView {
    view! { <div class="rounded-lg bg-ui-chip-soft px-2.5 py-[7px] text-xs text-ui-ink-3 md:py-2">{children()}</div> }
}

/// Progress: a bar with "done / total" on desktop; a note line "label done / total unit" on phones.
#[component]
pub fn CardProgress(#[prop(into)] label: String, #[prop(into)] unit: String, done: i64, total: i64) -> impl IntoView {
    let percent = if total <= 0 { 0 } else { (done * 100 / total).clamp(0, 100) };
    let phone = format!("{label} {} / {} {unit}", fmt_int(done), fmt_int(total));
    let desktop_label = format!("{label} ({unit})");
    let desktop_count = format!("{} / {}", fmt_int(done), fmt_int(total));
    view! {
        <div class="hidden flex-col gap-1.5 md:flex">
            <div class="flex justify-between text-xs text-ui-ink-3">
                <span>{desktop_label}</span>
                <span>{desktop_count}</span>
            </div>
            <div class="h-2 overflow-hidden rounded bg-ui-line-soft">
                <div class="h-full bg-ui-accent-2" style=format!("width: {percent}%")></div>
            </div>
        </div>
        <div class="rounded-lg bg-ui-chip-soft px-2.5 py-[7px] text-xs text-ui-ink-3 md:hidden">{phone}</div>
    }
}

/// Placeholder with the same height as 3 numbers + a note, so the card does not jump when data arrives.
#[component]
pub fn CardLoading() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 md:gap-4" aria-busy="true">
            <div class="grid grid-cols-3 gap-2 md:gap-2.5">
                {(0..3)
                    .map(|_| view! { <div class="h-[52px] rounded bg-ui-line-soft md:h-[58px]"></div> })
                    .collect_view()}
            </div>
            <div class="h-8 rounded-lg bg-ui-line-soft"></div>
        </div>
    }
}

/// The card could not load its numbers (name and scope stay visible).
#[component]
pub fn CardError() -> impl IntoView {
    view! { <p class="text-sm text-ui-muted">"Không tải được"</p> }
}
