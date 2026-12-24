//! Maintenance > repair history (`/maintenance/repairs`): the year, month, Loại, Nhóm and the page live on the URL (F5
//! and shared links keep them). "+ Thêm lần sửa chữa" and Xóa follow "Sửa chữa thiết bị" / "Xóa lần sửa chữa" in Cài đặt
//! ứng dụng (1b 2a 3a 4a). This file only assembles; each block has its own file and receives plain values.
//!
//! Hydrate rule (knowledge): exactly three Resources, all created here at the top of the component, before any
//! `.await`. `options` has a constant source (read directly in `Suspend`); `data` follows the URL (read inside
//! `Transition` + `move || Suspend`); `devices` follows the dialog open flag and calls the server only while the add
//! dialog is open. The blocks below are plain components (no Resource, no `Memo`).

mod bang;
mod bo_loc;
mod form_sua_chua;
mod the;
mod xoa;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::api::auth::CurrentUser;
use crate::api::export::repair_page_query;
use crate::api::plan::{PlanQuery, PlanStatus};
use crate::api::repair_history::{repair_device_options, repair_filter_options, repair_page, RepairHistoryItem};
use crate::components::ui::{errors_visible, ExportButtons, LoadError};
use crate::pages::bao_tri::ke_hoach_chung::chon_nam::{ChonNam, ChonNamPlaceholder};
use crate::pages::bao_tri::ke_hoach_chung::{go_to, use_plan_query};
use crate::state::{FeaturesContext, UserContext};
use bang::{BangSuaChua, SuaChuaSkeleton};
use bo_loc::{cleared, BoLocSuaChua, BoLocSuaChuaPlaceholder};
use form_sua_chua::{FormSuaChua, FormSuaChuaDangTai};
use xoa::XoaLanSuaChua;

/// Path of this page, used by every block that rewrites the URL.
pub(crate) const PATH: &str = "/maintenance/repairs";

/// The page ignores the plan pills and the view mode: drop them so they never stick on the URL or refetch the page.
pub(crate) fn page_query(q: PlanQuery) -> PlanQuery {
    PlanQuery { status: PlanStatus::All, calendar: false, ..q }
}

/// Only decides whether the Add button shows (1b: the "Sửa chữa thiết bị" row, any role it is on for); the server checks
/// the permission on every write. The Delete column follows `RepairPageData::can_delete` (decided by the server).
pub(crate) fn can_add_repair(
    user: &Result<Option<CurrentUser>, ServerFnError>,
    features: &Result<Vec<String>, ServerFnError>,
) -> bool {
    matches!(user, Ok(Some(_))) && matches!(features, Ok(list) if list.iter().any(|k| k == "maintenance.repair_add"))
}

#[component]
pub fn LichSuSuaChuaPage() -> impl IntoView {
    let q = use_plan_query();
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    // Constant source: year list.
    let options = Resource::new(|| (), |_| repair_filter_options());
    // Source = URL: refetch (HTTP) when any filter, the year or the page changes.
    let data = Resource::new(move || page_query(q.get()), repair_page);
    let adding = RwSignal::new(false);
    let deleting = RwSignal::new(None::<RepairHistoryItem>);
    // Only calls the server while the add dialog is open (SSR: `adding` is false).
    let devices = Resource::new(
        move || adding.get(),
        |open| async move {
            if open {
                repair_device_options().await
            } else {
                Ok(Vec::new())
            }
        },
    );
    let export_query = Signal::derive(move || repair_page_query(&q.get()));
    let on_delete = Callback::new(move |item: RepairHistoryItem| deleting.set(Some(item)));
    let navigate = use_navigate();
    let navigate_after_delete = use_navigate();
    let clear_phone = move |_| go_to(&navigate, PATH, &cleared(&q.get_untracked()));

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-2.5">
            // Phone: [title | Add] / filter grid 2x2 / [Clear | Export]. Desktop: one wrapping row; `order-*` puts the
            // right group (Năm, Export, Add) last.
            <header class="dau-co-dinh grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 gap-y-2 md:flex md:flex-wrap md:justify-between md:gap-x-3">
                <h1 class="m-0 whitespace-nowrap text-xl font-bold md:order-1 md:text-[1.75rem]">"Lịch sử sửa chữa"</h1>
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
                    <Suspense fallback=|| ()>
                        {Suspend::new(async move {
                            let u = user.0.await;
                            let f = features.0.await;
                            can_add_repair(&u, &f)
                                .then(|| {
                                    view! {
                                        <button
                                            type="button"
                                            class="flex h-[2.375rem] items-center justify-center gap-1.5 whitespace-nowrap rounded-lg bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface md:h-10 md:rounded-[10px] md:px-4 md:text-sm"
                                            on:click=move |_| adding.set(true)
                                        >
                                            <span class="text-base leading-none" aria-hidden="true">"+"</span>
                                            "Thêm lần sửa chữa"
                                        </button>
                                    }
                                })
                        })}
                    </Suspense>
                </div>
                // The box values follow the URL filter (conditional filters): they ride in `data`, like the plan pages.
                <Transition fallback=|| view! { <BoLocSuaChuaPlaceholder /> }>
                    {move || Suspend::new(async move {
                        match (data.await, options.await) {
                            (Ok(Some(d)), Ok(o)) => view! {
                                <BoLocSuaChua facets=d.facets years=o.years today_year=o.today_year q=q />
                            }
                            .into_any(),
                            _ => view! { <BoLocSuaChuaPlaceholder /> }.into_any(),
                        }
                    })}
                </Transition>
                <div class="col-span-2 flex items-center justify-between gap-2 md:hidden">
                    <button
                        type="button"
                        class="h-9 whitespace-nowrap bg-transparent px-1 text-[0.8125rem] text-ui-ink-3 underline"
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
                        Ok(Some(d)) => view! { <BangSuaChua data=d q=q on_delete=on_delete /> }.into_any(),
                        Ok(None) => view! {
                            <p class="m-0 text-sm text-ui-ink-3">"Bạn không có quyền xem trang này."</p>
                        }
                        .into_any(),
                        // Only an Admin sees the error frame; everyone else gets an empty area (Tuấn msg 20922).
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được Lịch sử sửa chữa." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            // Dialogs open by click only (never in the server HTML); read inside Suspense to keep the Console clean.
            // The add form is built once, after the device list arrived (a plain component: no Resource, no inner
            // Suspense), and only in the browser: `adding` is false in the server HTML.
            <Suspense fallback=|| ()>
                {move || {
                    adding.get().then(|| {
                        view! {
                            <Suspense fallback=move || view! { <FormSuaChuaDangTai on_close=Callback::new(move |_| adding.set(false)) /> }>
                                {Suspend::new(async move {
                                    let loaded = devices.await;
                                    let load_failed = loaded.is_err();
                                    let list = loaded.unwrap_or_default();
                                    let entered_by = user.0.await.ok().flatten().map(|u| u.full_name).unwrap_or_default();
                                    let today = data
                                        .get_untracked()
                                        .and_then(|r| r.ok())
                                        .flatten()
                                        .map(|d| d.today)
                                        .filter(|t| !t.is_empty());
                                    view! {
                                        <FormSuaChua
                                            devices=list
                                            load_failed=load_failed
                                            today=today
                                            entered_by=entered_by
                                            on_close=Callback::new(move |_| adding.set(false))
                                            on_saved=Callback::new(move |_| {
                                                adding.set(false);
                                                data.refetch();
                                            })
                                        />
                                    }
                                })}
                            </Suspense>
                        }
                    })
                }}
            </Suspense>
            <Suspense fallback=|| ()>
                {move || {
                    deleting
                        .get()
                        .map(|item| {
                            let navigate_after_delete = navigate_after_delete.clone();
                            view! {
                                <XoaLanSuaChua
                                    item=item
                                    on_close=Callback::new(move |_| deleting.set(None))
                                    on_deleted=Callback::new(move |_| {
                                        deleting.set(None);
                                        // The last row of the last page went away: the server shows the previous page, so
                                        // put that page on the URL too (changing the URL refetches by itself).
                                        let last_row_of_page = data
                                            .get_untracked()
                                            .and_then(|r| r.ok())
                                            .flatten()
                                            .is_some_and(|d| d.items.len() == 1 && d.page > 1);
                                        let mut f = q.get_untracked();
                                        if last_row_of_page && f.page > 1 {
                                            f.page -= 1;
                                            go_to(&navigate_after_delete, PATH, &f);
                                        } else {
                                            data.refetch();
                                        }
                                    })
                                />
                            }
                        })
                }}
            </Suspense>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(role: &str) -> Result<Option<CurrentUser>, ServerFnError> {
        Ok(Some(CurrentUser { username: "u".into(), full_name: "U".into(), role: role.into(), must_change_password: false, card_order: Vec::new(), season_off: false, xem_thu: false }))
    }

    fn features(keys: &[&str]) -> Result<Vec<String>, ServerFnError> {
        Ok(keys.iter().map(|k| k.to_string()).collect())
    }

    #[test]
    fn add_follows_the_feature_key_for_every_role() {
        let on = features(&["maintenance.repairs", "maintenance.repair_add"]);
        let view_only = features(&["maintenance.repairs", "maintenance.repair_delete"]);
        for role in ["ADMIN", "EDITOR", "VIEWER"] {
            assert!(can_add_repair(&user(role), &on), "{role}");
            assert!(!can_add_repair(&user(role), &view_only), "{role}");
        }
        assert!(!can_add_repair(&Ok(None), &on));
    }

    #[test]
    fn page_query_drops_plan_only_fields() {
        let q = PlanQuery { status: PlanStatus::Overdue, calendar: true, nam: Some(2025), page: 2, ..Default::default() };
        let p = page_query(q);
        assert_eq!((p.status, p.calendar, p.nam, p.page), (PlanStatus::All, false, Some(2025), 2));
    }
}
