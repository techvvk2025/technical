//! Maintenance › equipment list (`/equipment`): filters, sort and page live on the URL (F5 and shared links keep
//! them). This file only assembles; each block has its own file and receives plain values.

pub mod an_thiet_bi;
mod bang;
mod bo_loc;
pub mod form_thiet_bi;
mod xem_nhanh;

use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::params::ParamsMap;
use leptos_router::NavigateOptions;

use crate::api::equipment::{
    equipment_filter_options, get_equipment_detail, list_equipment, EquipmentDetail, EquipmentFilter, EquipmentInput,
};
use crate::api::export::equipment_query;
use crate::api::auth::CurrentUser;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, ExportButtons, LoadError};
use crate::state::{FeaturesContext, UserContext};
use bang::{BangSkeleton, BangThietBi};
use bo_loc::{BoLoc, BoLocPlaceholder, XoaBoLoc};
use form_thiet_bi::{FormMode, FormThietBi};

/// Copy handle on the router's decoded query. Deliberately not a `Memo` created here: a Memo owned by this component
/// and read later from async/Suspense code panics once the component is disposed (knowledge: hydrate, TASK-121).
/// This holds the router's long-lived signal and builds the filter on every read.
#[derive(Clone, Copy)]
pub(crate) struct EquipmentQueryHandle {
    query: Memo<ParamsMap>,
}

impl EquipmentQueryHandle {
    /// Tracked read (views, Resource sources).
    pub fn get(&self) -> EquipmentFilter {
        self.query.with(|q| EquipmentFilter::from_params(|k| q.get(k)))
    }

    /// Untracked read (event handlers).
    pub fn get_untracked(&self) -> EquipmentFilter {
        self.query.with_untracked(|q| EquipmentFilter::from_params(|k| q.get(k)))
    }
}

pub(crate) fn use_equipment_query() -> EquipmentQueryHandle {
    EquipmentQueryHandle { query: use_location().query }
}

/// Replaces the URL (no new history entry, no scroll): the list Resource refetches, the page does not reload.
pub(crate) fn go_to(navigate: &impl Fn(&str, NavigateOptions), f: &EquipmentFilter) {
    let url = format!("/equipment{}", f.to_search());
    navigate(&url, NavigateOptions { replace: true, scroll: false, ..Default::default() });
}

/// "Xóa bộ lọc": the four filters and the page go away, the sort stays.
pub(crate) fn cleared(f: &EquipmentFilter) -> EquipmentFilter {
    EquipmentFilter { sort: f.sort.clone(), desc: f.desc, ..EquipmentFilter::default() }
}

/// Which write buttons of the equipment pages show. Only decides the display; the server checks the permission on every
/// write. Each button follows its own feature key (TASK-151): Add, Edit and Hide are separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct EquipmentPerms {
    pub add: bool,
    pub update: bool,
    pub hide: bool,
}

pub(crate) fn equipment_perms(
    user: &Result<Option<CurrentUser>, ServerFnError>,
    features: &Result<Vec<String>, ServerFnError>,
) -> EquipmentPerms {
    let is_editor = matches!(user, Ok(Some(u)) if u.can_edit());
    let has = |key: &str| is_editor && matches!(features, Ok(list) if list.iter().any(|k| k == key));
    EquipmentPerms {
        add: has("maintenance.equipment_add"),
        update: has("maintenance.equipment_update"),
        hide: has("maintenance.equipment_hide"),
    }
}

#[component]
pub fn ThietBiPage() -> impl IntoView {
    let q = use_equipment_query();
    // Constant source: the full groups/types for the Add dialog (the filter boxes use `rows.facets`).
    let options = Resource::new(|| (), |_| equipment_filter_options());
    // Source = URL: refetch (HTTP) when a filter, the sort or the page changes.
    // `moi` tăng sau khi sửa ngay trong danh sách.
    let moi = RwSignal::new(0u32);
    let rows = Resource::new(move || (q.get(), moi.get()), |(f, _)| list_equipment(f));
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();

    // Sửa ở dòng: đọc lại thiết bị lúc bấm, form cần số phiên bản mới nhất để phát hiện người khác vừa sửa
    let toasts = expect_context::<Toasts>();
    let dang_sua = RwSignal::new(None::<EquipmentDetail>);
    let mo_sua = Action::new(|code: &String| get_equipment_detail(code.clone()));
    Effect::new(move |_| match mo_sua.value().get() {
        Some(Ok(Some(d))) => dang_sua.set(Some(d)),
        Some(Ok(None)) => {
            toasts.push(false, "Thiết bị này không còn trong danh sách.");
            moi.update(|n| *n += 1);
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let on_sua = Callback::new(move |code: String| {
        mo_sua.dispatch(code);
    });

    let create_open = RwSignal::new(false);
    let created = RwSignal::new(None::<String>);
    let navigate = use_navigate();
    let go_detail = navigate.clone();
    // Added: open the new device's page
    Effect::new(move |_| {
        if let Some(code) = created.get() {
            go_detail(&format!("/equipment/{code}"), Default::default());
        }
    });
    let navigate_clear = navigate.clone();
    let clear_phone = move |_| go_to(&navigate_clear, &cleared(&q.get_untracked()));
    let export_query = Signal::derive(move || equipment_query(&q.get()));

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-2.5">
            // Phone: [title | Add] / filter grid / [Clear | Export]. Desktop: one wrapping row, `order-*` puts Export and Add last.
            <header class="dau-co-dinh grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 gap-y-2 md:flex md:flex-wrap md:justify-between md:gap-x-3">
                <h1 class="m-0 whitespace-nowrap text-xl font-bold md:order-1 md:text-[1.75rem]">"Danh sách thiết bị"</h1>
                // Desktop: Export + Add stay together (like the sample's right group); phone: only Add shows here (row 1).
                <div class="contents md:order-3 md:flex md:flex-wrap md:items-center md:gap-2">
                    <div class="hidden md:block">
                        <ExportButtons dataset="equipment" query=export_query />
                    </div>
                    <Suspense fallback=|| ()>
                        {Suspend::new(async move {
                            let u = user.0.await;
                            let f = features.0.await;
                            equipment_perms(&u, &f)
                                .add
                                .then(|| {
                                    view! {
                                        <button
                                            type="button"
                                            class="flex h-[2.375rem] items-center justify-center gap-1.5 whitespace-nowrap rounded-lg bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface md:h-10 md:rounded-[10px] md:px-4 md:text-sm"
                                            on:click=move |_| create_open.set(true)
                                        >
                                            <span class="text-base leading-none" aria-hidden="true">"+"</span>
                                            "Thêm thiết bị"
                                        </button>
                                    }
                                })
                        })}
                    </Suspense>
                </div>
                // The box values follow the URL filter (conditional filters, TASK-211): they ride in `rows`, so this block
                // is a Transition reading the same Resource as the table (no Resource of its own).
                <Transition fallback=|| view! { <BoLocPlaceholder /> }>
                    {move || Suspend::new(async move {
                        match rows.await {
                            Ok(d) => view! { <BoLoc options=d.facets q=q /> }.into_any(),
                            Err(_) => view! { <BoLocPlaceholder /> }.into_any(),
                        }
                    })}
                </Transition>
                <div class="col-span-2 flex items-center justify-between gap-2 md:hidden">
                    <XoaBoLoc on_click=Callback::new(clear_phone) phone=true />
                    <ExportButtons dataset="equipment" query=export_query />
                </div>
            </header>
            // Transition keeps the previous table on screen while the next one loads. Source follows the URL, so the
            // closure form is required; the table below is a plain component (no Resource of its own).
            <Transition fallback=|| view! { <BangSkeleton /> }>
                {move || Suspend::new(async move {
                    match rows.await {
                        Ok(d) => {
                            let can_update = equipment_perms(&user.0.await, &features.0.await).update;
                            view! { <BangThietBi data=d can_update=can_update on_sua=on_sua /> }.into_any()
                        }
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được danh sách thiết bị." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            // Read when the dialog opens: keep it under Suspense (hydrate rule)
            <Suspense fallback=|| ()>
                {move || {
                    create_open.get().then(|| {
                        let (groups, types) = options
                            .get_untracked()
                            .and_then(|r| r.ok())
                            .map(|o| (o.groups, o.types))
                            .unwrap_or_default();
                        let initial = EquipmentInput { frequency_label: "6 tháng".to_string(), ..Default::default() };
                        view! {
                            <FormThietBi
                                mode=FormMode::Create
                                initial=initial
                                groups=groups
                                types=types
                                on_close=Callback::new(move |_| create_open.set(false))
                                on_saved=Callback::new(move |code: String| {
                                    create_open.set(false);
                                    created.set(Some(code));
                                })
                            />
                        }
                    })
                }}
            </Suspense>
            <Suspense fallback=|| ()>
                {move || {
                    dang_sua.get().map(|d| {
                        let (groups, types) = options.get_untracked().and_then(|r| r.ok()).map(|o| (o.groups, o.types)).unwrap_or_default();
                        view! {
                            <FormThietBi
                                mode=FormMode::Edit { id: d.id.clone(), version: d.version }
                                initial=EquipmentInput::from(&d)
                                groups=groups
                                types=types
                                on_close=Callback::new(move |_| dang_sua.set(None))
                                on_saved=Callback::new(move |_: String| {
                                    dang_sua.set(None);
                                    moi.update(|n| *n += 1);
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
    fn each_button_follows_its_own_key() {
        let all = features(&["maintenance.equipment_add", "maintenance.equipment_update", "maintenance.equipment_hide"]);
        assert_eq!(equipment_perms(&user("EDITOR"), &all), EquipmentPerms { add: true, update: true, hide: true });
        let no_hide = features(&["maintenance.equipment_add", "maintenance.equipment_update"]);
        assert_eq!(equipment_perms(&user("EDITOR"), &no_hide), EquipmentPerms { add: true, update: true, hide: false });
        let update_only = features(&["maintenance.equipment_update"]);
        assert_eq!(equipment_perms(&user("ADMIN"), &update_only), EquipmentPerms { add: false, update: true, hide: false });
    }

    #[test]
    fn viewer_logged_out_and_old_key_get_nothing() {
        let all = features(&["maintenance.equipment_add", "maintenance.equipment_update", "maintenance.equipment_hide"]);
        assert_eq!(equipment_perms(&user("VIEWER"), &all), EquipmentPerms::default());
        assert_eq!(equipment_perms(&Ok(None), &all), EquipmentPerms::default());
        let old = features(&["maintenance.equipment_edit"]);
        assert_eq!(equipment_perms(&user("EDITOR"), &old), EquipmentPerms::default());
        assert_eq!(equipment_perms(&user("EDITOR"), &Err(ServerFnError::new("x"))), EquipmentPerms::default());
    }
}
