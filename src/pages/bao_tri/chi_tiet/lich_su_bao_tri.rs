//! "Lịch sử bảo trì" block: the maintenance entries of one device (synced from the Google Sheet), newest first.
//! Owns a Resource whose source is constant (the code of this page instance), so it is built once per page.

use leptos::prelude::*;

use crate::api::sheet_sync::{equipment_maintenance_log, MaintenanceLogItem};
use crate::components::equipment_table::ErrorNotice;

const TH: &str = "px-3 py-1.5 text-left text-xs font-semibold text-ui-muted";

fn or_dash(s: &str) -> String {
    if s.trim().is_empty() {
        "—".to_string()
    } else {
        s.to_string()
    }
}

fn who(i: &MaintenanceLogItem) -> String {
    match (i.performed_by.trim().is_empty(), i.helper.trim().is_empty()) {
        (true, true) => "—".to_string(),
        (false, true) => i.performed_by.clone(),
        (true, false) => format!("Hỗ trợ: {}", i.helper),
        (false, false) => format!("{} (hỗ trợ: {})", i.performed_by, i.helper),
    }
}

#[component]
fn Frame(children: Children) -> impl IntoView {
    view! {
        <section class="min-w-0 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <h2 class="m-0 pb-1.5 pt-1 text-base font-bold md:px-[18px] md:pt-3.5">"Lịch sử bảo trì"</h2>
            {children()}
        </section>
    }
}

#[component]
pub fn LichSuBaoTri(code: String) -> impl IntoView {
    // Body-level Resource, constant source: the Suspend below is the direct form (runs once).
    let log = Resource::new(|| (), move |_| equipment_maintenance_log(code.clone()));
    view! {
        <Suspense fallback=|| {
            view! {
                <Frame>
                    <div class="h-24 animate-pulse rounded-lg bg-ui-line-soft md:mx-[18px] md:mb-4" aria-busy="true"></div>
                </Frame>
            }
        }>
            {Suspend::new(async move {
                match log.await {
                    Ok(items) if items.is_empty() => view! {
                        <Frame>
                            <p class="m-0 py-6 text-center text-sm text-ui-muted">"Chưa có lần bảo trì nào."</p>
                        </Frame>
                    }
                    .into_any(),
                    Ok(items) => view! { <Frame><Entries items=items /></Frame> }.into_any(),
                    Err(e) => view! {
                        <Frame>
                            <ErrorNotice title="Không tải được lịch sử bảo trì." message=e.to_string() />
                        </Frame>
                    }
                    .into_any(),
                }
            })}
        </Suspense>
    }
}

#[component]
fn Entries(items: Vec<MaintenanceLogItem>) -> impl IntoView {
    let cards = items
        .iter()
        .map(|i| {
            view! {
                <li class="flex flex-col gap-[3px] border-t border-ui-line-soft px-3 py-2.5 first:border-t-0">
                    <span class="text-xs text-ui-muted">{i.date.clone()}</span>
                    <span class="break-words text-[13px]">
                        <b>{format!("{}: ", or_dash(&i.form))}</b>
                        {or_dash(&i.content)}
                    </span>
                    {(!i.note.trim().is_empty())
                        .then(|| view! { <span class="text-xs text-ui-muted">{format!("Ghi chú: {}", i.note)}</span> })}
                    <span class="text-xs text-ui-muted">{who(i)}</span>
                </li>
            }
        })
        .collect_view();
    let rows = items
        .into_iter()
        .map(|i| {
            let person = who(&i);
            view! {
                <tr class="border-t border-ui-line-soft align-top">
                    <td class="whitespace-nowrap px-3 py-[5px] leading-[1.35]">{i.date.clone()}</td>
                    <td class="px-3 py-[5px] leading-[1.35]">{or_dash(&i.form)}</td>
                    <td class="px-3 py-[5px] leading-[1.35]">
                        {or_dash(&i.content)}
                        {(!i.note.trim().is_empty())
                            .then(|| view! { <span class="block text-xs text-ui-muted">{format!("Ghi chú: {}", i.note)}</span> })}
                    </td>
                    <td class="px-3 py-[5px] leading-[1.35]">{person}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="hidden overflow-x-auto px-1.5 pb-3 md:block">
            <table class="w-full min-w-[600px] border-collapse text-[13px]">
                <thead>
                    <tr>
                        <th class=format!("{TH} w-[14%]")>"Ngày"</th>
                        <th class=format!("{TH} w-[12%]")>"Hình thức"</th>
                        <th class=TH>"Nội dung"</th>
                        <th class=format!("{TH} w-[28%]")>"Người thực hiện"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
        <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden">{cards}</ul>
    }
}
