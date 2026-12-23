//! "‹ Tháng M/YYYY ›" of the monthly page. Year and month live on the URL (`nam`, `ky=tM`); both arrows write both keys
//! (also when they equal today) so the URL is explicit, keep Loại / Nhóm / the status pill / the view mode, and go back
//! to page 1.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::PATH;
use crate::pages::bao_tri::ke_hoach_chung::{go_to, PlanQueryHandle};

const GROUP_CLASS: &str = "inline-flex flex-1 items-center justify-between gap-0.5 rounded-[10px] border border-ui-line-strong bg-ui-surface p-0.5 md:flex-none md:justify-start";
const ARROW_CLASS: &str = "flex h-[2.375rem] w-[2.125rem] items-center justify-center rounded-lg bg-transparent text-xl text-ui-accent disabled:opacity-30 md:h-[2.125rem] md:text-lg";
const LABEL_CLASS: &str = "min-w-[6.875rem] text-center text-sm font-semibold text-ui-ink";

/// Same size as the real group while the year list loads.
#[component]
pub fn ChonThangPlaceholder() -> impl IntoView {
    view! {
        <div class=GROUP_CLASS role="group" aria-label="Chọn tháng">
            <button type="button" class=ARROW_CLASS aria-label="Tháng trước" disabled=true>"‹"</button>
            <span class=LABEL_CLASS>"…"</span>
            <button type="button" class=ARROW_CLASS aria-label="Tháng sau" disabled=true>"›"</button>
        </div>
    }
}

/// `years` = the year list (the arrows stop at month 1 of its first year and month 12 of its last year);
/// `today_year` / `today_month` (server clock) are the values when the URL has none.
#[component]
pub fn ChonThang(years: Vec<i32>, today_year: i32, today_month: u32, q: PlanQueryHandle) -> impl IntoView {
    let navigate = use_navigate();
    let (min_year, max_year) = (years.first().copied().unwrap_or(today_year), years.last().copied().unwrap_or(today_year));
    let year = move || q.get().nam.unwrap_or(today_year);
    let month = move || q.get().thang.unwrap_or(today_month);
    let at_start = move || year() <= min_year && month() <= 1;
    let at_end = move || year() >= max_year && month() >= 12;
    let step = move |delta: i32| {
        let f = q.get_untracked();
        let (y, m) = (f.nam.unwrap_or(today_year), f.thang.unwrap_or(today_month));
        let total = y * 12 + (m as i32 - 1) + delta;
        let (ny, nm) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        if ny < min_year || ny > max_year {
            return;
        }
        go_to(&navigate, PATH, &crate::api::plan::PlanQuery { nam: Some(ny), thang: Some(nm), page: 1, ..f });
    };
    let go_prev = step.clone();
    view! {
        <div class=GROUP_CLASS role="group" aria-label="Chọn tháng">
            <button type="button" class=ARROW_CLASS aria-label="Tháng trước" disabled=at_start on:click=move |_| go_prev(-1)>
                "‹"
            </button>
            <span class=LABEL_CLASS>{move || format!("Tháng {}/{}", month(), year())}</span>
            <button type="button" class=ARROW_CLASS aria-label="Tháng sau" disabled=at_end on:click=move |_| step(1)>
                "›"
            </button>
        </div>
    }
}
