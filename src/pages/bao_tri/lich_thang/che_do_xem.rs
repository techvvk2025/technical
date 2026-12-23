//! "Bảng | Lịch" switch of the monthly page. The mode lives on the URL (`xem=lich`); it only reads the URL (no Resource),
//! so it needs no Suspense.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::PATH;
use crate::pages::bao_tri::ke_hoach_chung::{go_to, PlanQueryHandle};

const BUTTON: &str = "h-[2.125rem] rounded-lg px-2.5 text-[0.8125rem] font-semibold md:h-8 md:px-3.5";
const ON: &str = "bg-ui-accent-2 text-ui-surface";
const OFF: &str = "bg-transparent text-ui-ink-2";

#[component]
pub fn CheDoXem(q: PlanQueryHandle) -> impl IntoView {
    let navigate = use_navigate();
    let button = |label: &'static str, calendar: bool| {
        let navigate = navigate.clone();
        view! {
            <button
                type="button"
                class=move || format!("{BUTTON} {}", if q.get().calendar == calendar { ON } else { OFF })
                aria-pressed=move || (q.get().calendar == calendar).to_string()
                on:click=move |_| {
                    let mut f = q.get_untracked();
                    f.calendar = calendar;
                    f.page = 1;
                    go_to(&navigate, PATH, &f);
                }
            >
                {label}
            </button>
        }
    };
    view! {
        <div class="inline-flex rounded-[10px] border border-ui-line-strong bg-ui-surface p-0.5" role="group" aria-label="Kiểu xem">
            {button("Bảng", false)}
            {button("Lịch", true)}
        </div>
    }
}
