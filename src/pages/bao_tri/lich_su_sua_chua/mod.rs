//! Maintenance > repair history (`/maintenance/repairs`, view only): the year, month, Loại, Nhóm and the page live on the
//! URL (F5 and shared links keep them). This file only assembles; each block has its own file and receives plain values.
//!
//! Hydrate rule (knowledge): exactly two Resources, both created here at the top of the component, before any `.await`.
//! `options` has a constant source (read directly in `Suspend`); `data` follows the URL (read inside `Transition` +
//! `move || Suspend`). The blocks below are plain components (no Resource, no `Memo`).

mod bang;
mod bo_loc;
mod the;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::api::export::repair_page_query;
use crate::api::plan::{PlanQuery, PlanStatus};
use crate::api::repair_history::{repair_filter_options, repair_page};
use crate::components::equipment_table::ErrorNotice;
use crate::components::ui::ExportButtons;
use crate::pages::bao_tri::ke_hoach_chung::chon_nam::{ChonNam, ChonNamPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::{go_to, use_plan_query};
use crate::state::UserContext;
use bang::{BangSuaChua, SuaChuaSkeleton};
use bo_loc::{cleared, BoLocSuaChua, BoLocSuaChuaPlaceholder};

/// Path of this page, used by every block that rewrites the URL.
pub(crate) const PATH: &str = "/maintenance/repairs";

/// The page ignores the plan pills and the view mode: drop them so they never stick on the URL or refetch the page.
pub(crate) fn page_query(q: PlanQuery) -> PlanQuery {
    PlanQuery { status: PlanStatus::All, calendar: false, ..q }
}

#[component]
pub fn LichSuSuaChuaPage() -> impl IntoView {
    let q = use_plan_query();
    let user = expect_context::<UserContext>();
    // Constant source: groups, types, year list.
    let options = Resource::new(|| (), |_| repair_filter_options());
    // Source = URL: refetch (HTTP) when any filter, the year or the page changes.
    let data = Resource::new(move || page_query(q.get()), repair_page);
    let export_query = Signal::derive(move || repair_page_query(&q.get()));
    let navigate = use_navigate();
    let clear_phone = move |_| go_to(&navigate, PATH, &cleared(&q.get_untracked()));

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-2.5">
            // Phone: title / filter grid 2x2 / [Clear | Export]. Desktop: one wrapping row; `order-*` puts the right
            // group (Năm, Export) last.
            <header class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 gap-y-2 md:flex md:flex-wrap md:justify-between md:gap-x-3">
                <h1 class="m-0 whitespace-nowrap text-xl font-bold md:order-1 md:text-[28px]">"Lịch sử sửa chữa"</h1>
                <div class="contents md:order-3 md:flex md:flex-wrap md:items-center md:gap-2">
                    <div class="hidden md:block">
                        <Suspense fallback=|| view! { <ChonNamPlaceholder /> }>
                            {Suspend::new(async move {
                                match options.await {
                                    Ok(o) => view! { <ChonNam years=o.years today_year=o.today_year q=q path=PATH /> }.into_any(),
                                    Err(_) => view! { <ChonNamPlaceholder /> }.into_any(),
                                }
                            })}
                        </Suspense>
                    </div>
                    <div class="hidden md:block">
                        <ExportButtons dataset="repairs" query=export_query />
                    </div>
                </div>
                <Suspense fallback=|| view! { <BoLocSuaChuaPlaceholder /> }>
                    {Suspend::new(async move {
                        match options.await {
                            Ok(o) => view! {
                                <BoLocSuaChua types=o.types groups=o.groups years=o.years today_year=o.today_year q=q />
                            }
                            .into_any(),
                            Err(_) => view! { <BoLocSuaChuaPlaceholder /> }.into_any(),
                        }
                    })}
                </Suspense>
                <div class="col-span-2 flex items-center justify-between gap-2 md:hidden">
                    <button
                        type="button"
                        class="h-9 whitespace-nowrap bg-transparent px-1 text-[13px] text-ui-ink-3 underline"
                        on:click=clear_phone
                    >
                        "Xóa bộ lọc"
                    </button>
                    <ExportButtons dataset="repairs" query=export_query />
                </div>
            </header>
            // Transition keeps the previous table on screen while the next one loads. The source follows the URL, so the
            // closure form is required; the blocks inside are plain components (no Resource of their own).
            <Transition fallback=|| view! { <SuaChuaSkeleton /> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(d)) => view! { <BangSuaChua data=d q=q /> }.into_any(),
                        Ok(None) => view! {
                            <p class="m-0 text-sm text-ui-ink-3">"Bạn không có quyền xem trang này."</p>
                        }
                        .into_any(),
                        // Only an Admin sees the error frame; everyone else gets an empty area (Tuấn msg 20922).
                        Err(e) => match user.0.await {
                            Ok(Some(u)) if u.role == "ADMIN" => view! {
                                <ErrorNotice title="Không tải được Lịch sử sửa chữa." message=e.to_string() />
                            }
                            .into_any(),
                            _ => ().into_any(),
                        },
                    }
                })}
            </Transition>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_query_drops_plan_only_fields() {
        let q = PlanQuery { status: PlanStatus::Overdue, calendar: true, nam: Some(2025), page: 2, ..Default::default() };
        let p = page_query(q);
        assert_eq!((p.status, p.calendar, p.nam, p.page), (PlanStatus::All, false, Some(2025), 2));
    }
}
