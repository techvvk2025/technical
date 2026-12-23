//! Khối "Sửa chữa" trong trang Chi tiết thiết bị.

use leptos::prelude::*;
use crate::sua_chua::api::*;

/// Khối "Sửa chữa" của một thiết bị: tình trạng hiện tại + đường tắt tới Báo hỏng và lịch sử sửa chữa.
#[component]
pub fn DeviceRepairLinks(equipment_id: String) -> impl IntoView {
    let badge = Resource::new({ let id = equipment_id.clone(); move || id.clone() }, |id| suachua_badges(vec![id]));
    let report = format!("/sua-chua?bao-hong={equipment_id}");
    let history = format!("/sua-chua?thiet-bi={equipment_id}");
    view! {
        <div class="flex flex-wrap items-center gap-x-2 gap-y-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5 text-sm md:px-4">
            <span class="font-semibold">"Sửa chữa"</span>
            <Suspense fallback=|| ()>
                {move || badge.get().and_then(|r| r.ok()).and_then(|v| v.into_iter().next()).map(|b| view! {
                    <span class=if b.out_of_service { "inline-flex rounded-full bg-ui-chip px-2.5 py-0.5 text-xs text-ui-ink-3" } else { "inline-flex rounded-full bg-ui-warn-bg px-2.5 py-0.5 text-xs text-ui-warn-ink" }>{b.label.clone()}</span>
                })}
            </Suspense>
            <div class="flex w-full gap-2 md:ml-auto md:w-auto">
                <a href=report class="inline-flex h-[2.375rem] flex-1 items-center justify-center rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface no-underline md:h-9 md:flex-none md:text-[0.8125rem]">"Báo hỏng"</a>
                <a href=history class="inline-flex h-[2.375rem] flex-1 items-center justify-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink no-underline md:h-9 md:flex-none md:text-[0.8125rem]">"Lịch sử sửa chữa"</a>
            </div>
        </div>
    }
}
