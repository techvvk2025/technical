//! Hằng class và hàm dùng chung cho các cửa sổ của tab Người dùng (tông sáng theo bản vẽ, dùng `ui::Dialog`).

use leptos::prelude::*;
use crate::api::departments::DepartmentItem;
use crate::api::settings::role_label;

pub(super) const INPUT_CLASS: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink disabled:opacity-60";

/// Read-only input (shown as text, grey background).
pub(super) const INPUT_RO_CLASS: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-bg px-2.5 text-sm text-ui-ink-2";

pub(super) const LABEL_CLASS: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";

pub(super) const ERROR_CLASS: &str = "m-0 rounded-lg bg-ui-late-bg px-2.5 py-2 text-[0.8125rem] text-ui-late-ink";

pub(super) const CANCEL_CLASS: &str = "h-10 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft";

pub(super) const SUBMIT_CLASS: &str = "h-10 whitespace-nowrap rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const DANGER_CLASS: &str = "h-10 whitespace-nowrap rounded-[10px] bg-[#b42318] px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";

/// Body of a dialog (below the title bar).
pub(super) const BODY_CLASS: &str = "flex flex-col gap-3 px-4 pb-4 pt-3.5";

pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

/// Value of the "+ Thêm bộ phận mới…" option of the Bộ phận select.
pub(super) const NEW_DEPT: &str = "__new__";

/// Colour given to a department created from the account dialogs (first colour of the Bộ phận palette).
pub(super) const NEW_DEPT_COLOR: &str = "#0f7c80";

/// Role order shown in the dialogs (lowest first, as in the drawings). `api::settings::ROLES` keeps its own order.
pub(super) const ROLE_ORDER: [&str; 3] = ["VIEWER", "EDITOR", "ADMIN"];

pub(super) fn role_options(selected: RwSignal<String>) -> impl IntoView {
    ROLE_ORDER
        .iter()
        .map(|&code| {
            view! { <option value=code selected=move || selected.get() == code>{role_label(code)}</option> }
        })
        .collect_view()
}

/// Options of the Bộ phận select: none, the active departments (plus `current_id` when it is switched off), then
/// "add new". Must sit inside a `<select>` that is itself inside a `<Transition>` (the list comes from a Resource).
pub(super) fn dept_options(list: Vec<DepartmentItem>, current_id: &str, chosen: RwSignal<String>) -> impl IntoView {
    let items = list
        .into_iter()
        .filter(|d| d.is_active || d.id == current_id)
        .map(|d| {
            let id = d.id.clone();
            let label = if d.is_active { d.name.clone() } else { format!("{} (ngừng)", d.name) };
            view! { <option value=id.clone() selected=move || chosen.get() == id>{label}</option> }
        })
        .collect_view();
    view! {
        <option value="" selected=move || chosen.get().is_empty()>"— Chưa phân bộ phận —"</option>
        {items}
        <option value=NEW_DEPT selected=move || chosen.get() == NEW_DEPT>"+ Thêm bộ phận mới…"</option>
    }
}

/// True when something was typed but it is not the expected username (the delete confirmation shows a warning then).
pub(super) fn delete_mismatch(typed: &str, expected: &str) -> bool {
    let t = typed.trim();
    !t.is_empty() && t != expected
}

/// Card with the person the dialog is about: full name in bold, username in monospace.
#[component]
pub(super) fn ThePerson(full_name: String, username: String) -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 rounded-lg bg-ui-bg px-2.5 py-2 text-sm">
            <b>{full_name}</b>
            <span class="font-mono text-[0.8125rem] text-ui-ink-3">{username}</span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_are_listed_lowest_first() {
        assert_eq!(ROLE_ORDER, ["VIEWER", "EDITOR", "ADMIN"]);
    }

    #[test]
    fn delete_mismatch_only_when_typed_and_different() {
        assert!(!delete_mismatch("", "huyng"));
        assert!(!delete_mismatch("   ", "huyng"));
        assert!(delete_mismatch("huyn", "huyng"));
        assert!(!delete_mismatch(" huyng ", "huyng"));
    }
}
