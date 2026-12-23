//! Filter block of the equipment list: Nhóm thiết bị, Loại, Vị trí, Tần suất (+ "Xóa bộ lọc" on desktop).
//! Changing a box rewrites the URL and goes back to page 1.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::{cleared, go_to, EquipmentQueryHandle};
use crate::api::equipment::{EquipmentFilter, FilterOptions};
use crate::components::ui::{FilterBox, FilterBoxPlaceholder};

const BLOCK_CLASS: &str = "col-span-2 grid grid-cols-2 gap-1.5 md:order-2 md:col-auto md:flex md:min-w-0 md:flex-auto md:flex-wrap md:items-center md:gap-x-3 md:gap-y-2";

/// "Xóa bộ lọc" link-button. `phone` = the 36px 13px variant that sits next to Export; otherwise the desktop one.
#[component]
pub fn XoaBoLoc(on_click: Callback<()>, #[prop(optional)] phone: bool) -> impl IntoView {
    let class = if phone {
        "h-9 whitespace-nowrap bg-transparent px-1 text-[0.8125rem] text-ui-ink-3 underline"
    } else {
        "hidden h-[2.125rem] whitespace-nowrap bg-transparent px-3 text-sm text-ui-ink-3 underline md:block"
    };
    view! {
        <button type="button" class=class on:click=move |_| on_click.run(())>
            "Xóa bộ lọc"
        </button>
    }
}

/// Same size as the real block while the options load.
#[component]
pub fn BoLocPlaceholder() -> impl IntoView {
    view! {
        <div class=BLOCK_CLASS>
            <FilterBoxPlaceholder label="Nhóm thiết bị" all_label="Tất cả nhóm" />
            <FilterBoxPlaceholder label="Loại" all_label="Tất cả loại" />
            <FilterBoxPlaceholder label="Vị trí" all_label="Tất cả vị trí" />
            <FilterBoxPlaceholder label="Tần suất" all_label="Tất cả tần suất" />
        </div>
    }
}

/// `options` = the page's `facets` (values that still have rows given the other boxes), not the full lists.
#[component]
pub(crate) fn BoLoc(options: FilterOptions, q: EquipmentQueryHandle) -> impl IntoView {
    let navigate = use_navigate();
    // Each box rewrites one field of the current URL filter and goes back to page 1.
    let change = |set: fn(&mut EquipmentFilter, String)| {
        let navigate = navigate.clone();
        Callback::new(move |v: String| {
            let mut f = q.get_untracked();
            set(&mut f, v);
            f.page = 1;
            go_to(&navigate, &f);
        })
    };
    let clear = {
        let navigate = navigate.clone();
        Callback::new(move |_: ()| go_to(&navigate, &cleared(&q.get_untracked())))
    };
    view! {
        <div class=BLOCK_CLASS>
            <FilterBox
                label="Nhóm thiết bị"
                all_label="Tất cả nhóm"
                value=Signal::derive(move || q.get().group)
                options=options.groups
                on_change=change(|f, v| f.group = v)
            />
            <FilterBox
                label="Loại"
                all_label="Tất cả loại"
                value=Signal::derive(move || q.get().type_label)
                options=options.types
                on_change=change(|f, v| f.type_label = v)
            />
            <FilterBox
                label="Vị trí"
                all_label="Tất cả vị trí"
                value=Signal::derive(move || q.get().location)
                options=options.locations
                on_change=change(|f, v| f.location = v)
            />
            <FilterBox
                label="Tần suất"
                all_label="Tất cả tần suất"
                value=Signal::derive(move || q.get().frequency)
                options=options.frequencies
                on_change=change(|f, v| f.frequency = v)
            />
            <XoaBoLoc on_click=clear />
        </div>
    }
}
