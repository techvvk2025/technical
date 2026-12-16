//! Table block of the annual plan page: desktop table (ID, Tên thiết bị, Loại, Nhóm, Gần nhất, T1-T12), phone card list
//! with a 6x2 month grid, the empty message and the page buttons. A plain component: it gets the loaded page, reads no
//! Resource and no URL while rendering.

use leptos::prelude::*;

use super::PATH;
use crate::api::annual::{AnnualPageData, AnnualRow};
use crate::components::plan_cell::PlanCellView;
use crate::pages::bao_tri::ke_hoach_chung::phan_trang::PhanTrang;
use crate::pages::bao_tri::ke_hoach_chung::PlanQueryHandle;

const CHIP: &str = "inline-block max-w-[120px] truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px align-middle text-[11px] text-ui-ink-2";
const CHIP_TABLE: &str = "block w-fit max-w-full truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px text-[11px] text-ui-ink-2";
const NO_HISTORY: &str = "ml-1.5 inline-block whitespace-nowrap rounded-full bg-[#fde2da] px-1.5 py-px align-middle text-[10px] text-[#9a3412]";
const TH: &str = "border-b border-ui-line-soft px-2 py-1 text-left text-xs font-semibold leading-[1.35] text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1 align-middle leading-[1.35]";

/// Same frame and size as the loaded block (pills + table) while the first page arrives.
#[component]
pub fn KeHoachSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2 md:gap-2.5" aria-busy="true" data-slow-hint="">
            <div class="h-8 md:h-[54px] md:rounded-xl md:border md:border-ui-line md:bg-ui-surface"></div>
            <div class="flex flex-col gap-2 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-5 md:py-4">
                {(0..10).map(|_| view! { <div class="h-11 rounded-lg bg-ui-line-soft"></div> }).collect_view()}
            </div>
        </div>
    }
}

/// `class` differs by layout: in the fixed-width table column the chip fills the cell (then cuts with "…").
fn type_chip(row: &AnnualRow, class: &'static str) -> Option<impl IntoView> {
    let label = row.type_label.clone().filter(|t| !t.trim().is_empty())?;
    let title = label.clone();
    Some(view! { <span class=class title=title>{label}</span> })
}

#[component]
pub fn BangKeHoachNam(data: AnnualPageData, q: PlanQueryHandle) -> impl IntoView {
    let AnnualPageData { rows, total, page, page_size, any_device, current_month, .. } = data;
    let empty = rows.is_empty();

    let month_headers = (1..=12u32)
        .map(|m| {
            let tint = if current_month == Some(m) { " bg-[#eef5f4]" } else { "" };
            view! { <th scope="col" class=format!("{TH} w-[4.2%] text-center{tint}")>{format!("T{m}")}</th> }
        })
        .collect_view();

    let table_rows = rows
        .iter()
        .map(|row| {
            let chip = type_chip(row, CHIP_TABLE);
            let group = row.group_name.clone();
            let group_title = group.clone();
            let cells = row
                .cells
                .iter()
                .cloned()
                .map(|cell| view! { <td class="border-b border-ui-line-soft px-0.5 py-[3px] text-center"><PlanCellView cell=cell /></td> })
                .collect_view();
            view! {
                <tr>
                    <td class=format!("{TD} font-mono text-xs")>
                        <a href=format!("/equipment/{}", row.code) class="font-semibold text-ui-accent no-underline">
                            {row.code.clone()}
                        </a>
                    </td>
                    <td class=TD>
                        <span class="[overflow-wrap:anywhere]">{row.name.clone()}</span>
                        {row.last_done.is_none().then(|| view! { <span class=NO_HISTORY>"Chưa bảo trì"</span> })}
                    </td>
                    <td class=format!("{TD} overflow-hidden")>{chip}</td>
                    <td class=format!("{TD} overflow-hidden")>
                        <span class="block truncate" title=group_title>{group}</span>
                    </td>
                    <td class=format!("{TD} whitespace-nowrap text-xs text-ui-ink-3")>
                        {row.last_done.clone().unwrap_or_else(|| "—".to_string())}
                    </td>
                    {cells}
                </tr>
            }
        })
        .collect_view();

    let cards = rows
        .iter()
        .map(|row| {
            let chip = type_chip(row, CHIP);
            let group = row.group_name.clone();
            let group_title = group.clone();
            let last = match &row.last_done {
                Some(d) => view! { <span class="text-xs text-ui-muted">{format!("· Gần nhất {d}")}</span> }.into_any(),
                None => view! { <span class=NO_HISTORY.replace("ml-1.5 ", "")>"Chưa bảo trì"</span> }.into_any(),
            };
            let grid = row
                .cells
                .iter()
                .cloned()
                .enumerate()
                .map(|(i, cell)| {
                    view! {
                        <div class="flex flex-col items-center gap-0.5">
                            <span class="text-[9px] leading-none text-[#8a9098]">{format!("T{}", i + 1)}</span>
                            <PlanCellView cell=cell />
                        </div>
                    }
                })
                .collect_view();
            view! {
                <li class="flex flex-col gap-[3px] border-t border-ui-line-soft px-3 py-2.5 first:border-t-0">
                    <a href=format!("/equipment/{}", row.code) class="flex min-w-0 items-baseline gap-2 no-underline">
                        <span class="font-mono text-[13px] font-semibold text-ui-accent">{row.code.clone()}</span>
                        <span class="min-w-0 truncate text-[15px] font-semibold text-ui-ink">{row.name.clone()}</span>
                    </a>
                    <div class="flex min-w-0 flex-wrap items-center gap-1.5">
                        {chip}
                        <span class="max-w-[160px] truncate text-xs text-ui-muted" title=group_title>{group}</span>
                        {last}
                    </div>
                    <div class="mt-1 grid grid-cols-6 gap-x-1 gap-y-0.5">{grid}</div>
                </li>
            }
        })
        .collect_view();

    let message = if any_device { "Không có thiết bị nào phù hợp với bộ lọc." } else { "Chưa có thiết bị nào có tần suất bảo trì." };

    view! {
        <div class="flex flex-col gap-2 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <div class="hidden overflow-x-auto px-1.5 pt-2 md:block">
                <table class="w-full min-w-[960px] table-fixed border-separate border-spacing-0 text-[13px] [&_tbody_tr:last-child_td]:border-b-0">
                    <thead>
                        <tr>
                            <th scope="col" class=format!("{TH} w-[7%]")>"ID"</th>
                            <th scope="col" class=format!("{TH} w-[19%]")>"Tên thiết bị"</th>
                            <th scope="col" class=format!("{TH} w-[10%]")>"Loại"</th>
                            <th scope="col" class=format!("{TH} w-[6%]")>"Nhóm"</th>
                            <th scope="col" class=format!("{TH} w-[7.6%]")>"Gần nhất"</th>
                            {month_headers}
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden" class:hidden=empty>
                {cards}
            </ul>
            {empty
                .then(|| {
                    view! {
                        <p class="m-0 rounded-xl border border-ui-line bg-ui-surface px-4 py-10 text-center text-sm text-ui-ink-3 md:rounded-none md:border-0 md:py-12">
                            {message}
                        </p>
                    }
                })}
            <PhanTrang total=total page=page page_size=page_size q=q path=PATH />
        </div>
    }
}
