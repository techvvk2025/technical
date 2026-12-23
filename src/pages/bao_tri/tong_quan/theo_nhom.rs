//! "Theo nhóm thiết bị": done / plan per device group.

use leptos::prelude::*;

use crate::api::maintenance_overview::GroupProgress;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

#[component]
pub fn GroupProgressCard(groups: Vec<GroupProgress>) -> impl IntoView {
    let body = if groups.is_empty() {
        // No job in the period: keep the title and scope, no sentence (spec I4)
        ().into_any()
    } else {
        let rows = groups
            .into_iter()
            .map(|g| {
                let width = if g.plan <= 0 { 0 } else { (g.done * 100 / g.plan).clamp(0, 100) };
                view! {
                    <div class="noi-3d nen -mx-2 px-2 py-1 grid grid-cols-[6.875rem_minmax(0,1fr)_4rem] items-center gap-2 text-[0.8125rem] md:grid-cols-[8.125rem_minmax(0,1fr)_4.5rem] md:gap-2.5">
                        <span class="[overflow-wrap:anywhere]">{g.name}</span>
                        <div class="h-2.5 overflow-hidden rounded-[5px] bg-ui-line-soft">
                            <div class="thanh-3d h-full rounded-[5px] bg-[var(--app,#0f5f63)]" style=format!("width: {width}%")></div>
                        </div>
                        <span class="text-right text-ui-ink-3">{format!("{} / {}", fmt_int(g.done), fmt_int(g.plan))}</span>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="flex flex-col gap-1 px-4 pb-4 pt-3 md:px-5 md:pb-5">{rows}</div> }.into_any()
    };
    view! {
        <SectionCard title="Theo nhóm thiết bị" scope="Đã hoàn thành / kế hoạch">
            {body}
        </SectionCard>
    }
}
