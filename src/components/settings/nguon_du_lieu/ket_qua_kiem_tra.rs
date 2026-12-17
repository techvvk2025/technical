//! Kết quả "Kiểm tra" một nguồn.

use leptos::prelude::*;
use crate::api::sheet_sources::SheetCheckResult;

/// Kết quả kiểm tra: thông báo, và nếu thành công thì tiêu đề cột kèm vài dòng mẫu.
#[component]
pub(super) fn CheckResultView(result: SheetCheckResult) -> impl IntoView {
    let box_class = if result.ok {
        "mt-3 rounded-xl border border-emerald-400/30 bg-emerald-400/10 px-3.5 py-2.5 text-sm text-emerald-200"
    } else {
        "mt-3 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
    };
    let preview = (result.ok && (!result.headers.is_empty() || !result.sample.is_empty())).then(|| {
        let chips = result
            .headers
            .iter()
            .take(40)
            .map(|(letter, text)| {
                let text = if text.is_empty() { "(trống)".to_string() } else { text.clone() };
                view! {
                    <span class="rounded-md bg-white/5 px-2 py-1 text-xs text-slate-200">
                        <b class="mr-1 text-cyan-300">{letter.clone()}</b>{text}
                    </span>
                }
            })
            .collect_view();
        let rows = result
            .sample
            .iter()
            .map(|row| {
                let cells = row
                    .iter()
                    .map(|c| view! { <td class="whitespace-nowrap px-2 py-1.5 text-slate-300">{c.clone()}</td> })
                    .collect_view();
                view! { <tr class="border-t border-white/5">{cells}</tr> }
            })
            .collect_view();
        view! {
            <div class="mt-3">
                <p class="mb-1.5 text-xs text-slate-400">"Các cột ứng dụng đọc được (cột: tiêu đề):"</p>
                <div class="flex flex-wrap gap-1.5">{chips}</div>
                <p class="mb-1.5 mt-3 text-xs text-slate-400">"Dòng mẫu:"</p>
                <div class="overflow-x-auto rounded-xl border border-white/10">
                    <table class="min-w-full text-left text-xs"><tbody>{rows}</tbody></table>
                </div>
            </div>
        }
    });
    view! {
        <div>
            <p class=box_class role="status">{result.message.clone()}</p>
            {preview}
        </div>
    }
}
