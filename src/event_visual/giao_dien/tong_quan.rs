//! Trang Tổng quan Lịch tiệc (`/events/tong-quan`): số liệu của kỳ đang chọn, lấy từ phiếu BEO như Lịch tuần.

use crate::components::ui::{chu_thich_muc, overview_page, use_period_query, BlockGrid, Muc, NutAnHien, OverviewList, SectionCard, StatGrid, StatTile};
use crate::event_visual::api::{events_overview, EventsOverview, PartyCell};
use leptos::prelude::*;

/// Khung "Tiệc theo ngày / tháng" đang mở. Nằm ở thân trang nên đổi kỳ không bị thu lại; mở trang thì thu gọn.
#[derive(Clone, Copy)]
struct DangMo(RwSignal<bool>);

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    provide_context(DangMo(RwSignal::new(false)));
    let data = Resource::new(move || query.get(), |q| events_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("events", data, body)
}

fn body(d: EventsOverview) -> AnyView {
    let mo = expect_context::<DangMo>().0;
    let ten = if d.o_trong.is_some() { "Tiệc theo ngày" } else { "Tiệc theo tháng" };
    let (o_trong, cells, ky) = (d.o_trong, d.cells, d.ky.clone());
    view! {
        <StatGrid>
            <StatTile label=ky value=d.tong />
            <StatTile label="Đã diễn ra" value=d.da_dien_ra />
            {d.hom_nay.map(|n| view! { <StatTile label="Hôm nay" value=n /> })}
            <StatTile label="Sắp tới" value=d.sap_toi />
            <StatTile label="Cần kiểm tra sân khấu" value=d.stage_check />
        </StatGrid>
        <BlockGrid>
            <SectionCard title=ten scope=format!("{} tiệc", d.tong) action=view! { <NutAnHien mo/> }.into_any()>
                {move || mo.get().then(|| luoi(o_trong, &cells))}
            </SectionCard>
            <OverviewList
                title="Danh sách tiệc"
                noun="tiệc"
                total=d.tong
                note=d.ky
                heads=&[("Ngày giờ", "w-[22%]"), ("Sảnh", "w-[16%]"), ("Tiệc", "w-[40%]"), ("Sân khấu", "w-[22%]")]
                main=2
                chip=3
                rows=d.rows
                link=("Xem lịch tuần ›", "/events/week")
            />
        </BlockGrid>
    }
    .into_any()
}

/// Tháng: lưới 7 cột thứ 2 → CN như tờ lịch. Quý: 3 ô tháng.
fn luoi(o_trong: Option<u32>, cells: &[PartyCell]) -> impl IntoView {
    let cot = if o_trong.is_some() { "grid-cols-[repeat(7,minmax(0,1fr))]" } else { "grid-cols-[repeat(3,minmax(0,1fr))]" };
    let thu = o_trong.map(|_| ["T2", "T3", "T4", "T5", "T6", "T7", "CN"].map(|t| view! { <span class="text-center text-xs text-ui-muted">{t}</span> }).collect_view());
    let trong = (0..o_trong.unwrap_or(0)).map(|_| view! { <span></span> }).collect_view();
    let o = cells
        .iter()
        .map(|c| {
            // Theo số tiệc một ngày, cùng mức với Lịch tháng: 1–2, 3–4, từ 5. Kỳ quý (ô là tháng) thì không chia mức.
            let muc = if c.so >= 5 { Muc::Cao } else if c.so >= 3 { Muc::Vua } else { Muc::Thap };
            let nen = if c.so == 0 { "border-transparent bg-ui-chip-soft".to_string() } else if o_trong.is_some() { format!("{} border-[var(--app)] bg-[var(--app-bg)]", muc.sac()) } else { "border-ui-line bg-ui-accent-bg".to_string() };
            let vien = if c.hom_nay { "ring-2 ring-ui-accent" } else { "" };
            let so = if c.so == 0 { "font-normal text-ui-muted" } else { "font-bold" };
            view! {
                <div class=format!("noi-3d flex min-w-0 flex-col items-center gap-0.5 border px-0.5 py-1.5 {nen} {vien}") title=format!("{}: {} tiệc", c.nhan, c.so)>
                    <span class="whitespace-nowrap text-xs text-ui-ink-3">{c.nhan.clone()}</span>
                    <span class=format!("text-lg leading-tight {so}")>{c.so}</span>
                </div>
            }
        })
        .collect_view();
    let chu_thich = o_trong.map(|_| view! { <div class="px-3 pt-3 md:px-5">{chu_thich_muc(["1–2 tiệc", "3–4 tiệc", "Từ 5 tiệc"])}</div> });
    view! { {chu_thich}<div class=format!("grid {cot} gap-1 px-3 pb-4 pt-1 md:gap-1.5 md:px-5 md:pb-5")>{thu}{trong}{o}</div> }
}
