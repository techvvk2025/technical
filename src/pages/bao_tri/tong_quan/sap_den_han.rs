//! "Sắp đến hạn": jobs due tomorrow .. today+6 (today's jobs are late), nearest first. Table on desktop, list on phones.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::api::maintenance_overview::DueRow;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

#[component]
pub fn UpcomingList(total: i64, rows: Vec<DueRow>) -> impl IntoView {
    let scope = format!("7 ngày tới · {} việc", fmt_int(total));
    let body = if rows.is_empty() {
        view! { <p class="px-4 pb-3 text-sm text-ui-muted md:px-5 md:pb-3">"Không có việc đến hạn trong 7 ngày tới."</p> }.into_any()
    } else {
        let last = rows.len() - 1;
        let table_rows = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let border = if i == last { "" } else { "border-b border-ui-line-soft" };
                view! {
                    <tr>
                        <td class=format!("px-3.5 py-[11px] {border}")>{r.code.clone()}</td>
                        <td class=format!("px-3.5 py-[11px] [overflow-wrap:anywhere] {border}")>{r.name.clone()}</td>
                        <td class=format!("px-3.5 py-[11px] {border}")>
                            <span class="whitespace-nowrap rounded-full bg-ui-due-bg px-2 py-[3px] text-xs text-ui-ink-3">{r.due.clone()}</span>
                        </td>
                    </tr>
                }
            })
            .collect_view();
        let list_rows = rows
            .into_iter()
            .map(|r| {
                view! {
                    <li class="flex flex-col gap-1 border-t border-ui-line-soft px-4 py-3">
                        <div class="flex items-center justify-between gap-2 text-xs text-ui-muted">
                            <span>{r.code}</span>
                            <span class="whitespace-nowrap rounded-full bg-ui-due-bg px-2 py-0.5 text-ui-ink-3">{format!("Hạn {}", r.due)}</span>
                        </div>
                        <div class="text-sm [overflow-wrap:anywhere]">{r.name}</div>
                    </li>
                }
            })
            .collect_view();
        view! {
            <div class="hidden overflow-x-auto px-1.5 pb-1.5 md:block">
                <table class="w-full min-w-[320px] border-collapse text-sm">
                    <thead>
                        <tr class="text-left text-xs font-semibold text-ui-muted">
                            <th class="w-[14%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Mã"</th>
                            <th class="w-[56%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Thiết bị"</th>
                            <th class="w-[24%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Hạn"</th>
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none p-0 md:hidden">{list_rows}</ul>
        }
        .into_any()
    };
    view! {
        <SectionCard title="Sắp đến hạn" scope=scope>
            {body}
            <div class="flex border-t border-ui-line-soft md:border-t-0">
                <A
                    href="/maintenance/monthly"
                    attr:class="flex min-h-11 items-center px-4 text-sm font-semibold text-ui-accent no-underline md:min-h-7 md:px-5 md:pb-4"
                >
                    "Xem lịch tháng ›"
                </A>
            </div>
        </SectionCard>
    }
}
