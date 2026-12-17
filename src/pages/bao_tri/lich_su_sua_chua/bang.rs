//! Table block of the repair history page: desktop table (9 columns), phone card list and the page buttons.
//! Column widths (%): Ngày 9 · ID 7 · Thiết bị 15 · Loại 8 · Nhóm 8 · Tình trạng 14 · Xử lý 17 · Sau sửa chữa 13 · Người nhập 9 (the
//! drawing's Ngày 8 is too narrow for "dd/mm/yyyy", as on the maintenance history page).
//! A plain component: it gets the loaded page, reads no Resource and no URL while rendering.

use leptos::prelude::*;

use super::the::TheSuaChua;
use super::PATH;
use crate::api::repair_history::{RepairHistoryItem, RepairPageData};
use crate::pages::bao_tri::ke_hoach_chung::phan_trang::PhanTrang;
use crate::pages::bao_tri::ke_hoach_chung::PlanQueryHandle;

pub(super) const CHIP_TABLE: &str = "block w-fit max-w-full truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px text-[11px] text-ui-ink-2";
const TH: &str = "border-b border-ui-line-soft px-2 py-1 text-left text-xs font-semibold leading-[1.35] text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1 align-top leading-[1.35]";
const SUB: &str = "block text-xs text-ui-muted [overflow-wrap:anywhere]";
pub(super) const UNKNOWN_TITLE: &str = "ID chưa có trong danh sách thiết bị";

/// Same frame and size as the loaded block while the first page arrives.
#[component]
pub fn SuaChuaSkeleton() -> impl IntoView {
    view! {
        <div
            class="flex flex-col gap-2 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-5 md:py-4"
            aria-busy="true"
            data-slow-hint=""
        >
            {(0..10).map(|_| view! { <div class="h-11 rounded-lg bg-ui-line-soft"></div> }).collect_view()}
        </div>
    }
}

pub(super) fn dash(s: &str) -> String {
    if s.trim().is_empty() {
        "—".to_string()
    } else {
        s.to_string()
    }
}

/// "Bắt đầu: dd/mm/yyyy · Xong: dd/mm/yyyy" (an absent date is "—").
pub(super) fn progress_text(item: &RepairHistoryItem) -> String {
    format!("Bắt đầu: {} · Xong: {}", dash(&item.started_on), dash(&item.completed_on))
}

/// The ID cell: a link for an ID in the device list, a warning colour (+ tooltip) for an unknown one, "—" when none.
fn id_cell(item: &RepairHistoryItem) -> AnyView {
    if item.code.trim().is_empty() {
        "—".into_any()
    } else if item.known {
        let title = (!item.ticket.is_empty()).then(|| format!("Phiếu {}", item.ticket));
        view! {
            <a href=format!("/equipment/{}", item.code) class="font-semibold text-ui-accent no-underline" title=title>
                {item.code.clone()}
            </a>
        }
        .into_any()
    } else {
        view! { <span class="font-semibold text-ui-late-ink" title=UNKNOWN_TITLE>{item.code.clone()}</span> }.into_any()
    }
}

fn type_chip(item: &RepairHistoryItem) -> Option<impl IntoView> {
    (!item.type_label.trim().is_empty()).then(|| {
        let label = item.type_label.clone();
        let title = label.clone();
        view! { <span class=CHIP_TABLE title=title>{label}</span> }
    })
}

#[component]
pub fn BangSuaChua(data: RepairPageData, q: PlanQueryHandle) -> impl IntoView {
    let RepairPageData { items, total, page, page_size, .. } = data;
    let empty = items.is_empty();

    let table_rows = items
        .iter()
        .map(|item| {
            view! {
                <tr>
                    <td class=format!("{TD} whitespace-nowrap")>{item.recorded_on.clone()}</td>
                    <td class=format!("{TD} font-mono text-xs [overflow-wrap:anywhere]")>{id_cell(item)}</td>
                    <td class=TD>
                        <span class="[overflow-wrap:anywhere]">{dash(&item.name)}</span>
                        <span class=SUB>{dash(&item.location)}</span>
                    </td>
                    <td class=format!("{TD} overflow-hidden")>{type_chip(item)}</td>
                    <td class=format!("{TD} overflow-hidden")>
                        <span class="block truncate" title=item.group_name.clone()>{dash(&item.group_name)}</span>
                    </td>
                    <td class=TD>
                        <span class="line-clamp-3 [overflow-wrap:anywhere]" title=item.status.clone()>{dash(&item.status)}</span>
                    </td>
                    <td class=format!("{TD} text-ui-ink-2")>
                        <span class="line-clamp-2 [overflow-wrap:anywhere]" title=item.cause.clone()>{format!("Nguyên nhân: {}", dash(&item.cause))}</span>
                        <span class=format!("line-clamp-2 {SUB}") title=item.solution.clone()>{format!("Phương án: {}", dash(&item.solution))}</span>
                    </td>
                    <td class=TD>
                        <span class="line-clamp-2 [overflow-wrap:anywhere]" title=item.status_after.clone()>{dash(&item.status_after)}</span>
                        <span class=SUB>{progress_text(item)}</span>
                    </td>
                    <td class=format!("{TD} [overflow-wrap:anywhere]")>{dash(&item.entered_by)}</td>
                </tr>
            }
        })
        .collect_view();

    let cards = items.iter().map(|item| view! { <TheSuaChua item=item.clone() /> }).collect_view();

    view! {
        <div class="flex flex-col gap-2 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <div class="hidden overflow-x-auto px-1.5 pt-2 md:block">
                <table class="w-full min-w-[980px] table-fixed border-separate border-spacing-0 text-[13px] [&_tbody_tr:last-child_td]:border-b-0">
                    <thead>
                        <tr>
                            <th scope="col" class=format!("{TH} w-[9%]")>"Ngày ghi nhận"</th>
                            <th scope="col" class=format!("{TH} w-[7%]")>"ID"</th>
                            <th scope="col" class=format!("{TH} w-[15%]")>"Thiết bị / sự cố"</th>
                            <th scope="col" class=format!("{TH} w-[8%]")>"Loại"</th>
                            <th scope="col" class=format!("{TH} w-[8%]")>"Nhóm"</th>
                            <th scope="col" class=format!("{TH} w-[14%]")>"Tình trạng / mã lỗi"</th>
                            <th scope="col" class=format!("{TH} w-[17%]")>"Xử lý"</th>
                            <th scope="col" class=format!("{TH} w-[13%]")>"Sau sửa chữa"</th>
                            <th scope="col" class=format!("{TH} w-[9%]")>"Người nhập"</th>
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden" class:hidden=empty>
                {cards}
            </ul>
            // Empty table (no row for the filters): header only, no page line (Tuấn msg 20922).
            {(!empty).then(|| view! { <PhanTrang total=total page=page page_size=page_size q=q path=PATH unit="dòng" /> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_shows_dashes_for_missing_dates() {
        let mut i = RepairHistoryItem { started_on: "10/03/2026".into(), ..Default::default() };
        assert_eq!(progress_text(&i), "Bắt đầu: 10/03/2026 · Xong: —");
        i.completed_on = "12/03/2026".into();
        assert_eq!(progress_text(&i), "Bắt đầu: 10/03/2026 · Xong: 12/03/2026");
    }

    #[test]
    fn dash_replaces_blank() {
        assert_eq!(dash("  "), "—");
        assert_eq!(dash("a"), "a");
    }
}
