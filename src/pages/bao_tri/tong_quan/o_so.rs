//! The 5 number tiles of the overview.

use leptos::prelude::*;

use crate::components::ui::StatTile;

#[component]
pub fn StatRow(plan: i64, done: i64, upcoming: i64, late: i64, devices: i64) -> impl IntoView {
    view! {
        <div class="grid grid-cols-2 gap-2 md:grid-cols-[repeat(auto-fit,minmax(180px,1fr))] md:gap-3">
            <StatTile label="Kế hoạch" value=plan />
            <StatTile label="Đã hoàn thành" value=done />
            <StatTile label="Sắp đến hạn" value=upcoming />
            <StatTile label="Trễ hạn" value=late warn={late > 0} />
            <StatTile label="Thiết bị đang quản lý" value=devices class="col-span-2 md:col-span-1" />
        </div>
    }
}
