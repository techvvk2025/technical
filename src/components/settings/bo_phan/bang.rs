//! Desktop table of departments (md and up). An empty list keeps the header row and an empty body.

use leptos::prelude::*;
use crate::api::departments::DepartmentItem;
use super::chung::SMALL_BTN;

const TH: &str = "border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1.5 text-[0.8125rem]";

#[component]
pub(super) fn BangBoPhan(
    list: Vec<DepartmentItem>,
    on_edit: Callback<DepartmentItem>,
    on_toggle: Callback<DepartmentItem>,
    on_delete: Callback<DepartmentItem>,
) -> impl IntoView {
    let rows = list
        .into_iter()
        .map(|d| {
            let (edit, toggle, del) = (d.clone(), d.clone(), d.clone());
            let dot = format!("background-color:{}", d.color);
            let name_class = if d.is_active { "font-bold" } else { "font-bold text-[#8a9098]" };
            let heads = if !d.heads.is_empty() {
                view! { <span>{d.heads.iter().map(|h| format!("★ {h}")).collect::<Vec<_>>().join(", ")}</span> }.into_any()
            } else if d.is_active {
                view! { <span class="rounded-full bg-[#fff1d6] px-2 py-0.5 text-[0.6875rem] text-ui-warn-ink">"Chưa có trưởng"</span> }.into_any()
            } else {
                view! { <span class="text-[#8a9098]">"—"</span> }.into_any()
            };
            view! {
                <tr>
                    <td class=TD>
                        <span class="flex items-center gap-2">
                            <span class="inline-block size-2.5 shrink-0 rounded-full" style=dot></span>
                            <span class=name_class>{d.name.clone()}</span>
                            {(!d.is_active).then(|| view! {
                                <span class="rounded-full bg-ui-chip px-2 py-0.5 text-[0.6875rem] text-ui-ink-3">"Ngừng dùng"</span>
                            })}
                        </span>
                    </td>
                    <td class=format!("{TD} font-mono text-xs")>{d.code.clone()}</td>
                    <td class=TD>{heads}</td>
                    <td class=TD>{d.members}</td>
                    <td class=TD>
                        <div class="flex justify-end gap-1.5">
                            <button type="button" class=SMALL_BTN on:click=move |_| on_edit.run(edit.clone())>"Sửa"</button>
                            <button type="button" class=SMALL_BTN on:click=move |_| on_toggle.run(toggle.clone())>
                                {if d.is_active { "Ngừng" } else { "Bật lại" }}
                            </button>
                            {(d.members == 0).then(|| view! {
                                <button type="button" class=format!("{SMALL_BTN} !text-ui-late-ink") on:click=move |_| on_delete.run(del.clone())>"Xóa"</button>
                            })}
                        </div>
                    </td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="bang-cuon rounded-xl border border-ui-line bg-ui-surface">
            <table class="w-full min-w-[40rem] border-collapse">
                <thead>
                    <tr>
                        <th class=TH>"Bộ phận"</th>
                        <th class=TH>"Mã"</th>
                        <th class=TH>"Trưởng bộ phận"</th>
                        <th class=TH>"Thành viên"</th>
                        <th class=TH></th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}
