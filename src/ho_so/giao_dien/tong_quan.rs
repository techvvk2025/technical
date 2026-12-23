//! Trang Tổng quan Hồ sơ (`/ho-so/tong-quan`, bản vẽ `HoSo`, `MobileHoSo`).

use crate::components::ui::{errors_visible, overview_page, use_period_query, BlockGrid, LoadError, OverviewList, SectionCard, StatGrid, StatTile};
use crate::ho_so::api::{hoso_overview, RecordsOverview};
use crate::state::UserContext;
use leptos::prelude::*;

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    let data = Resource::new(move || query.get(), |q| hoso_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("hoso", data, body)
}

fn body(d: RecordsOverview) -> AnyView {
    let problem = if d.configured { d.problem.clone() } else { Some("Chưa khai báo nguồn dữ liệu".to_string()) };
    if let Some(message) = problem {
        return view! { <Problem message /> }.into_any();
    }
    let max = d.kinds.iter().map(|k| k.1).max().unwrap_or(0).max(1);
    let kinds = d
        .kinds
        .into_iter()
        .map(|(name, need, total)| {
            view! {
                <div class="noi-3d nen -mx-2 px-2 py-1 grid grid-cols-[6.875rem_minmax(0,1fr)_4rem] items-center gap-2 text-[0.8125rem] md:grid-cols-[8.125rem_minmax(0,1fr)_4.5rem] md:gap-2.5">
                    <span class="[overflow-wrap:anywhere]">{name}</span>
                    <div class="h-2.5 overflow-hidden rounded-[5px] bg-ui-line-soft">
                        <div class="thanh-3d h-full rounded-[5px] bg-[var(--app,#0f5f63)]" style=format!("width: {}%", need * 100 / max)></div>
                    </div>
                    <span class="text-right text-ui-ink-3">{format!("{need} / {total}")}</span>
                </div>
            }
        })
        .collect_view();
    view! {
        <StatGrid>
            <StatTile label="Hết hạn" value=d.counts.expired as i64 warn={d.counts.expired > 0} />
            <StatTile label="Sắp hết hạn" value=d.counts.soon as i64 />
            <StatTile label="Còn hiệu lực" value=d.counts.valid as i64 />
            <StatTile label="Tổng số hồ sơ" value=d.counts.total as i64 />
        </StatGrid>
        <BlockGrid>
            <OverviewList
                title="Cần gia hạn"
                noun="hồ sơ"
                total=d.renew_total
                note=d.renew_note
                heads=&[("Hồ sơ", "w-[40%]"), ("Loại", "w-[22%]"), ("Ngày hết hạn", "w-[20%]"), ("Tình trạng", "w-[18%]")]
                main=0
                chip=3
                rows=d.renew
                link=("Xem cả danh sách ›", "/ho-so")
            />
            <SectionCard title="Theo loại" scope="Hết hạn + sắp hết hạn / tổng">
                <div class="flex flex-col gap-3 px-4 pb-4 pt-3 md:px-5 md:pb-5">{kinds}</div>
            </SectionCard>
        </BlockGrid>
    }
    .into_any()
}

/// Không đọc được Google Sheet: lý do chỉ Admin thấy (I4).
#[component]
fn Problem(message: String) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <Suspense fallback=|| ()>
            {Suspend::new(async move {
                let show = errors_visible(user).await;
                view! { <LoadError show=show title="Không tải được số liệu." message=message /> }
            })}
        </Suspense>
    }
}
