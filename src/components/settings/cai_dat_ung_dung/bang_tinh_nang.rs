//! Feature table (desktop, 768px and up): Tính năng · Người quản trị · Người theo dõi · Bộ phận · Ngoại lệ · Bật.
//! Pages in bold, sub-forms indented with "└". Phones use `khoi_dien_thoai.rs` instead (both are built on the server,
//! CSS picks one, so hydration never depends on the window size).

use leptos::prelude::*;

use super::chon_bo_phan::ChonBoPhan;
use super::chung::{Actions, FeatureCtl, RoleCell, ScopeData, Switch};
use super::ngoai_le::NgoaiLe;
use super::thu_tu::{dept_summary, Line};

// Header cells may wrap and padding shrinks below 1024px so the table fits the 516px content at 768px
const TH_CLASS: &str = "border-b border-ui-line px-1.5 py-1.5 text-xs font-semibold leading-tight text-ui-muted lg:px-2";
const TD_CLASS: &str = "border-b border-ui-line-soft px-1.5 py-1.5 align-middle text-[0.8125rem] lg:px-2";

#[component]
pub(super) fn BangTinhNang(lines: Vec<Line>, scope: ScopeData, app_on: bool, actions: Actions) -> impl IntoView {
    let rows = lines
        .into_iter()
        .map(|line| view! { <HangTinhNang line=line scope=scope.clone() actions=actions /> })
        .collect_view();
    let dim = if app_on { "" } else { " opacity-50" };
    view! {
        <div class=format!("hidden rounded-b-xl border border-t-0 border-ui-line bg-ui-surface md:block{dim}")>
            <table class="w-full border-collapse">
                <thead>
                    <tr>
                        <th class=format!("{TH_CLASS} text-left")>"Tính năng"</th>
                        <th class=format!("{TH_CLASS} text-center")>"Người quản trị"</th>
                        <th class=format!("{TH_CLASS} text-center")>"Người theo dõi"</th>
                        <th class=format!("{TH_CLASS} text-left")>"Bộ phận"</th>
                        <th class=format!("{TH_CLASS} text-left")>"Ngoại lệ"</th>
                        <th class=format!("{TH_CLASS} text-right")>"Bật"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}

#[component]
fn HangTinhNang(line: Line, scope: ScopeData, actions: Actions) -> impl IntoView {
    let Line { label, sub, item } = line;
    let ctl = FeatureCtl::new(item.clone(), actions);
    let busy = ctl.busy;
    let name = if sub {
        view! {
            <span class="pl-4 text-ui-ink-3"><span class="text-[#b5b2aa]">"└ "</span>{label.clone()}</span>
        }
        .into_any()
    } else {
        view! { <b class="font-semibold">{label.clone()}</b> }.into_any()
    };
    let switch = view! { <Switch on=item.enabled busy=busy on_click=ctl.on_toggle() label=format!("Bật/tắt {label}") small=true /> };
    let middle = if ctl.admin_only() {
        view! {
            <td class=format!("{TD_CLASS} text-center text-ui-muted") colspan="4">"Chỉ Admin"</td>
        }
        .into_any()
    } else {
        let dept_label = dept_summary(&[item.departments.clone()], &scope.departments);
        view! {
            <td class=format!("{TD_CLASS} text-center")>
                <RoleCell allowed=true checked=ctl.has_role("EDITOR") busy=busy on_change=ctl.on_role("EDITOR") aria=format!("Người quản trị: {label}") />
            </td>
            <td class=format!("{TD_CLASS} text-center")>
                <RoleCell allowed=ctl.viewer_ok() checked=ctl.has_role("VIEWER") busy=busy on_change=ctl.on_role("VIEWER") aria=format!("Người theo dõi: {label}") />
            </td>
            <td class=TD_CLASS>
                <ChonBoPhan label=dept_label departments=scope.departments.clone() initial=item.departments.clone() busy=busy on_save=ctl.on_departments() />
            </td>
            <td class=TD_CLASS>
                <NgoaiLe name=label.clone() item=item.clone() scope=scope.clone() on_changed=actions.on_changed />
            </td>
        }
        .into_any()
    };
    view! {
        <tr>
            <td class=TD_CLASS>{name}</td>
            {middle}
            <td class=format!("{TD_CLASS} text-right")>{switch}</td>
        </tr>
    }
}
