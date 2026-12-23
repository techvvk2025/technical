//! Phone card of one repair history row (`MLichSuaChua`): date / ID + name + type chip / "Nhóm · Vị trí" / condition /
//! cause / solution / condition after / "Bắt đầu · Xong · Người nhập". A plain component.

use leptos::prelude::*;

use super::bang::{source_note, DELETE_CARD, SOURCE_NOTE, UNKNOWN_TITLE};
use crate::api::repair_history::RepairHistoryItem;

const CHIP_CARD: &str = "inline-block max-w-[10rem] truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px align-middle text-[0.6875rem] text-ui-ink-2";
const LINE: &str = "m-0 line-clamp-2 text-[0.8125rem] text-ui-ink-2 [overflow-wrap:anywhere]";

/// "dd/mm/yyyy" -> "dd/mm" (the phone card shows short dates); anything shorter stays as is.
pub(super) fn short_date(d: &str) -> String {
    d.get(..5).unwrap_or(d).to_string()
}

/// Third line: "Nhóm · Vị trí" (a missing part is left out).
pub(super) fn group_location(item: &RepairHistoryItem) -> String {
    [item.group_name.trim(), item.location.trim()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ")
}

/// Last line: "Bắt đầu: dd/mm · Xong: dd/mm · Người nhập" (a missing part is left out).
pub(super) fn footer(item: &RepairHistoryItem) -> String {
    let mut parts = Vec::new();
    if !item.started_on.is_empty() {
        parts.push(format!("Bắt đầu: {}", short_date(&item.started_on)));
    }
    if !item.completed_on.is_empty() {
        parts.push(format!("Xong: {}", short_date(&item.completed_on)));
    }
    if !item.entered_by.trim().is_empty() {
        parts.push(item.entered_by.trim().to_string());
    }
    parts.join(" · ")
}

#[component]
pub fn TheSuaChua(item: RepairHistoryItem, can_delete: bool, on_delete: Callback<RepairHistoryItem>) -> impl IntoView {
    // 3a: Xóa only on rows added by hand; other rows say where they come from (only when Delete is on for the user).
    let action = if can_delete && item.deletable {
        let target = item.clone();
        view! {
            <button type="button" class=DELETE_CARD on:click=move |_| on_delete.run(target.clone())>
                "Xóa"
            </button>
        }
        .into_any()
    } else if can_delete {
        let (text, title) = source_note(&item);
        view! { <span class=SOURCE_NOTE title=title>{text}</span> }.into_any()
    } else {
        ().into_any()
    };
    let name_class = if item.known || item.code.is_empty() {
        "min-w-0 truncate text-[0.9375rem] font-semibold text-ui-ink"
    } else {
        "min-w-0 truncate text-[0.9375rem] font-semibold text-ui-late-ink"
    };
    let name_title = (!item.known && !item.code.is_empty()).then_some(UNKNOWN_TITLE);
    let id = if item.code.trim().is_empty() {
        None
    } else if item.known {
        Some(
            view! {
                <a href=format!("/equipment/{}", item.code) class="font-mono text-[0.8125rem] font-semibold text-ui-accent no-underline">
                    {item.code.clone()}
                </a>
            }
            .into_any(),
        )
    } else {
        Some(view! { <span class="font-mono text-[0.8125rem] font-semibold text-ui-late-ink" title=UNKNOWN_TITLE>{item.code.clone()}</span> }.into_any())
    };
    let chip = (!item.type_label.trim().is_empty()).then(|| {
        let label = item.type_label.clone();
        let title = label.clone();
        view! { <span class=CHIP_CARD title=title>{label}</span> }
    });
    let place = group_location(&item);
    let line = |text: String, prefix: &'static str| (!text.trim().is_empty()).then(|| view! { <p class=LINE>{format!("{prefix}{text}")}</p> });
    let end = footer(&item);
    view! {
        <li class="flex flex-col gap-[3px] border-t border-ui-line-soft px-3 py-2.5 first:border-t-0">
            <div class="flex items-center justify-between gap-2">
                <span class="text-xs text-ui-muted">{item.recorded_on.clone()}</span>
                {action}
            </div>
            <div class="flex min-w-0 items-baseline gap-2">
                {id}
                <span class=name_class title=name_title>{item.name.clone()}</span>
                {chip}
            </div>
            {(!place.is_empty()).then(|| view! { <p class="m-0 text-xs text-ui-muted [overflow-wrap:anywhere]">{place}</p> })}
            {(!item.status.trim().is_empty()).then(|| view! { <p class="m-0 line-clamp-3 text-sm text-ui-ink [overflow-wrap:anywhere]" title=item.status.clone()>{item.status.clone()}</p> })}
            {line(item.cause.clone(), "Nguyên nhân: ")}
            {line(item.solution.clone(), "Phương án: ")}
            {line(item.status_after.clone(), "")}
            {(!end.is_empty()).then(|| view! { <p class="m-0 text-xs text-ui-muted">{end}</p> })}
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_date_drops_the_year() {
        assert_eq!(short_date("12/03/2026"), "12/03");
        assert_eq!(short_date("12"), "12");
    }

    #[test]
    fn footer_and_place_leave_out_missing_parts() {
        let i = RepairHistoryItem {
            started_on: "10/03/2026".into(),
            completed_on: "12/03/2026".into(),
            entered_by: "An".into(),
            group_name: "ÂM THANH".into(),
            ..Default::default()
        };
        assert_eq!(footer(&i), "Bắt đầu: 10/03 · Xong: 12/03 · An");
        assert_eq!(group_location(&i), "ÂM THANH");
        let j = RepairHistoryItem { location: "Sảnh".into(), ..i };
        assert_eq!(group_location(&j), "ÂM THANH · Sảnh");
        assert_eq!(footer(&RepairHistoryItem::default()), "");
    }
}
