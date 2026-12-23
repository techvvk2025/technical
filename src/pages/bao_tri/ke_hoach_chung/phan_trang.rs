//! Page buttons under a plan table or card list (nothing at all when there is no row: spec I4, Tuấn msg 20922): "Hiển thị a–b trên N <unit> · Trước · Trang x / y · Sau" on desktop,
//! "a–b / N · Trước · Sau" on phones. A click rewrites the URL (`trang`).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::{go_to, PlanQueryHandle};
use crate::components::format::fmt_int;

fn button_class(enabled: bool) -> &'static str {
    if enabled {
        "h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-3 font-semibold text-ui-accent md:h-9 md:px-3.5"
    } else {
        "h-10 rounded-lg border border-ui-line bg-ui-chip-soft px-3 text-[#8a9098] md:h-9 md:px-3.5"
    }
}

/// `total` = rows after the filters (devices; `unit` names them), `page` = page already clamped by the server.
#[component]
pub fn PhanTrang(
    total: i64,
    page: i64,
    page_size: i64,
    q: PlanQueryHandle,
    path: &'static str,
    #[prop(default = "thiết bị")] unit: &'static str,
) -> impl IntoView {
    if total <= 0 {
        return ().into_any();
    }
    let navigate = use_navigate();
    let pages = ((total + page_size - 1) / page_size).max(1);
    let first = if total == 0 { 0 } else { (page - 1) * page_size + 1 };
    let last = if total == 0 { 0 } else { (page * page_size).min(total) };
    let (at_first, at_last) = (page <= 1, page >= pages);
    let go = move |target: i64| {
        let mut f = q.get_untracked();
        f.page = target.max(1);
        go_to(&navigate, path, &f);
    };
    let go_prev = go.clone();
    view! {
        <nav
            class="flex items-center justify-between gap-3 text-[0.8125rem] text-ui-ink-3 md:border-t md:border-ui-line-soft md:px-4 md:py-3 md:text-sm"
            aria-label="Phân trang"
        >
            <span class="md:hidden">{format!("{first}–{last} / {}", fmt_int(total))}</span>
            <span class="hidden md:inline">{format!("Hiển thị {first}–{last} trên {} {unit}", fmt_int(total))}</span>
            <span class="flex items-center gap-1.5 md:gap-2">
                <button type="button" class=button_class(!at_first) disabled=at_first on:click=move |_| go_prev(page - 1)>
                    "Trước"
                </button>
                <span class="hidden md:inline">{format!("Trang {page} / {pages}")}</span>
                <button type="button" class=button_class(!at_last) disabled=at_last on:click=move |_| go(page + 1)>
                    "Sau"
                </button>
            </span>
        </nav>
    }
    .into_any()
}
