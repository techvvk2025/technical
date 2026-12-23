//! Thẻ nhật ký thay đổi (điện thoại).

use leptos::prelude::*;
use crate::api::settings::{action_badge_class, action_label, entity_label, AuditItem};
use super::hang::detail_view;

#[component]
pub(super) fn TheNhatKy(item: AuditItem) -> impl IntoView {
    let AuditItem { time, who, entity, action, summary, before, after } = item;
    let badge_class = action_badge_class(&action);
    let badge_text = action_label(&action);
    let entity_text = entity_label(&entity);

    view! {
        <article class="the-noi flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5">
            <div class="flex items-center justify-between gap-2">
                <span class="text-xs text-ui-muted">{time}</span>
                <span class=badge_class>{badge_text}</span>
            </div>
            <p class="text-sm text-ui-ink">{summary}</p>
            <p class="text-xs text-ui-muted">{format!("{who} · {entity_text}")}</p>
            {detail_view(before, after)}
        </article>
    }
}
