//! Một dòng nhật ký thay đổi.

use leptos::prelude::*;
use crate::api::settings::{action_badge_class, action_label, entity_label, AuditItem};

#[component]
pub(super) fn AuditRow(item: AuditItem) -> impl IntoView {
    let AuditItem { time, who, entity, action, summary, before, after } = item;
    let badge_class = action_badge_class(&action);
    let badge_text = action_label(&action);
    let entity_text = entity_label(&entity);
    let has_details = !before.is_empty() || !after.is_empty();

    let details = has_details.then(|| {
        let before_text = if before.is_empty() { "—".to_string() } else { before };
        let after_text = if after.is_empty() { "—".to_string() } else { after };
        view! {
            <details class="mt-1">
                <summary class="cursor-pointer text-[11px] text-cyan-300 hover:text-cyan-200">"Xem chi tiết"</summary>
                <div class="mt-2 grid gap-2 sm:grid-cols-2">
                    <div>
                        <p class="mb-1 text-[11px] text-slate-500">"Trước"</p>
                        <pre class="whitespace-pre-wrap break-all rounded-lg bg-slate-950/60 p-2 text-[11px] text-slate-300">{before_text}</pre>
                    </div>
                    <div>
                        <p class="mb-1 text-[11px] text-slate-500">"Sau"</p>
                        <pre class="whitespace-pre-wrap break-all rounded-lg bg-slate-950/60 p-2 text-[11px] text-slate-300">{after_text}</pre>
                    </div>
                </div>
            </details>
        }
    });

    view! {
        <tr class="border-t border-white/5 align-top">
            <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-400">{time}</td>
            <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-200">{who}</td>
            <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-300">{entity_text}</td>
            <td class="px-3 py-3"><span class=badge_class>{badge_text}</span></td>
            <td class="px-3 py-3">
                <p class="text-sm text-slate-100">{summary}</p>
                {details}
            </td>
        </tr>
    }
}
