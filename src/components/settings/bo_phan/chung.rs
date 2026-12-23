//! Shared classes, constants and the small card of the Bộ phận tab (light style of the spec).

use leptos::prelude::*;
use crate::api::departments::DepartmentItem;

pub(super) const INPUT: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink";
pub(super) const LABEL: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";
pub(super) const ERROR: &str = "m-0 rounded-lg bg-ui-late-bg px-2.5 py-2 text-[0.8125rem] text-ui-late-ink";
pub(super) const CANCEL: &str = "h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink whitespace-nowrap";
pub(super) const SUBMIT: &str = "h-10 rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const DANGER: &str = "h-10 rounded-[10px] bg-[#b42318] px-4 text-sm font-semibold text-ui-surface whitespace-nowrap disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const BODY: &str = "flex flex-col gap-3 px-4 pb-4 pt-3.5";
pub(super) const SMALL_BTN: &str = "min-h-[1.875rem] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink";
pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

/// Colours of the colour picker (7 dots); the first one is the default of a new department.
pub(super) const PALETTE: [&str; 7] = ["#0f7c80", "#b8742a", "#6a5acd", "#2f6fb3", "#2f8f57", "#b42318", "#7a8088"];
pub(super) const NEW_COLOR: &str = PALETTE[0];

/// What a confirmation box does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Confirm {
    Stop,
    Start,
    Delete,
}

/// "<b>Tên</b> MÃ · N thành viên" on a grey card, used by the confirmation boxes.
#[component]
pub(super) fn TheBoPhan(item: DepartmentItem) -> impl IntoView {
    view! {
        <div class="rounded-lg bg-ui-bg px-2.5 py-2 text-sm">
            <b>{item.name}</b>
            {format!(" {} · {} thành viên", item.code, item.members)}
        </div>
    }
}
