//! Trang Tổng quan Lịch tiệc (`/events/tong-quan`, bản vẽ `LichTiec`, `MobileLichTiec`).

use crate::components::ui::{overview_page, use_period_query, BlockGrid, OverviewList, SectionCard, StatGrid, StatTile};
use crate::event_visual::api::{events_overview, EventsOverview};
use leptos::prelude::*;

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    let data = Resource::new(move || query.get(), |q| events_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("events", data, body)
}

fn body(d: EventsOverview) -> AnyView {
    let days = d
        .days
        .into_iter()
        .enumerate()
        .map(|(i, (label, n))| {
            let bg = if i == 0 { "bg-ui-accent-bg" } else { "bg-ui-chip-soft" };
            view! {
                <div class=format!("flex min-w-0 flex-1 flex-col items-center gap-1 rounded-lg px-0.5 py-2.5 md:px-1 {bg}")>
                    <span class="whitespace-nowrap text-xs text-ui-ink-3">{label}</span>
                    <span class="text-lg font-bold md:text-[22px]">{n}</span>
                    <span class="text-[11px] text-ui-muted">"tiệc"</span>
                </div>
            }
        })
        .collect_view();
    view! {
        <StatGrid>
            <StatTile label="Hôm nay" value=d.today />
            <StatTile label="7 ngày tới" value=d.next_7_days />
            <StatTile label=d.ky value=d.in_period />
            <StatTile label="Cần kiểm tra sân khấu" value=d.stage_check />
        </StatGrid>
        <BlockGrid>
            <SectionCard title="7 ngày tới" scope=format!("{} tiệc", d.next_7_days)>
                <div class="flex gap-1 px-3 pb-4 pt-1 md:gap-1.5 md:px-5 md:pb-5 md:pt-1.5">{days}</div>
            </SectionCard>
            <OverviewList
                title="Hôm nay và ngày mai"
                noun="tiệc"
                total=d.near_total
                heads=&[("Giờ", "w-[16%]"), ("Sảnh", "w-[16%]"), ("Tiệc", "w-[42%]"), ("Sân khấu", "w-[26%]")]
                main=2
                chip=3
                rows=d.near
                link=("Xem lịch tuần ›", "/events/week")
            />
        </BlockGrid>
    }
    .into_any()
}
