//! Year box of the Maintenance pages whose filters live on the URL (annual plan, maintenance history). The year lives on
//! the URL (`nam`); changing it goes back to page 1.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::ui::period::year_options;
use super::{go_to, PlanQueryHandle};

const LABEL_CLASS: &str = "flex items-center gap-1.5 text-[0.8125rem] text-ui-ink-3";
const SELECT_CLASS: &str = "h-[2.375rem] min-w-[5.25rem] rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink md:h-10 md:min-w-24";

/// Same size as the real box while the year list loads.
#[component]
pub fn ChonNamPlaceholder() -> impl IntoView {
    view! {
        <label class=LABEL_CLASS>
            <span class="hidden md:inline">"Năm"</span>
            <select class=SELECT_CLASS aria-label="Năm" disabled=true>
                <option>"…"</option>
            </select>
        </label>
    }
}

/// `years` = the choices (earliest year with data .. next year); a year on the URL outside them is added so the box
/// still shows it. `today_year` (server clock) is the value when the URL has no `nam`. `path` = the page's route.
#[component]
pub fn ChonNam(years: Vec<i32>, today_year: i32, q: PlanQueryHandle, path: &'static str) -> impl IntoView {
    let navigate = use_navigate();
    let value = move || q.get().nam.unwrap_or(today_year);
    let options = year_options(&years, q.get_untracked().nam.unwrap_or(today_year))
        .into_iter()
        .map(|y| view! { <option value=y.to_string() selected=move || value() == y>{y.to_string()}</option> })
        .collect_view();
    view! {
        <label class=LABEL_CLASS>
            <span class="hidden md:inline">"Năm"</span>
            <select
                class=SELECT_CLASS
                aria-label="Năm"
                prop:value=move || value().to_string()
                on:change=move |ev| {
                    if let Ok(year) = event_target_value(&ev).parse::<i32>() {
                        let mut f = q.get_untracked();
                        f.nam = Some(year);
                        f.page = 1;
                        go_to(&navigate, path, &f);
                    }
                }
            >
                {options}
            </select>
        </label>
    }
}
