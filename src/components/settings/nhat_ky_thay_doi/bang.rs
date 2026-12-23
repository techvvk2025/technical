//! Bảng nhật ký thay đổi (máy tính) + danh sách thẻ (điện thoại) + chân phân trang.

use leptos::prelude::*;
use crate::api::settings::{AuditFilter, AuditPage};
use super::hang::AuditRow;
use super::the::TheNhatKy;

const PAGER_BTN: &str = "whitespace-nowrap rounded-md px-2 py-1 text-[0.8125rem] text-ui-ink-3 enabled:hover:bg-ui-bg disabled:opacity-40";
const TH: &str = "border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";

#[component]
pub(super) fn AuditTable(data: AuditPage, filter: RwSignal<AuditFilter>) -> impl IntoView {
    let total_pages = data.total_pages();
    let AuditPage { items, total, page, page_size, .. } = data;
    let empty = items.is_empty();
    let first = if empty { 0 } else { (page - 1) * page_size + 1 };
    let last = if empty { 0 } else { first + items.len() as i64 - 1 };
    let at_first = page <= 1;
    let at_last = page >= total_pages;

    let cards = items.iter().cloned().map(|item| view! { <TheNhatKy item=item /> }).collect_view();
    let rows = items.into_iter().map(|item| view! { <AuditRow item=item /> }).collect_view();

    view! {
        <section class="hidden bang-cuon rounded-xl border border-ui-line bg-ui-surface md:block">
            <table class="w-full text-sm">
                <thead>
                    <tr>
                        <th class=TH>"Thời gian"</th>
                        <th class=TH>"Người thực hiện"</th>
                        <th class=TH>"Đối tượng"</th>
                        <th class=TH>"Hành động"</th>
                        <th class=TH>"Nội dung"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </section>
        <div class="flex flex-col gap-2 md:hidden">{cards}</div>
        {(!empty).then(|| view! {
            <div class="flex items-center justify-between gap-2 px-2.5 py-2 text-[0.8125rem] text-ui-ink-3">
                <span>{format!("{first}–{last} / {total}")}</span>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class=PAGER_BTN
                        disabled=at_first
                        on:click=move |_| filter.update(|f| f.page = (page - 1).max(1))
                    >
                        "‹ Trước"
                    </button>
                    <span class="hidden md:inline">{format!("Trang {page} / {total_pages}")}</span>
                    <button
                        type="button"
                        class=PAGER_BTN
                        disabled=at_last
                        on:click=move |_| filter.update(|f| f.page = page + 1)
                    >
                        "Sau ›"
                    </button>
                </div>
            </div>
        })}
    }
}
