//! Trang Tổng quan MAINTENANCE REQUIRED (`/sua-chua/tong-quan`, bản vẽ `SuaChua`, `MobileSuaChua`).

use crate::components::ui::{overview_page, use_period_query, BlockGrid, OverviewList, StatGrid, StatTile};
use crate::sua_chua::api::{suachua_overview, RepairOverview};
use leptos::prelude::*;

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    let data = Resource::new(move || query.get(), |q| suachua_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("suachua", data, body)
}

fn body(d: RepairOverview) -> AnyView {
    view! {
        <StatGrid>
            <StatTile label="Chờ xử lý" value=d.waiting />
            <StatTile label="Đang sửa" value=d.in_progress />
            <StatTile label="Đang chờ duyệt" value=d.pending_approval />
            <StatTile label=format!("Đã đóng trong {}", d.ky.to_lowercase()) value=d.closed />
        </StatGrid>
        <BlockGrid>
            <OverviewList
                title="Đang chờ duyệt"
                noun="phiếu"
                total=d.pending_approval
                heads=&[("Mã", "w-[16%]"), ("Nội dung", "w-[32%]"), ("Vị trí", "w-[17%]"), ("Người nhận", "w-[15%]"), ("Trạng thái", "w-[20%]")]
                main=1
                chip=4
                rows=d.pending_rows
            />
            <OverviewList
                title="Mới báo"
                noun="phiếu"
                total=d.new_total
                note=d.label
                heads=&[("Mã", "w-[16%]"), ("Nội dung", "w-[36%]"), ("Bộ phận báo", "w-[18%]"), ("Trạng thái", "w-[18%]"), ("Lúc", "w-[12%]")]
                main=1
                chip=3
                rows=d.new_rows
            />
        </BlockGrid>
    }
    .into_any()
}
