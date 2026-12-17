//! Maintenance > monthly calendar (`/maintenance/monthly`): the month, Loại, Nhóm, the status pill, the page and the view
//! mode (table / calendar) live on the URL (F5 and shared links keep them). This file only assembles; each block has
//! its own file and receives plain values.
//!
//! Hydrate rule (knowledge): exactly two Resources, both created here at the top of the component. `options` has a
//! constant source (read directly in `Suspend`); `data` follows the URL (read inside `Transition` + `move || Suspend`).
//! The blocks below are plain components (the table and the calendar are two bodies of the same `monthly_page` call).

mod bang;
mod che_do_xem;
mod chon_thang;
mod lich;

use leptos::prelude::*;

use crate::api::export::monthly_query;
use crate::api::plan::PlanStatus;
use crate::api::monthly::{monthly_filter_options, monthly_page, MonthlyBody, MonthlyPageData};
use crate::components::ui::{errors_visible, ExportButtons, LoadError};
use crate::state::UserContext;
use crate::pages::bao_tri::ke_hoach_chung::bo_loc::{BoLocKeHoach, BoLocPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::nut_trang_thai::NutTrangThai;
use crate::pages::bao_tri::ke_hoach_chung::use_plan_query;
use bang::{BangLichThang, LichThangSkeleton};
use che_do_xem::CheDoXem;
use chon_thang::{ChonThang, ChonThangPlaceholder};
use lich::LichTuan;

/// Path of this page, used by every block that rewrites the URL.
pub(crate) const PATH: &str = "/maintenance/monthly";

#[component]
pub fn LichThangPage() -> impl IntoView {
    let q = use_plan_query();
    let user = expect_context::<UserContext>();
    // Constant source: groups, types, year list, today.
    let options = Resource::new(|| (), |_| monthly_filter_options());
    // Source = URL: refetch (HTTP) when any filter, the month, the view mode or the page changes.
    let data = Resource::new(move || q.get(), monthly_page);
    let export_query = Signal::derive(move || monthly_query(&q.get()));

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-2.5">
            // Phone: [title | Export] / [‹ Tháng › | Bảng Lịch] / filter grid. Desktop: one wrapping row, `order-*`
            // keeps title, filters, [month, mode, Export].
            <header class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 gap-y-2 md:flex md:flex-wrap md:justify-between md:gap-x-3">
                <h1 class="m-0 whitespace-nowrap text-xl font-bold md:order-1 md:text-[28px]">"Lịch bảo trì tháng"</h1>
                <Suspense fallback=|| view! { <BoLocPlaceholder /> }>
                    {Suspend::new(async move {
                        match options.await {
                            Ok(o) => view! { <BoLocKeHoach types=o.types groups=o.groups q=q path=PATH /> }.into_any(),
                            Err(_) => view! { <BoLocPlaceholder /> }.into_any(),
                        }
                    })}
                </Suspense>
                <div class="contents md:order-3 md:flex md:flex-wrap md:items-center md:gap-2">
                    <div class="order-3 col-span-2 flex gap-1.5 md:order-none md:col-auto md:contents">
                        <Suspense fallback=|| view! { <ChonThangPlaceholder /> }>
                            {Suspend::new(async move {
                                match options.await {
                                    Ok(o) => view! {
                                        <ChonThang years=o.years today_year=o.today_year today_month=o.today_month q=q />
                                    }
                                    .into_any(),
                                    Err(_) => view! { <ChonThangPlaceholder /> }.into_any(),
                                }
                            })}
                        </Suspense>
                        <CheDoXem q=q />
                    </div>
                    <div class="order-2 flex justify-end md:order-none">
                        <ExportButtons dataset="monthly" query=export_query />
                    </div>
                </div>
            </header>
            // Transition keeps the previous body on screen while the next one loads. The source follows the URL, so the
            // closure form is required; the blocks inside are plain components (no Resource of their own).
            <Transition fallback=|| view! { <LichThangSkeleton /> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(d)) => {
                            let MonthlyPageData { year, month, filter, weeks, counts, body, any_device } = d;
                            let filtered = !filter.type_label.is_empty() || !filter.group.is_empty() || filter.status != PlanStatus::All;
                            let main = match body {
                                MonthlyBody::Table { rows, total, page, page_size } => view! {
                                    <BangLichThang
                                        weeks=weeks
                                        rows=rows
                                        total=total
                                        page=page
                                        page_size=page_size
                                        any_device=any_device
                                        filtered=filtered
                                        q=q
                                    />
                                }
                                .into_any(),
                                MonthlyBody::Calendar { weeks, truncated } => view! {
                                    <LichTuan year=year month=month weeks=weeks truncated=truncated />
                                }
                                .into_any(),
                            };
                            view! {
                                <NutTrangThai counts=counts active=filter.status q=q path=PATH />
                                {main}
                            }
                            .into_any()
                        }
                        Ok(None) => view! {
                            <p class="m-0 text-sm text-ui-ink-3">"Bạn không có quyền xem trang này."</p>
                        }
                        .into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được lịch tháng." message=e.to_string() /> }.into_any()
                        }
                    }
                })}
            </Transition>
        </div>
    }
}
