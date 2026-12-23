//! Filter block of the repair history page: Loại, Nhóm thiết bị, Tháng (+ Năm on phones, "Xóa bộ lọc" on desktop).
//! Changing a box rewrites the URL and goes back to page 1. Desktop: one flexible wrapping row. Phone: 2x2 grid
//! [Loại | Nhóm] / [Tháng | Năm] with 38px boxes and no label text (the first option says what it is).

// `cleared`, `month_value` and `parse_month` are copies of the ones in `lich_su/bo_loc.rs` (private module of a page that
// other tasks are editing); the tests below keep them equal in behaviour.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::{page_query, PATH};
use crate::api::plan::{HistoryFacets, PlanQuery};
use crate::components::ui::filter_box::{LABEL_CLASS, SELECT_CLASS};
use crate::components::ui::{FilterBox, FilterBoxPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::chon_nam::{ChonNam, ChonNamPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::{go_to, PlanQueryHandle};

const BLOCK_CLASS: &str = "col-span-2 grid grid-cols-2 gap-1.5 md:order-2 md:col-auto md:flex md:min-w-0 md:flex-auto md:flex-wrap md:items-center md:gap-x-3 md:gap-y-2";
const CLEAR_CLASS: &str = "hidden h-[2.125rem] whitespace-nowrap bg-transparent px-3 text-sm text-ui-ink-3 underline md:block";
/// Phone only: the year box fills its grid cell.
const PHONE_YEAR_CLASS: &str = "md:hidden [&_label]:w-full [&_select]:w-full";

/// "Xóa bộ lọc": Loại, Nhóm, Tháng and the page go away; the year stays (D3).
pub(super) fn cleared(q: &PlanQuery) -> PlanQuery {
    PlanQuery { nam: q.nam, ..PlanQuery::default() }
}

/// `t1`..`t12` <-> month number for the month box ("" = whole year).
fn month_value(q: &PlanQuery) -> String {
    q.thang.map(|m| format!("t{m}")).unwrap_or_default()
}

fn parse_month(v: &str) -> Option<u32> {
    v.strip_prefix('t').and_then(|n| n.parse::<u32>().ok()).filter(|m| (1..=12).contains(m))
}

/// Same size as the real block while the options load.
#[component]
pub fn BoLocSuaChuaPlaceholder() -> impl IntoView {
    view! {
        <div class=BLOCK_CLASS>
            <FilterBoxPlaceholder label="Loại" all_label="Tất cả loại" />
            <FilterBoxPlaceholder label="Nhóm thiết bị" all_label="Tất cả nhóm" />
            <label class=LABEL_CLASS>
                <span class="hidden md:inline">"Tháng"</span>
                <select class=SELECT_CLASS aria-label="Tháng" disabled=true>
                    <option value="">"Cả năm"</option>
                </select>
            </label>
            <div class=PHONE_YEAR_CLASS>
                <ChonNamPlaceholder />
            </div>
            <button type="button" class=CLEAR_CLASS disabled=true>
                "Xóa bộ lọc"
            </button>
        </div>
    }
}

#[component]
pub fn BoLocSuaChua(
    /// Values that still have rows given the other boxes (the page's `facets`).
    facets: HistoryFacets,
    years: Vec<i32>,
    today_year: i32,
    q: PlanQueryHandle,
) -> impl IntoView {
    let navigate = use_navigate();
    // Each box rewrites one field of the current URL query and goes back to page 1.
    let change = |set: fn(&mut PlanQuery, String)| {
        let navigate = navigate.clone();
        Callback::new(move |v: String| {
            let mut f = page_query(q.get_untracked());
            set(&mut f, v);
            f.page = 1;
            go_to(&navigate, PATH, &f);
        })
    };
    let clear = {
        let navigate = navigate.clone();
        move |_| go_to(&navigate, PATH, &cleared(&q.get_untracked()))
    };
    let HistoryFacets { groups, types, mut months } = facets;
    // The chosen month stays in the list even when a shared link leaves it without rows (same as `FilterBox`)
    if let Some(m) = q.get_untracked().thang.filter(|m| !months.contains(m)) {
        months.push(m);
        months.sort_unstable();
    }
    let month_options = std::iter::once(("".to_string(), "Cả năm".to_string()))
        .chain(months.into_iter().map(|m| (format!("t{m}"), format!("Tháng {m}"))))
        .map(|(value, label)| {
            let selected_value = value.clone();
            view! { <option value=value selected=move || month_value(&q.get()) == selected_value>{label}</option> }
        })
        .collect_view();
    let on_month = change(|f, v| f.thang = parse_month(&v));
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
            <label class=LABEL_CLASS>
                <span class="hidden md:inline">"Tháng"</span>
                <select
                    class=SELECT_CLASS
                    aria-label="Tháng"
                    prop:value=move || month_value(&q.get())
                    on:change=move |ev| on_month.run(event_target_value(&ev))
                >
                    {month_options}
                </select>
            </label>
            <div class=PHONE_YEAR_CLASS>
                <ChonNam years=years today_year=today_year q=q path=PATH />
            </div>
            <button type="button" class=CLEAR_CLASS on:click=clear>
                "Xóa bộ lọc"
            </button>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_keeps_only_the_year() {
        let q = PlanQuery { nam: Some(2025), thang: Some(11), type_label: "LOA FULL".into(), group: "ÂM THANH".into(), page: 3, ..Default::default() };
        assert_eq!(cleared(&q), PlanQuery { nam: Some(2025), ..Default::default() });
        assert_eq!(cleared(&PlanQuery::default()), PlanQuery::default());
    }

    #[test]
    fn month_value_round_trip() {
        assert_eq!(month_value(&PlanQuery::default()), "");
        assert_eq!(month_value(&PlanQuery { thang: Some(11), ..Default::default() }), "t11");
        assert_eq!(parse_month("t11"), Some(11));
        assert_eq!(parse_month(""), None);
        assert_eq!(parse_month("t13"), None);
        assert_eq!(parse_month("11"), None);
    }
}
