//! The 4 or 5 status pills of the plan pages with their numbers. A click rewrites the URL (`trang_thai`) and goes back to
//! page 1. A plain component: the numbers come from the loaded page.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::{go_to, PlanQueryHandle};
use crate::api::plan::{PlanCounts, PlanStatus};
use crate::components::format::fmt_int;

const PILL: &str = "h-8 shrink-0 whitespace-nowrap rounded-full border px-2.5 text-[0.8125rem] md:px-3.5";
const PILL_ON: &str = "border-ui-accent-2 bg-ui-accent-2 font-semibold text-ui-surface";
const PILL_OFF: &str = "border-ui-line-strong bg-ui-surface text-ui-ink-2";

/// Same height as the pills while the first page loads.
#[component]
pub fn NutTrangThaiPlaceholder() -> impl IntoView {
    view! { <div class="h-8 md:h-[3.375rem] md:rounded-xl md:border md:border-ui-line md:bg-ui-surface" aria-hidden="true"></div> }
}

/// `path` is the page the URL belongs to (`/maintenance/annual` or `/maintenance/monthly`).
#[component]
pub fn NutTrangThai(
    counts: PlanCounts,
    active: PlanStatus,
    q: PlanQueryHandle,
    path: &'static str,
    /// Show the "Sắp đến hạn" pill (annual page only).
    #[prop(optional)]
    upcoming: bool,
) -> impl IntoView {
    let navigate = use_navigate();
    let mut list = vec![
        (PlanStatus::All, format!("Tổng thiết bị trong bộ lọc ({})", fmt_int(counts.devices))),
        (PlanStatus::Plan, format!("Tổng kế hoạch ({})", fmt_int(counts.plan))),
    ];
    if upcoming {
        list.push((PlanStatus::Upcoming, format!("Sắp đến hạn ({})", fmt_int(counts.upcoming))));
    }
    list.push((PlanStatus::Overdue, format!("Trễ hạn ({})", fmt_int(counts.overdue))));
    list.push((PlanStatus::Done, format!("Hoàn thành ({})", fmt_int(counts.done))));
    let pills = list
    .into_iter()
    .map(|(status, label)| {
        let on = status == active;
        let navigate = navigate.clone();
        view! {
            <button
                type="button"
                class=format!("{PILL} {}", if on { PILL_ON } else { PILL_OFF })
                aria-pressed=on.to_string()
                on:click=move |_| {
                    let mut f = q.get_untracked();
                    f.status = status;
                    f.page = 1;
                    go_to(&navigate, path, &f);
                }
            >
                {label}
            </button>
        }
    })
    .collect_view();
    view! {
        <div
            class="flex gap-1.5 overflow-x-auto md:flex-wrap md:gap-2 md:overflow-visible md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-3 md:py-2.5"
            role="group"
            aria-label="Lọc theo trạng thái"
        >
            {pills}
        </div>
    }
}
