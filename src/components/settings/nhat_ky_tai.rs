//! Tab "Nhật ký tải" trong Cài đặt.

use leptos::prelude::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::api::settings::list_export_log;

/// Nhật ký tải dữ liệu: ai tải bộ dữ liệu nào, lúc nào, với bộ lọc nào.
#[component]
pub fn ExportLogPanel() -> impl IntoView {
    let logs = Resource::new(|| (), |_| list_export_log());

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                logs.get().map(|result| match result {
                    Ok(items) => {
                        if items.is_empty() {
                            return view! {
                                <div class="rounded-2xl border border-dashed border-white/15 bg-white/[0.02] p-10 text-center">
                                    <p class="text-sm text-slate-300">"Chưa có lần tải dữ liệu nào được ghi lại."</p>
                                </div>
                            }
                            .into_any();
                        }
                        let rows = items
                            .into_iter()
                            .map(|i| {
                                view! {
                                    <tr class="border-t border-white/5">
                                        <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-400">{i.time}</td>
                                        <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-200">{i.who}</td>
                                        <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-300">{i.dataset}</td>
                                        <td class="px-3 py-3 text-xs text-slate-300">{i.format}</td>
                                        <td class="px-3 py-3 text-right text-xs text-slate-300">{i.rows}</td>
                                        <td class="px-3 py-3 text-xs text-slate-400">{i.detail}</td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        view! {
                            <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
                                <div class="overflow-x-auto">
                                    <table class="w-full min-w-[44rem] text-sm">
                                        <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                                            <tr>
                                                <th class="px-3 py-3 text-left font-medium">"Thời gian"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Người tải"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Bộ dữ liệu"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Định dạng"</th>
                                                <th class="px-3 py-3 text-right font-medium">"Số dòng"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Bộ lọc"</th>
                                            </tr>
                                        </thead>
                                        <tbody>{rows}</tbody>
                                    </table>
                                </div>
                                <p class="border-t border-white/10 px-4 py-3 text-xs text-slate-500">
                                    "Hiển thị 100 lần tải gần nhất. Bản ghi được lưu vĩnh viễn trong cơ sở dữ liệu và không thể sửa hay xóa."
                                </p>
                            </div>
                        }
                        .into_any()
                    }
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được nhật ký tải dữ liệu." message=crate::components::ui::err_text(&e) />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}
