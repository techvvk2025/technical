//! Maintenance > annual plan (`/maintenance/annual`): the year, Loại, Nhóm, the status pill and the page live on the URL
//! (F5 and shared links keep them). This file only assembles; each block has its own file and receives plain values.
//!
//! Hydrate rule (knowledge): exactly two Resources, both created here at the top of the component. `options` has a
//! constant source (read directly in `Suspend`); `data` follows the URL (read inside `Transition` + `move || Suspend`).
//! The blocks below are plain components.

mod bang;

use leptos::prelude::*;

use crate::api::annual::{annual_filter_options, annual_page};
use crate::api::export::annual_query;
use crate::components::ui::{errors_visible, ExportButtons, LoadError};
use crate::state::UserContext;
use crate::pages::bao_tri::ke_hoach_chung::chon_nam::{ChonNam, ChonNamPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::bo_loc::{BoLocKeHoach, BoLocPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::nut_trang_thai::NutTrangThai;
use crate::pages::bao_tri::ke_hoach_chung::use_plan_query;
use bang::{BangKeHoachNam, KeHoachSkeleton};

/// Path of this page, used by every block that rewrites the URL.
pub(crate) const PATH: &str = "/maintenance/annual";

#[component]
pub fn KeHoachNamPage() -> impl IntoView {
    let q = use_plan_query();
    let user = expect_context::<UserContext>();
    // Constant source: groups, types, year list, today.
    let options = Resource::new(|| (), |_| annual_filter_options());
    // Source = URL: refetch (HTTP) when any filter, the year or the page changes.
    let data = Resource::new(move || q.get(), annual_page);
    let export_query = Signal::derive(move || annual_query(&q.get()));

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-2.5">
            // Phone: [title | Năm] / filter grid / Export on the right. Desktop: one wrapping row, `order-*` keeps
            // title, filters, [Năm + Export].
            <header class="dau-co-dinh grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 gap-y-2 md:flex md:flex-wrap md:justify-between md:gap-x-3">
                <h1 class="m-0 whitespace-nowrap text-xl font-bold md:order-1 md:text-[1.75rem]">"Kế hoạch bảo trì năm"</h1>
                <Transition fallback=|| view! { <BoLocPlaceholder /> }>
                    {move || Suspend::new(async move {
                        match data.await {
                            Ok(Some(d)) => view! { <BoLocKeHoach types=d.facets.types groups=d.facets.groups q=q path=PATH /> }.into_any(),
                            _ => view! { <BoLocPlaceholder /> }.into_any(),
                        }
                    })}
                </Transition>
                <div class="contents md:order-3 md:flex md:flex-wrap md:items-center md:gap-2">
                    <Suspense fallback=|| view! { <ChonNamPlaceholder /> }>
                        {Suspend::new(async move {
                            match options.await {
                                Ok(o) => view! { <ChonNam years=o.years today_year=o.today_year q=q path=PATH /> }.into_any(),
                                Err(_) => view! { <ChonNamPlaceholder /> }.into_any(),
                            }
                        })}
                    </Suspense>
                    <div class="order-5 col-span-2 flex justify-end md:order-none md:col-auto">
                        <ExportButtons dataset="annual" query=export_query />
                    </div>
                </div>
            </header>
            // Transition keeps the previous table on screen while the next one loads. The source follows the URL, so the
            // closure form is required; the blocks inside are plain components (no Resource of their own).
            <Transition fallback=|| view! { <KeHoachSkeleton /> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(d)) => view! {
                            <NutTrangThai counts=d.counts active=d.filter.status q=q path=PATH upcoming=true />
                            <BangKeHoachNam data=d q=q />
                        }
                        .into_any(),
                        Ok(None) => view! {
                            <p class="m-0 text-sm text-ui-ink-3">"Bạn không có quyền xem trang này."</p>
                        }
                        .into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được kế hoạch năm." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
        </div>
    }
}
