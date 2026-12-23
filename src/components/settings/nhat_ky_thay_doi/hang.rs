//! Một dòng nhật ký thay đổi (bảng máy tính).

use leptos::prelude::*;
use crate::api::settings::{action_badge_class, action_label, entity_label, AuditItem};

/// "Xem chi tiết" block shared by the table row and the phone card.
pub(super) fn detail_view(before: String, after: String) -> Option<impl IntoView> {
    if before.is_empty() && after.is_empty() {
        return None;
    }
    let before_text = if before.is_empty() { "—".to_string() } else { before };
    let after_text = if after.is_empty() { "—".to_string() } else { after };
    Some(view! {
        <details class="group mt-1">
            <summary class="inline-flex cursor-pointer list-none items-center gap-1 text-xs text-ui-ink-3 hover:underline">
                <span class="group-open:hidden">"▸"</span>
                <span class="hidden group-open:inline">"▾"</span>
                "Xem chi tiết"
            </summary>
            <div class="mt-2 grid gap-2 md:grid-cols-2">
                <div>
                    <p class="mb-1 text-[0.6875rem] text-ui-muted">"Trước"</p>
                    <pre class="whitespace-pre-wrap break-all rounded-lg border border-ui-line bg-ui-bg p-2 text-[0.6875rem] text-ui-ink-3">{before_text}</pre>
                </div>
                <div>
                    <p class="mb-1 text-[0.6875rem] text-ui-muted">"Sau"</p>
                    <pre class="whitespace-pre-wrap break-all rounded-lg border border-ui-line bg-ui-bg p-2 text-[0.6875rem] text-ui-ink-3">{after_text}</pre>
                </div>
            </div>
        </details>
    })
}

#[component]
pub(super) fn AuditRow(item: AuditItem) -> impl IntoView {
    let AuditItem { time, who, entity, action, summary, before, after } = item;
    let badge_class = action_badge_class(&action);
    let badge_text = action_label(&action);
    let entity_text = entity_label(&entity);

    view! {
        <tr class="border-t border-ui-line align-top">
            <td class="whitespace-nowrap px-2 py-2 text-xs text-ui-muted">{time}</td>
            <td class="whitespace-nowrap px-2 py-2 text-xs text-ui-ink-3">{who}</td>
            <td class="whitespace-nowrap px-2 py-2 text-xs text-ui-ink-3">{entity_text}</td>
            <td class="px-2 py-2"><span class=badge_class>{badge_text}</span></td>
            <td class="px-2 py-2">
                <p class="text-sm text-ui-ink">{summary}</p>
                {detail_view(before, after)}
            </td>
        </tr>
    }
}
