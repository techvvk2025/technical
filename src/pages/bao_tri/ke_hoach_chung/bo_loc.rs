//! Filter block of the plan pages: Loại, Nhóm thiết bị, "Xóa bộ lọc". Changing a box rewrites the URL and goes back to
//! page 1; "Xóa bộ lọc" drops Loại, Nhóm, the status pill and the page but keeps the year/month and the view mode.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::{go_to, PlanQueryHandle};
use crate::api::plan::PlanQuery;
use crate::components::ui::{FilterBox, FilterBoxPlaceholder};

// Phone: grid [Loại | Nhóm | Xóa bộ lọc] with 38px boxes. Desktop: one flexible wrapping row.
const BLOCK_CLASS: &str = "order-4 col-span-2 grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-center gap-1.5 md:order-2 md:col-auto md:flex md:min-w-0 md:flex-auto md:flex-wrap md:gap-x-3 md:gap-y-2";
const CLEAR_CLASS: &str = "h-9 whitespace-nowrap bg-transparent px-1 text-[0.8125rem] text-ui-ink-3 underline md:h-[2.125rem] md:px-3 md:text-sm";

/// Same size as the real block while the options load.
#[component]
pub fn BoLocPlaceholder() -> impl IntoView {
    view! {
        <div class=BLOCK_CLASS>
            <FilterBoxPlaceholder label="Loại" all_label="Tất cả loại" />
            <FilterBoxPlaceholder label="Nhóm thiết bị" all_label="Tất cả nhóm" />
            <button type="button" class=CLEAR_CLASS disabled=true>
                "Xóa bộ lọc"
            </button>
        </div>
    }
}

/// `path` is the page the URL belongs to (`/maintenance/annual` or `/maintenance/monthly`).
#[component]
pub fn BoLocKeHoach(
    types: Vec<String>,
    groups: Vec<String>,
    q: PlanQueryHandle,
    path: &'static str,
) -> impl IntoView {
    let navigate = use_navigate();
    // Each box rewrites one field of the current URL query and goes back to page 1.
    let change = |set: fn(&mut PlanQuery, String)| {
        let navigate = navigate.clone();
        Callback::new(move |v: String| {
            let mut f = q.get_untracked();
            set(&mut f, v);
            f.page = 1;
            go_to(&navigate, path, &f);
        })
    };
    let clear = {
        let navigate = navigate.clone();
        move |_| go_to(&navigate, path, &q.get_untracked().cleared())
    };
    view! {
        <div class=BLOCK_CLASS>
            <FilterBox
                label="Loại"
                all_label="Tất cả loại"
                value=Signal::derive(move || q.get().type_label)
                options=types
                on_change=change(|f, v| f.type_label = v)
            />
            <FilterBox
                label="Nhóm thiết bị"
                all_label="Tất cả nhóm"
                value=Signal::derive(move || q.get().group)
                options=groups
                on_change=change(|f, v| f.group = v)
            />
            <button type="button" class=CLEAR_CLASS on:click=clear>
                "Xóa bộ lọc"
            </button>
        </div>
    }
}
