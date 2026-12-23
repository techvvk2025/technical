//! Row of app tabs: Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ, each with "Đang bật" / "Đang tắt".
//! The chosen tab is in the URL (`?tab=apps&o=…`), so it survives F5 and the Back button works.

use leptos::prelude::*;
use leptos_router::components::A;

use super::thu_tu::AppTab;
use crate::api::apps::AppAdminItem;

#[component]
pub(super) fn OUngDung(tab: AppTab, items: Vec<AppAdminItem>) -> impl IntoView {
    let buttons = AppTab::ALL
        .into_iter()
        .map(|t| {
            let on = items.iter().find(|a| a.key == t.app_key()).map(|a| a.enabled).unwrap_or(false);
            let state = if on { "Đang bật" } else { "Đang tắt" };
            let selected = t == tab;
            let class = if selected {
                "inline-flex min-h-9 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface md:min-h-[2.375rem] md:px-4 md:text-sm"
            } else {
                "inline-flex min-h-9 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-full border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink md:min-h-[2.375rem] md:px-4 md:text-sm"
            };
            view! {
                <A href=t.href() attr:class=class attr:aria-pressed=selected.to_string()>
                    {t.label()}
                    <span class="text-[0.6875rem] opacity-80 md:text-xs">{state}</span>
                </A>
            }
        })
        .collect_view();
    view! { <div role="group" aria-label="Ứng dụng" class="flex items-center gap-1.5 overflow-x-auto">{buttons}</div> }
}
