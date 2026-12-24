//! Table mode of the monthly page: desktop table (ID, Tên thiết bị, Loại, Nhóm, one column per week with the week's
//! day range), phone card list with one small cell per week, the empty message and the page buttons. A plain
//! component: it gets the loaded page, reads no Resource and no URL while rendering.

use leptos::prelude::*;

use super::PATH;
use crate::api::monthly::{MonthlyRow, WeekDto};
use crate::components::plan_cell::PlanCellView;
use crate::pages::bao_tri::ke_hoach_chung::phan_trang::PhanTrang;
use crate::pages::bao_tri::ke_hoach_chung::PlanQueryHandle;

const CHIP: &str = "inline-block max-w-[7.5rem] truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px align-middle text-[0.6875rem] text-ui-ink-2";
const TH: &str = "border-b border-ui-line-soft px-2 py-1 text-left text-xs font-semibold leading-[1.35] text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1 align-middle leading-[1.35]";

/// Same frame and size as the loaded block (pills + table) while the first page arrives.
#[component]
pub fn LichThangSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2 md:gap-2.5" aria-busy="true" data-slow-hint="">
            <div class="h-8 md:h-[3.375rem] md:rounded-xl md:border md:border-ui-line md:bg-ui-surface"></div>
            <div class="flex flex-col gap-2 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-5 md:py-4">
                {(0..10).map(|_| view! { <div class="h-11 rounded-lg bg-ui-line-soft"></div> }).collect_view()}
            </div>
        </div>
    }
}

fn type_chip(row: &MonthlyRow) -> Option<impl IntoView> {
    let label = row.type_label.clone().filter(|t| !t.trim().is_empty())?;
    let title = label.clone();
    Some(view! { <span class=CHIP title=title>{label}</span> })
}

#[component]
pub fn BangLichThang(
    weeks: Vec<WeekDto>,
    rows: Vec<MonthlyRow>,
    total: i64,
    page: i64,
    page_size: i64,
    q: PlanQueryHandle,
) -> impl IntoView {
    let empty = rows.is_empty();
    let week_count = weeks.len();

    let week_headers = weeks
        .iter()
        .map(|w| {
            view! {
                <th scope="col" class=format!("{TH} w-[11%] text-center")>
                    <div>{format!("Tuần {}", w.week)}</div>
                    <div class="text-[0.625rem] font-normal text-[#8a9098]">{w.range.clone()}</div>
                </th>
            }
        })
        .collect_view();

    let table_rows = rows
        .iter()
        .map(|row| {
            let chip = type_chip(row);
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
                    <td class=TD><span class="[overflow-wrap:anywhere]">{row.name.clone()}</span></td>
                    <td class=TD>{chip}</td>
                    <td class=TD>
                        <span class="block max-w-[8.75rem] truncate" title=group_title>{group}</span>
                    </td>
                    {cells}
                </tr>
            }
        })
        .collect_view();

    let grid_style = format!("grid-template-columns: repeat({}, minmax(0, 1fr))", week_count.max(1));
    let cards = rows
        .iter()
        .map(|row| {
            let chip = type_chip(row);
            let group = row.group_name.clone();
            let group_title = group.clone();
            let grid = weeks
                .iter()
                .zip(row.cells.iter().cloned())
                .map(|(w, cell)| {
                    view! {
                        <div class="flex flex-col items-center">
                            <span class="text-[0.625rem] leading-tight text-ui-muted">{format!("Tuần {}", w.week)}</span>
                            <span class="mb-0.5 text-[0.5625rem] leading-tight text-[#8a9098]">{w.range_short.clone()}</span>
                            <PlanCellView cell=cell />
                        </div>
                    }
                })
                .collect_view();
            view! {
                <li class="flex flex-col gap-[3px] border-t border-ui-line-soft px-3 py-2.5 first:border-t-0">
                    <a href=format!("/equipment/{}", row.code) class="flex min-w-0 items-baseline gap-2 no-underline">
                        <span class="font-mono text-[0.8125rem] font-semibold text-ui-accent">{row.code.clone()}</span>
                        <span class="min-w-0 truncate text-[0.9375rem] font-semibold text-ui-ink">{row.name.clone()}</span>
                    </a>
                    <div class="flex min-w-0 flex-wrap items-center gap-1.5">
                        {chip}
                        <span class="max-w-[10rem] truncate text-xs text-ui-muted" title=group_title>{group}</span>
                    </div>
                    <div class="mt-1 grid gap-x-1" style=grid_style.clone()>{grid}</div>
                </li>
            }
        })
        .collect_view();

    view! {
        <div class="flex flex-col gap-2 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <div class="hidden bang-cuon px-1.5 pt-2 md:block">
                <table class="w-full min-w-[60rem] border-separate border-spacing-0 text-[0.8125rem] [&_tbody_tr:last-child_td]:border-b-0">
                    <thead>
                        <tr>
                            <th scope="col" class=format!("{TH} w-[8.75rem]")>"ID"</th>
                            <th scope="col" class=format!("{TH} w-[19%]")>"Tên thiết bị"</th>
                            <th scope="col" class=format!("{TH} w-[10%]")>"Loại"</th>
                            <th scope="col" class=format!("{TH} w-[6%]")>"Nhóm"</th>
                            {week_headers}
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden" class:hidden=empty>
                {cards}
            </ul>
            <PhanTrang total=total page=page page_size=page_size q=q path=PATH />
        </div>
    }
}
