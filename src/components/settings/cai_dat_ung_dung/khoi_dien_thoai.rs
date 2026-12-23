//! Feature blocks (phone, under 768px): name + switch, then roles, department and exception buttons.

use leptos::prelude::*;

use super::chon_bo_phan::ChonBoPhan;
use super::chung::{Actions, FeatureCtl, RoleCell, ScopeData, Switch};
use super::ngoai_le::NgoaiLe;
use super::thu_tu::{dept_summary, Line};

#[component]
pub(super) fn KhoiDienThoai(lines: Vec<Line>, scope: ScopeData, app_on: bool, actions: Actions) -> impl IntoView {
    let blocks = lines
        .into_iter()
        .map(|line| view! { <Khoi line=line scope=scope.clone() actions=actions /> })
        .collect_view();
    let dim = if app_on { "" } else { " opacity-50" };
    view! {
        <div class=format!("flex flex-col rounded-xl border border-ui-line bg-ui-surface px-3 md:hidden{dim}")>{blocks}</div>
    }
}

#[component]
fn Khoi(line: Line, scope: ScopeData, actions: Actions) -> impl IntoView {
    let Line { label, sub, item } = line;
    let ctl = FeatureCtl::new(item.clone(), actions);
    let busy = ctl.busy;
    let name = if sub {
        view! { <span class="text-sm text-ui-ink-3"><span class="text-[#b5b2aa]">"└ "</span>{label.clone()}</span> }.into_any()
    } else {
        view! { <span class="text-sm font-semibold">{label.clone()}</span> }.into_any()
    };
    let pad = if sub { " pl-4" } else { "" };
    let controls = if ctl.admin_only() {
        view! { <span class="text-[0.8125rem] text-ui-muted">"Chỉ Admin"</span> }.into_any()
    } else {
        let dept_label = dept_summary(&[item.departments.clone()], &scope.departments);
        view! {
            <div class="flex flex-wrap items-center gap-2 text-[0.8125rem]">
                <label class="flex items-center gap-1">
                    <RoleCell allowed=true checked=ctl.has_role("EDITOR") busy=busy on_change=ctl.on_role("EDITOR") aria=format!("Quản trị: {label}") />
                    "Quản trị"
                </label>
                <label class="flex items-center gap-1">
                    <RoleCell allowed=ctl.viewer_ok() checked=ctl.has_role("VIEWER") busy=busy on_change=ctl.on_role("VIEWER") aria=format!("Theo dõi: {label}") />
                    "Theo dõi"
                </label>
                <ChonBoPhan label=dept_label departments=scope.departments.clone() initial=item.departments.clone() busy=busy on_save=ctl.on_departments() />
                <NgoaiLe name=label.clone() item=item.clone() scope=scope.clone() on_changed=actions.on_changed />
            </div>
        }
        .into_any()
    };
    view! {
        <div class=format!("flex flex-col gap-1.5 border-t border-ui-line-soft py-2 first:border-t-0{pad}")>
            <div class="flex items-center justify-between gap-1.5">
                {name}
                <Switch on=item.enabled busy=busy on_click=ctl.on_toggle() label=format!("Bật/tắt {label}") small=true />
            </div>
            {controls}
        </div>
    }
}
