//! Tab "Nhật ký đăng nhập" trong Cài đặt.

use leptos::prelude::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::api::settings::list_login_log;

/// Nhật ký đăng nhập: lần thành công, lần sai, từ địa chỉ IP nào.
#[component]
pub fn LoginLogPanel() -> impl IntoView {
    let logs = Resource::new(|| (), |_| list_login_log());

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                logs.get().map(|result| match result {
                    Ok(items) => {
                        if items.is_empty() {
                            return view! {
                                <div class="rounded-2xl border border-dashed border-white/15 bg-white/[0.02] p-10 text-center">
                                    <p class="text-sm text-slate-300">"Chưa có lần đăng nhập nào được ghi lại."</p>
                                </div>
                            }
                            .into_any();
                        }
                        let rows = items
                            .into_iter()
                            .map(|i| {
                                let result_class = if i.success {
                                    "inline-flex items-center whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300"
                                } else {
                                    "inline-flex items-center whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-1 text-xs font-medium text-rose-300"
                                };
                                let result_text = if i.success { "Thành công" } else { "Sai mật khẩu" };
                                let account = if i.account.is_empty() {
                                    "(tên không tồn tại)".to_string()
                                } else {
                                    i.account.clone()
                                };
                                view! {
                                    <tr class="border-t border-white/5">
                                        <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-400">{i.time}</td>
                                        <td class="whitespace-nowrap px-3 py-3 font-mono text-xs text-slate-200">{account}</td>
                                        <td class="whitespace-nowrap px-3 py-3 text-xs text-slate-300">{i.full_name}</td>
                                        <td class="whitespace-nowrap px-3 py-3 font-mono text-xs text-slate-400">{i.ip}</td>
                                        <td class="px-3 py-3"><span class=result_class>{result_text}</span></td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        view! {
                            <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
                                <div class="overflow-x-auto">
                                    <table class="w-full min-w-[40rem] text-sm">
                                        <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                                            <tr>
                                                <th class="px-3 py-3 text-left font-medium">"Thời gian"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Tài khoản"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Họ tên"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Địa chỉ IP"</th>
                                                <th class="px-3 py-3 text-left font-medium">"Kết quả"</th>
                                            </tr>
                                        </thead>
                                        <tbody>{rows}</tbody>
                                    </table>
                                </div>
                                <p class="border-t border-white/10 px-4 py-3 text-xs text-slate-500">
                                    "Hiển thị 100 lần gần nhất, lưu 60 ngày. Tên không tồn tại không được hiển thị vì có thể là mật khẩu bị gõ nhầm vào ô tên. Một tài khoản sai 5 lần liên tiếp bị khóa 15 phút; một địa chỉ IP sai 30 lần bị chặn 15 phút."
                                </p>
                            </div>
                        }
                        .into_any()
                    }
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được nhật ký đăng nhập." message=crate::components::ui::err_text(&e) />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}
