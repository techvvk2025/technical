//! Bảng nhật ký thay đổi.

use leptos::prelude::*;
use crate::api::settings::{AuditFilter, AuditPage};
use super::hang::AuditRow;

#[component]
pub(super) fn AuditTable(data: AuditPage, filter: RwSignal<AuditFilter>) -> impl IntoView {
    let total_pages = data.total_pages();
    let AuditPage { items, total, page, page_size } = data;
    let empty = items.is_empty();
    let first = if empty { 0 } else { (page - 1) * page_size + 1 };
    let last = if empty { 0 } else { first + items.len() as i64 - 1 };
    let at_first = page <= 1;
    let at_last = page >= total_pages;

    let rows = items.into_iter().map(|item| view! { <AuditRow item=item /> }).collect_view();

    view! {
        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
            <div class="sticky-head overflow-auto md:max-h-[calc(100dvh-11rem)]">
                <table class="w-full min-w-[52rem] text-sm">
                    <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                        <tr>
                            <th class="px-3 py-3 text-left font-medium">"Thời gian"</th>
                            <th class="px-3 py-3 text-left font-medium">"Người thực hiện"</th>
                            <th class="px-3 py-3 text-left font-medium">"Đối tượng"</th>
                            <th class="px-3 py-3 text-left font-medium">"Hành động"</th>
                            <th class="px-3 py-3 text-left font-medium">"Nội dung"</th>
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            {empty.then(|| view! {
                <div class="px-4 py-14 text-center">
                    <p class="text-sm text-slate-300">"Không có bản ghi nào phù hợp với bộ lọc."</p>
                </div>
            })}
            <div class="flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-4 py-3 text-xs text-slate-400">
                <p>{format!("Hiển thị {first}–{last} trên {total} bản ghi")}</p>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 transition enabled:hover:bg-white/5 enabled:hover:text-white disabled:opacity-40"
                        disabled=at_first
                        on:click=move |_| filter.update(|f| f.page = (page - 1).max(1))
                    >
                        "Trước"
                    </button>
                    <span class="px-1">{format!("Trang {page} / {total_pages}")}</span>
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 transition enabled:hover:bg-white/5 enabled:hover:text-white disabled:opacity-40"
                        disabled=at_last
                        on:click=move |_| filter.update(|f| f.page = page + 1)
                    >
                        "Sau"
                    </button>
                </div>
            </div>
        </div>
    }
}
