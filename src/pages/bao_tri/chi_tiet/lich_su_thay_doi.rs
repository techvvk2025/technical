//! "Lịch sử thay đổi" block: the last changes of the device (Thêm / Sửa / Ẩn ...), newest first.

use leptos::prelude::*;

use crate::api::equipment::HistoryEntry;

fn action_label(action: &str) -> &'static str {
    match action {
        "CREATE" => "Thêm",
        "UPDATE" => "Sửa",
        "DELETE" => "Ẩn",
        "IMPORT" => "Nhập",
        _ => "Khác",
    }
}

/// Plain component (the entries arrive with the detail).
#[component]
pub fn LichSuThayDoi(history: Vec<HistoryEntry>) -> impl IntoView {
    let body = if history.is_empty() {
        view! { <p class="m-0 py-6 text-center text-sm text-ui-muted">"Chưa có thay đổi nào được ghi lại."</p> }
            .into_any()
    } else {
        let rows = history
            .into_iter()
            .map(|h| {
                let badge = action_label(&h.action);
                let meta = format!("{} · {}", h.when, h.who.unwrap_or_else(|| "Hệ thống".to_string()));
                view! {
                    <li class="border-t border-ui-line-soft py-2.5 max-md:px-3 max-md:first:border-t-0">
                        <div class="flex items-start justify-between gap-3">
                            <p class="m-0 break-words text-sm">{h.summary.unwrap_or_default()}</p>
                            <span class="shrink-0 rounded-full bg-[#efeeea] px-[7px] py-px text-[11px] text-ui-ink-3 md:px-2">
                                {badge}
                            </span>
                        </div>
                        <p class="m-0 mt-0.5 text-xs text-ui-muted">{meta}</p>
                    </li>
                }
            })
            .collect_view();
        view! {
            <ul class="m-0 list-none p-0 max-md:overflow-hidden max-md:rounded-xl max-md:border max-md:border-ui-line max-md:bg-ui-surface">
                {rows}
            </ul>
        }
        .into_any()
    };
    view! {
        <section class="min-w-0 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <h2 class="m-0 pb-1.5 pt-1 text-base font-bold md:px-[18px] md:pt-3.5">"Lịch sử thay đổi"</h2>
            <div class="md:px-[18px] md:pb-3">{body}</div>
        </section>
    }
}
