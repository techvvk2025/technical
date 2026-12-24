//! "Xem thử như…" result frame: what the chosen person can use, grouped by app, following the real rule
//! (`preview_features_of`). "Xem như người này" opens the whole app exactly as they see it, read only (`xem_thu_bat`). Pure component: the data is loaded by the panel.

use leptos::prelude::*;

use super::chung::{ScopeData, SMALL_BUTTON_CLASS};
use super::theo_mua::{BTN, BTN_MAIN};
use super::thu_tu::{allowed_lines, AppTab, HIDDEN_APPS};
use crate::api::apps::AppAdminItem;
use crate::api::settings::role_label;

#[component]
pub(super) fn XemThu(
    apps: Vec<AppAdminItem>,
    scope: ScopeData,
    person: RwSignal<String>,
    /// Keys the person may use (`preview_features_of`).
    keys: Vec<String>,
) -> impl IntoView {
    let id = person.get_untracked();
    let Some(account) = scope.accounts.iter().find(|a| a.id == id).cloned() else {
        return ().into_any();
    };
    let dept = if account.department_name.is_empty() { "Chưa có bộ phận".to_string() } else { account.department_name.clone() };
    // Mở app đúng như người này thấy: máy chủ đổi phiên sang chế độ xem thử rồi tải lại cả trang
    let toasts = expect_context::<crate::components::toast::Toasts>();
    let mo = Action::new(|id: &String| crate::api::auth::xem_thu_bat(id.clone()));
    Effect::new(move |_| match mo.value().get() {
        Some(Ok(())) => crate::browser::hard_navigate("/"),
        Some(Err(e)) => toasts.push(false, crate::components::ui::err_text(&e)),
        None => {}
    });
    let id_mo = account.id.clone();
    let is_admin = account.role == "ADMIN";
    // One pass: each group lists only displayed lines the person may use; the total is the sum of those lines (never counts
    // hidden keys, so it always matches the groups).
    let mut total = 0usize;
    let groups = AppTab::ALL
        .into_iter()
        .filter_map(|tab| apps.iter().find(|a| a.key == tab.app_key()).map(|a| (tab, a)))
        .filter(|(_, a)| !HIDDEN_APPS.contains(&a.key.as_str()))
        .map(|(tab, app)| {
            if !app.enabled && !is_admin {
                return view! {
                    <div class="rounded-[10px] border border-ui-line p-2.5">
                        <p class="m-0 text-[0.8125rem] font-semibold">{tab.label()} " " <span class="text-ui-muted">"0"</span></p>
                        <p class="m-0 mt-1 text-xs text-ui-muted">"Ứng dụng đang tắt"</p>
                    </div>
                }
                .into_any();
            }
            let shown = allowed_lines(&app.key, &app.features, &keys);
            total += shown.len();
            let lines: Vec<_> = shown
                .into_iter()
                .map(|l| {
                    let shown = scope
                        .overrides
                        .iter()
                        .any(|o| o.feature_key == l.item.key && o.user_id == account.id && o.mode == "SHOW");
                    let name = l.label;
                    view! { <li>"✔ " {name} {shown.then(|| " (ngoại lệ Luôn hiện)")}</li> }
                })
                .collect();
            view! {
                <div class="rounded-[10px] border border-ui-line p-2.5">
                    <p class="m-0 text-[0.8125rem] font-semibold">{tab.label()} " " <span class="text-ui-muted">{lines.len().to_string()}</span></p>
                    <ul class="m-0 mt-1 flex list-none flex-col gap-0.5 p-0 text-xs text-ui-ink-2">{lines}</ul>
                </div>
            }
            .into_any()
        })
        .collect_view();
    view! {
        <section class="rounded-xl border border-ui-line bg-ui-surface p-3" aria-label="Kết quả xem thử">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="m-0 text-sm font-semibold">
                    {format!(
                        "{} · {} · {}: dùng được {} tính năng",
                        account.full_name,
                        role_label(&account.role),
                        dept,
                        total
                    )}
                </p>
                <div class="flex flex-wrap gap-2">
                    <button
                        type="button"
                        class=format!("{BTN} {BTN_MAIN}")
                        disabled=move || mo.pending().get()
                        on:click=move |_| { mo.dispatch(id_mo.clone()); }
                    >
                        "Xem như người này"
                    </button>
                    <button type="button" class=SMALL_BUTTON_CLASS on:click=move |_| person.set(String::new())>"Đóng ✕"</button>
                </div>
            </div>
            <div class="mt-2.5 grid gap-2.5 md:grid-cols-2 lg:grid-cols-4">{groups}</div>
        </section>
    }
    .into_any()
}
