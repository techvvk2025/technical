//! Maintenance › Tổng quan (`/bao-tri/tong-quan`): period on the URL, 5 numbers and 4 blocks.
//! This file only assembles; every block lives in its own file and receives plain values (no Resource of its own).

mod bieu_do_hoan_thanh;
mod o_so;
mod sap_den_han;
mod theo_nhom;
mod tre_han;

use leptos::prelude::*;

use crate::api::maintenance_overview::{maintenance_overview, MaintenanceOverview};
use crate::components::ui::{errors_visible, use_period_query, LoadError, PeriodSelect};
use crate::state::UserContext;
use bieu_do_hoan_thanh::CompletionChart;
use o_so::StatRow;
use sap_den_han::UpcomingList;
use theo_nhom::GroupProgressCard;
use tre_han::LateList;

#[component]
pub fn TongQuanPage() -> impl IntoView {
    // Copy handle on the router's search signal (no Memo, see knowledge: Memo of a component read late panics).
    let query = use_period_query();
    let user = expect_context::<UserContext>();
    // One Resource at the component body; source = period on the URL => refetch on change, no page reload.
    let data = Resource::new(move || query.get(), |q| maintenance_overview(q.ky.map(|k| k.param()), q.nam));
    view! {
        // Frame (AppLayout) already pads 12/8 phone, 32/10 desktop: top up to the sample's 16 (phone) / 24 (desktop).
        <div class="tong-quan-rong mau-maintenance flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-5 md:px-0 md:pt-3.5">
            <header class="flex flex-col gap-2.5 md:flex-row md:flex-wrap md:items-center md:justify-between md:gap-3">
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Tổng quan"</h1>
                <crate::components::mua::LoiChuc />
                <PeriodSelect app="maintenance" />
            </header>
            // Transition keeps the previous numbers on screen while another period loads.
            <Transition fallback=|| view! { <OverviewSkeleton /> }>
                // Closure form (not direct Suspend): the source follows the URL. No child below owns a Resource.
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(d)) => view! { <OverviewBody d=d /> }.into_any(),
                        Ok(None) => view! { <p class="text-sm text-ui-muted">"Bạn không có quyền xem trang này."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được số liệu." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
        </div>
    }
}

/// Numbers row, then the four blocks in the sample's order.
#[component]
fn OverviewBody(d: MaintenanceOverview) -> impl IntoView {
    let plan = d.plan();
    view! {
        <StatRow plan=plan done=d.done upcoming=d.upcoming late=d.late devices=d.devices />
        <div class="grid grid-cols-1 gap-3 md:grid-cols-[repeat(auto-fit,minmax(max(min(100%,27.5rem),calc(50%_-_0.5rem)),1fr))] md:items-start md:gap-4">
            <CompletionChart label=d.label.clone() quarter=d.quarter future=d.future bars=d.bars />
            <GroupProgressCard groups=d.groups />
            <LateList late=d.late rows=d.late_rows />
            <UpcomingList total=d.upcoming_total rows=d.upcoming_rows />
        </div>
    }
}

/// Same grid as the real page (5 tiles + 4 frames) so the page does not jump while the first numbers load.
#[component]
fn OverviewSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 md:gap-5" aria-busy="true">
            <div class="grid grid-cols-2 gap-2 md:flex md:flex-wrap md:[&>*]:flex-[1_1_11.25rem] md:gap-3">
                {(0..5)
                    .map(|i| {
                        let class = if i == 4 { "h-[4.625rem] rounded-xl bg-ui-line-soft col-span-2 md:col-span-1 md:h-[5.5rem]" } else { "h-[4.625rem] rounded-xl bg-ui-line-soft md:h-[5.5rem]" };
                        view! { <div class=class></div> }
                    })
                    .collect_view()}
            </div>
            <div class="grid grid-cols-1 gap-3 md:grid-cols-[repeat(auto-fit,minmax(max(min(100%,27.5rem),calc(50%_-_0.5rem)),1fr))] md:gap-4">
                {(0..4).map(|_| view! { <div class="h-[16.25rem] rounded-xl border border-ui-line bg-ui-surface"></div> }).collect_view()}
            </div>
        </div>
    }
}
