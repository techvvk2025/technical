//! Maintenance › device detail (`/equipment/:id`): header, Repair bar, Info + Plan, Maintenance history, Change history,
//! and the Edit / Hide dialogs. This file only assembles; every block is its own file and receives plain values
//! (except the maintenance history and the Repair bar, which own a Resource with a constant source).

mod dau_trang;
mod ke_hoach;
mod lich_su_bao_tri;
mod lich_su_thay_doi;
mod thong_tin;

use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_params_map};

use super::thiet_bi::an_thiet_bi::AnThietBi;
use super::thiet_bi::equipment_perms;
use super::thiet_bi::form_thiet_bi::{FormMode, FormThietBi};
use crate::api::sheet_sync::equipment_maintenance_log;
use crate::api::equipment::{equipment_filter_options, get_equipment_detail, EquipmentInput};
use crate::components::ui::{errors_visible, sees_errors, LoadError};
use crate::state::{FeaturesContext, UserContext};
use dau_trang::DauTrang;
use ke_hoach::KeHoach;
use lich_su_bao_tri::LichSuBaoTri;
use lich_su_thay_doi::LichSuThayDoi;
use thong_tin::ThongTin;

#[component]
pub fn ChiTietThietBiPage() -> impl IntoView {
    // The `:id` of the path is the device code. A new page instance per device, so the blocks that own a
    // constant-source Resource are created once per device.
    let params = use_params_map();
    view! {
        {move || {
            let code = params.with(|p| p.get("id").unwrap_or_default());
            view! { <ChiTiet code=code /> }
        }}
    }
}

#[component]
fn ChiTiet(code: String) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    // Bump to reload the detail after an edit
    let refresh = RwSignal::new(0u32);
    let detail = Resource::new(move || refresh.get(), {
        let code = code.clone();
        move |_| get_equipment_detail(code.clone())
    });
    // Maintenance log of this device: body-level Resource, constant source (code fixed per page instance).
    let log = Resource::new(|| (), {
        let code = code.clone();
        move |_| equipment_maintenance_log(code.clone())
    });
    // Groups + types for the Edit dialog
    let options = Resource::new(|| (), |_| equipment_filter_options());
    let edit_open = RwSignal::new(false);
    let hide_open = RwSignal::new(false);
    let navigate = use_navigate();

    view! {
        <div class="flex flex-col gap-2 text-ui-ink md:gap-3">
            <a href="/equipment" class="inline-flex min-h-7 items-center text-sm text-ui-accent no-underline md:text-[0.8125rem]">
                "← Danh sách thiết bị"
            </a>
            // Source follows `refresh`: closure form inside a Transition (keeps the old header while reloading).
            <Transition fallback=|| view! { <div class="h-20 animate-pulse rounded-xl bg-ui-line-soft" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let result = detail.await;
                    let u = user.0.await;
                    let f = features.0.await;
                    let perms = equipment_perms(&u, &f);
                    match result {
                        Ok(Some(d)) => view! {
                            <DauTrang
                                code=d.code
                                name=d.name
                                group_name=d.group_name
                                type_label=d.type_label
                                can_update=perms.update
                                can_hide=perms.hide
                                on_edit=Callback::new(move |_| edit_open.set(true))
                                on_hide=Callback::new(move |_| hide_open.set(true))
                            />
                        }
                        .into_any(),
                        Ok(None) => view! {
                            <div class="rounded-xl border border-dashed border-ui-line-strong bg-ui-surface p-10 text-center">
                                <p class="m-0 text-sm font-semibold">"Không tìm thấy thiết bị"</p>
                                <p class="m-0 mt-1 text-sm text-ui-muted">"Mã thiết bị không tồn tại, hoặc thiết bị đã bị ẩn."</p>
                                <a
                                    href="/equipment"
                                    class="mt-5 inline-flex h-10 items-center rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface no-underline"
                                >
                                    "Về danh sách thiết bị"
                                </a>
                            </div>
                        }
                        .into_any(),
                        Err(e) => view! {
                            <LoadError show=sees_errors(&u) title="Không tải được thiết bị." message=crate::components::ui::err_text(&e) />
                        }
                        .into_any(),
                    }
                })}
            </Transition>
            // Repair bar: its own Resource (source = device id, fixed for this page instance). Direct form, not a closure
            // (a closure would rebuild the child and its Resource on every reload).
            <Transition fallback=|| view! { <div class="h-[2.875rem] rounded-xl border border-ui-line bg-ui-surface"></div> }>
                {Suspend::new(async move {
                    match detail.await {
                        Ok(Some(d)) => view! { <crate::sua_chua::ui::DeviceRepairLinks equipment_id=d.id /> }.into_any(),
                        _ => ().into_any(),
                    }
                })}
            </Transition>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match detail.await {
                        Ok(Some(d)) => view! {
                            <div class="grid grid-cols-1 items-start gap-2 md:grid-cols-[1fr_2fr] md:gap-3">
                                <ThongTin
                                    group_name=d.group_name
                                    type_label=d.type_label
                                    location=d.location
                                    model_code=d.model_code
                                    frequency_label=d.frequency_label
                                />
                                <KeHoach plan=d.plan />
                            </div>
                        }
                        .into_any(),
                        _ => ().into_any(),
                    }
                })}
            </Transition>
            // Only built when the device loaded (a missing device or a load error shows just the header notice).
            // The log Resource is created in the body (above); here it is only awaited, never created.
            <Transition fallback=|| ()>
                {Suspend::new(async move {
                    match detail.await {
                        Ok(Some(_)) => {
                            let log = log.await;
                            // Only a failed log needs the user (Admin-only error text).
                            let show = if log.is_err() { errors_visible(user).await } else { false };
                            view! { <LichSuBaoTri log=log show_errors=show /> }.into_any()
                        }
                        _ => ().into_any(),
                    }
                })}
            </Transition>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    match detail.await {
                        Ok(Some(d)) => view! { <LichSuThayDoi history=d.history /> }.into_any(),
                        _ => ().into_any(),
                    }
                })}
            </Transition>
            // Dialogs: built on click; the values are taken once when they open (hydrate rule: under Suspense)
            <Suspense fallback=|| ()>
                {move || {
                    edit_open.get().then(|| {
                        let Some(Ok(Some(d))) = detail.get_untracked() else {
                            return ().into_any();
                        };
                        let (groups, types) = options
                            .get_untracked()
                            .and_then(|r| r.ok())
                            .map(|o| (o.groups, o.types))
                            .unwrap_or_default();
                        let initial = EquipmentInput {
                            code: d.code.clone(),
                            name: d.name.clone(),
                            group: d.group_name.clone(),
                            type_label: d.type_label.clone().unwrap_or_default(),
                            location: d.location.clone().unwrap_or_default(),
                            model_code: d.model_code.clone().unwrap_or_default(),
                            frequency_label: d.frequency_label.clone(),
                        };
                        view! {
                            <FormThietBi
                                mode=FormMode::Edit { id: d.id, version: d.version }
                                initial=initial
                                groups=groups
                                types=types
                                on_close=Callback::new(move |_| edit_open.set(false))
                                on_saved=Callback::new(move |_code: String| {
                                    edit_open.set(false);
                                    refresh.update(|n| *n += 1);
                                })
                            />
                        }
                        .into_any()
                    })
                }}
            </Suspense>
            <Suspense fallback=|| ()>
                {move || {
                    let navigate = navigate.clone();
                    hide_open.get().then(|| {
                        let Some(Ok(Some(d))) = detail.get_untracked() else {
                            return ().into_any();
                        };
                        view! {
                            <AnThietBi
                                id=d.id
                                version=d.version
                                code=d.code
                                name=d.name
                                group_name=d.group_name
                                type_label=d.type_label
                                location=d.location
                                on_close=Callback::new(move |_| hide_open.set(false))
                                on_hidden=Callback::new(move |_| {
                                    hide_open.set(false);
                                    navigate("/equipment", Default::default());
                                })
                            />
                        }
                        .into_any()
                    })
                }}
            </Suspense>
        </div>
    }
}
