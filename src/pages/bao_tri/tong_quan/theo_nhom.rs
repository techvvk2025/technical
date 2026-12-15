//! "Theo nhóm thiết bị": done / plan per device group.

use leptos::prelude::*;

use crate::api::maintenance_overview::GroupProgress;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

#[component]
pub fn GroupProgressCard(groups: Vec<GroupProgress>) -> impl IntoView {
    let body = if groups.is_empty() {
        view! { <p class="px-4 pb-4 text-sm text-ui-muted md:px-5 md:pb-5">"Chưa có việc bảo trì nào trong kỳ."</p> }.into_any()
    } else {
        let rows = groups
            .into_iter()
            .map(|g| {
                let width = if g.plan <= 0 { 0 } else { (g.done * 100 / g.plan).clamp(0, 100) };
                view! {
                    <div class="grid grid-cols-[110px_minmax(0,1fr)_64px] items-center gap-2 text-[13px] md:grid-cols-[130px_minmax(0,1fr)_72px] md:gap-2.5">
                        <span class="[overflow-wrap:anywhere]">{g.name}</span>
                        <div class="h-2.5 overflow-hidden rounded-[5px] bg-ui-line-soft">
                            <div class="h-full bg-ui-accent-2" style=format!("width: {width}%")></div>
                        </div>
                        <span class="text-right text-ui-ink-3">{format!("{} / {}", fmt_int(g.done), fmt_int(g.plan))}</span>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="flex flex-col gap-3 px-4 pb-4 pt-1 md:px-5 md:pb-5 md:pt-1.5">{rows}</div> }.into_any()
    };
    view! {
        <SectionCard title="Theo nhóm thiết bị" scope="Đã hoàn thành / kế hoạch">
            {body}
        </SectionCard>
    }
}
