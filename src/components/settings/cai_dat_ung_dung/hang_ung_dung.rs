//! App row above the feature table: name · "Được dùng" (two roles) · Bộ phận (set for every feature of the app at once)
//! · on/off switch of the whole app. There is no department limit stored at app level; the box here is a bulk action.

use leptos::prelude::*;

use super::chon_bo_phan::ChonBoPhan;
use super::chung::{next_roles, Actions, ScopeData, Switch, CHECK_CLASS};
use super::nguoi_nhan::NutNguoiNhan;
use super::thu_tu::{dept_summary, AppTab};
use crate::api::apps::{set_app_enabled, set_app_roles, set_feature_departments, AppAdminItem};
use crate::api::equipment::MutationResult;

#[component]
pub(super) fn HangUngDung(tab: AppTab, item: AppAdminItem, scope: ScopeData, actions: Actions) -> impl IntoView {
    let busy = RwSignal::new(false);
    let key = item.key.clone();
    let enabled = item.enabled;
    let roles = item.allowed_roles.clone();

    let role_box = |role: &'static str, label: &'static str| {
        let checked = roles.iter().any(|r| r == role);
        let key = key.clone();
        let roles = roles.clone();
        view! {
            <label class="flex items-center gap-1">
                <input
                    type="checkbox"
                    class=CHECK_CLASS
                    prop:checked=checked
                    disabled=move || busy.get()
                    on:change=move |ev| {
                        let next = next_roles(&roles, role, event_target_checked(&ev));
                        let key = key.clone();
                        actions.run(busy, async move { set_app_roles(key, next).await });
                    }
                />
                {label}
            </label>
        }
    };

    // Bulk department box: every feature of the app that is not "Chỉ Admin" (hidden rows included)
    let bulk: Vec<_> = item.features.iter().filter(|f| f.min_role != "ADMIN").cloned().collect();
    let lists: Vec<Option<Vec<String>>> = bulk.iter().map(|f| f.departments.clone()).collect();
    let label = dept_summary(&lists, &scope.departments);
    let initial = match lists.first() {
        Some(first) if lists.iter().all(|l| l == first) => first.clone(),
        Some(_) => Some(Vec::new()),
        None => None,
    };
    let keys: Vec<String> = bulk.iter().map(|f| f.key.clone()).collect();
    let app_name = tab.label();
    let on_save = Callback::new(move |(ids, all): (Vec<String>, bool)| {
        let keys = keys.clone();
        actions.run(busy, async move {
            let total = keys.len();
            for k in keys {
                let r = set_feature_departments(k, ids.clone(), all).await?;
                if !r.ok {
                    return Ok(r);
                }
            }
            Ok(MutationResult {
                ok: true,
                message: format!("Đã đặt bộ phận được dùng cho {total} tính năng của {app_name}"),
                code: String::new(),
            })
        });
    });

    let nhan = scope.nhan.iter().find(|n| n.app == key).cloned();
    let scope_nhan = scope.clone();
    let toggle_key = key.clone();
    let on_toggle = Callback::new(move |_| {
        let key = toggle_key.clone();
        actions.run(busy, async move { set_app_enabled(key, !enabled).await });
    });

    view! {
        <div class="flex flex-wrap items-center justify-between gap-x-3.5 gap-y-2 rounded-xl border border-ui-line bg-[#faf9f6] px-3 py-2.5 md:rounded-b-none">
            <span class="text-[0.9375rem] font-bold md:text-base">{app_name}</span>
            <div class="flex flex-wrap items-center gap-x-3.5 gap-y-2 text-[0.8125rem]">
                <span class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <span class="text-ui-muted">"Được dùng"</span>
                    {role_box("EDITOR", "Người quản trị")}
                    {role_box("VIEWER", "Người theo dõi")}
                </span>
                <span class="flex items-center gap-1.5">
                    <span class="text-ui-muted">"Bộ phận"</span>
                    <ChonBoPhan label=label departments=scope.departments.clone() initial=initial busy=busy on_save=on_save align_end=true />
                </span>
                {nhan.map(|n| view! {
                    <span class="flex items-center gap-1.5">
                        <span class="text-ui-muted">"Thông báo"</span>
                        <NutNguoiNhan ten=app_name nhan=n scope=scope_nhan busy=busy actions=actions />
                    </span>
                })}
                <span class="flex items-center gap-1.5">
                    <span class="text-ui-muted">{if enabled { "Đang bật" } else { "Đang tắt" }}</span>
                    <Switch on=enabled busy=busy on_click=on_toggle label=format!("Bật/tắt {app_name}") />
                </span>
            </div>
        </div>
    }
}
