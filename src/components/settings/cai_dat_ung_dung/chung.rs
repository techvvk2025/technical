//! Shared classes, data and small pieces used by both the desktop table and the phone blocks.

use std::future::Future;

use leptos::prelude::*;

use crate::api::apps::{set_feature_departments, set_feature_enabled, set_feature_roles, FeatureAdminItem, OverrideItem};
use crate::api::departments::DepartmentItem;
use crate::api::equipment::MutationResult;
use crate::api::settings::AccountItem;
use crate::components::toast::Toasts;

pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

pub(super) const SMALL_BUTTON_CLASS: &str = "min-h-[1.875rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink-3 hover:bg-ui-chip-soft disabled:opacity-60";
pub(super) const CANCEL_CLASS: &str = "min-h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft";
pub(super) const SUBMIT_CLASS: &str = "min-h-10 rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const CHECK_CLASS: &str = "size-4 accent-ui-accent-2";

/// Data shared by every row: departments, per-person exceptions and accounts.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ScopeData {
    pub departments: Vec<DepartmentItem>,
    pub overrides: Vec<OverrideItem>,
    pub accounts: Vec<AccountItem>,
    /// Người nhận bong bóng thông báo của từng ứng dụng
    pub nhan: Vec<crate::api::bong_bong::NguoiNhan>,
}

/// Everything an action needs after the server answers: the toast handle and the "reload table + menu" callback.
#[derive(Clone, Copy)]
pub(super) struct Actions {
    pub toasts: Toasts,
    pub on_changed: Callback<()>,
}

impl Actions {
    /// Runs one server call, shows its message, then reloads. `busy` is true meanwhile.
    pub fn run<F>(self, busy: RwSignal<bool>, fut: F)
    where
        F: Future<Output = Result<MutationResult, ServerFnError>> + 'static,
    {
        busy.set(true);
        leptos::task::spawn_local(async move {
            match fut.await {
                Ok(r) => {
                    self.toasts.push(r.ok, r.message);
                    self.on_changed.run(());
                }
                Err(_) => {
                    self.toasts.push(false, NETWORK_ERROR);
                    // A bulk call (app row) may have saved some keys before the network dropped: reload so the table
                    // shows the real state (RV-1-03, TASK-150).
                    self.on_changed.run(());
                }
            }
            busy.set(false);
        });
    }
}

/// New list of allowed roles after (un)ticking one role.
pub fn next_roles(current: &[String], role: &str, on: bool) -> Vec<String> {
    let mut next: Vec<String> = current.iter().filter(|r| *r != role).cloned().collect();
    if on {
        next.push(role.to_string());
    }
    next
}

/// On/off switch (44 x 24, or 40 x 22 when `small`).
#[component]
pub(super) fn Switch(
    on: bool,
    busy: RwSignal<bool>,
    on_click: Callback<()>,
    #[prop(into)] label: String,
    #[prop(optional)] small: bool,
) -> impl IntoView {
    let (size, knob) = if small { ("w-10 h-[1.375rem]", "size-4") } else { ("w-11 h-6", "size-[1.125rem]") };
    let bg = if on { "bg-ui-accent-2" } else { "bg-[#c9c6bd]" };
    let side = if on { "right-[3px]" } else { "left-[3px]" };
    view! {
        <button
            type="button"
            role="switch"
            aria-checked=on.to_string()
            aria-label=label
            class=format!("relative {size} shrink-0 rounded-full border-0 p-0 {bg} disabled:opacity-60")
            disabled=move || busy.get()
            on:click=move |_| on_click.run(())
        >
            <span class=format!("absolute top-[3px] {knob} rounded-full bg-ui-surface {side}")></span>
        </button>
    }
}

/// A role cell: tick box, or "—" when the role is below the feature's minimum role.
#[component]
pub(super) fn RoleCell(
    allowed: bool,
    checked: bool,
    busy: RwSignal<bool>,
    on_change: Callback<bool>,
    #[prop(into)] aria: String,
) -> impl IntoView {
    if allowed {
        view! {
            <input
                type="checkbox"
                class=CHECK_CLASS
                aria-label=aria
                prop:checked=checked
                disabled=move || busy.get()
                on:change=move |ev| on_change.run(event_target_checked(&ev))
            />
        }
        .into_any()
    } else {
        view! { <span class="text-[#b5b2aa]" title="Không áp dụng cho vai trò này">"—"</span> }.into_any()
    }
}

/// Per-feature actions shared by the desktop row and the phone block (one `busy` flag per feature).
#[derive(Clone)]
pub(super) struct FeatureCtl {
    pub item: FeatureAdminItem,
    pub busy: RwSignal<bool>,
    pub actions: Actions,
}

impl FeatureCtl {
    pub fn new(item: FeatureAdminItem, actions: Actions) -> Self {
        Self { item, busy: RwSignal::new(false), actions }
    }
    /// "Chỉ Admin": no role / department / exception cells, only the switch.
    pub fn admin_only(&self) -> bool {
        self.item.min_role == "ADMIN"
    }
    /// Viewer cell is a tick box only when the code lets viewers use the feature at all.
    pub fn viewer_ok(&self) -> bool {
        self.item.min_role == "VIEWER"
    }
    pub fn has_role(&self, role: &str) -> bool {
        self.item.allowed_roles.iter().any(|r| r == role)
    }
    pub fn on_role(&self, role: &'static str) -> Callback<bool> {
        let (key, roles, busy, actions) = (self.item.key.clone(), self.item.allowed_roles.clone(), self.busy, self.actions);
        Callback::new(move |on: bool| {
            let (key, next) = (key.clone(), next_roles(&roles, role, on));
            actions.run(busy, async move { set_feature_roles(key, next).await });
        })
    }
    pub fn on_toggle(&self) -> Callback<()> {
        let (key, enabled, busy, actions) = (self.item.key.clone(), self.item.enabled, self.busy, self.actions);
        Callback::new(move |_| {
            let key = key.clone();
            actions.run(busy, async move { set_feature_enabled(key, !enabled).await });
        })
    }
    pub fn on_departments(&self) -> Callback<(Vec<String>, bool)> {
        let (key, busy, actions) = (self.item.key.clone(), self.busy, self.actions);
        Callback::new(move |(ids, all): (Vec<String>, bool)| {
            let key = key.clone();
            actions.run(busy, async move { set_feature_departments(key, ids, all).await });
        })
    }
}
