//! Tab "Cài đặt ứng dụng" (Quản trị): four app tabs chosen by `?o=`, an app row, the feature table, exceptions and
//! "Xem thử như…". One file per card/dialog. No server function or rule changed; this is display only.
//!
//! Hydration: every Resource is created here in the body (never after an `.await`); the pieces built after `.await`
//! are pure components that receive loaded values and `Copy` handles.

mod bang_tinh_nang;
mod chon_bo_phan;
mod chung;
mod dau_trang;
mod hang_ung_dung;
mod khoi_dien_thoai;
mod ngoai_le;
mod nguoi_nhan;
mod o_ung_dung;
mod theo_mua;
mod thu_tu;
mod xem_thu;

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use self::bang_tinh_nang::BangTinhNang;
use self::chung::{Actions, ScopeData};
use self::dau_trang::DauTrang;
use self::hang_ung_dung::HangUngDung;
use self::khoi_dien_thoai::KhoiDienThoai;
use self::o_ung_dung::OUngDung;
use self::thu_tu::{o_from_search, rows_for, AppTab};
use self::xem_thu::XemThu;
use crate::api::apps::{list_apps_admin, list_feature_overrides, preview_features_of, AppAdminItem};
use crate::api::departments::list_departments;
use crate::api::settings::list_accounts;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::state::AppsContext;

#[component]
pub fn AppsPanel() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| list_apps_admin());
    // Departments, exceptions and accounts for the department boxes, exception dialogs and the preview
    let scope = Resource::new(
        move || version.get(),
        |_| async {
            ScopeData {
                departments: list_departments().await.unwrap_or_default(),
                overrides: list_feature_overrides().await.unwrap_or_default(),
                accounts: list_accounts().await.unwrap_or_default(),
                nhan: crate::api::bong_bong::bong_bong_nguoi_nhan().await.unwrap_or_default(),
            }
        },
    );
    // "Xem thử như…": the chosen person (empty = none) and the result for that person
    let person = RwSignal::new(String::new());
    let preview = Resource::new(
        move || (person.get(), version.get()),
        |(id, _)| async move {
            if id.is_empty() {
                Ok(None)
            } else {
                preview_features_of(id).await.map(Some)
            }
        },
    );
    // Router-level handle (Copy); parsed when read, no Memo
    let search = use_location().search;
    let toasts = expect_context::<Toasts>();
    let apps_ctx = expect_context::<AppsContext>();
    // After each change reload this tab and the menu/hub that share the app list
    let on_changed = Callback::new(move |_: ()| {
        version.update(|v| *v += 1);
        apps_ctx.0.refetch();
    });
    let actions = Actions { toasts, on_changed };

    view! {
        <div class="flex flex-col gap-2.5">
            <Transition fallback=move || view! { <DauTrang accounts=Vec::new() person=person /> }>
                {move || Suspend::new(async move {
                    let data = scope.await;
                    view! { <DauTrang accounts=data.accounts person=person /> }
                })}
            </Transition>
            <theo_mua::TheoMua />
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    let keys = preview.await;
                    match keys {
                        Ok(Some(keys)) => {
                            let items = list.await;
                            let data = scope.await;
                            match items {
                                Ok(items) => view! { <XemThu apps=items scope=data person=person keys=keys /> }.into_any(),
                                Err(_) => ().into_any(),
                            }
                        }
                        Ok(None) => ().into_any(),
                        Err(e) => view! { <ErrorNotice title="Không xem thử được." message=crate::components::ui::err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    let tab = o_from_search(&search.get());
                    Suspend::new(async move {
                        let items = list.await;
                        let data = scope.await;
                        match items {
                            Ok(items) => view! { <NoiDung tab=tab items=items scope=data actions=actions /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được danh sách ứng dụng." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })
                }}
            </Transition>
            // MAINTENANCE REQUIRED: ô chọn bộ phận kỹ thuật (ngoài khối `.await` ở trên vì có Resource riêng)
            {move || (o_from_search(&search.get()) == AppTab::Mr).then(|| view! { <crate::sua_chua::ui::TechDepartmentBox /> })}
            {move || (o_from_search(&search.get()) == AppTab::BaoTri).then(|| view! { <crate::sua_chua::ui::SupportDepartmentBox /> })}
        </div>
    }
}

/// App tabs + the chosen app's row, table and phone blocks (pure component).
#[component]
fn NoiDung(tab: AppTab, items: Vec<AppAdminItem>, scope: ScopeData, actions: Actions) -> impl IntoView {
    let tabs = view! { <OUngDung tab=tab items=items.clone() /> };
    let Some(app) = items.into_iter().find(|a| a.key == tab.app_key()) else {
        return view! { {tabs} }.into_any();
    };
    let lines = rows_for(&app.key, &app.features);
    let app_on = app.enabled;
    view! {
        {tabs}
        <div class="flex flex-col gap-2 md:gap-0">
            <HangUngDung tab=tab item=app scope=scope.clone() actions=actions />
            <BangTinhNang lines=lines.clone() scope=scope.clone() app_on=app_on actions=actions />
            <KhoiDienThoai lines=lines scope=scope app_on=app_on actions=actions />
        </div>
    }
    .into_any()
}
