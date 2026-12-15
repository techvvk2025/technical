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
        <div class="mb-4 flex flex-wrap items-center gap-2 rounded-2xl border border-white/10 bg-slate-900/60 px-4 py-3 text-sm">
            <span class="font-medium text-slate-200">"Sửa chữa"</span>
            <Suspense fallback=|| ()>
                {move || badge.get().and_then(|r| r.ok()).and_then(|v| v.into_iter().next()).map(|b| view! {
                    <span class=if b.out_of_service { "inline-flex rounded-full bg-slate-400/15 px-2.5 py-0.5 text-xs text-slate-300" } else { "inline-flex rounded-full bg-rose-400/15 px-2.5 py-0.5 text-xs text-rose-300" }>{b.label.clone()}</span>
                })}
            </Suspense>
            <a href=report class="ml-auto inline-flex h-9 items-center rounded-xl bg-cyan-400 px-4 text-xs font-semibold text-slate-950 hover:bg-cyan-300">"Báo hỏng"</a>
            <a href=history class="inline-flex h-9 items-center rounded-xl border border-white/10 px-4 text-xs text-slate-200 hover:bg-white/10">"Lịch sử sửa chữa"</a>
        </div>
    }
}
