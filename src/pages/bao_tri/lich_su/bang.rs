//! Table block of the history page: desktop table (10 columns), phone card list, the empty message and the page
//! buttons. A plain component: it gets the loaded page, reads no Resource and no URL while rendering.

use leptos::prelude::*;

use super::PATH;
use crate::api::history::{HistoryItem, HistoryPageData};
use crate::pages::bao_tri::ke_hoach_chung::phan_trang::PhanTrang;
use crate::pages::bao_tri::ke_hoach_chung::PlanQueryHandle;

const CHIP_TABLE: &str = "block w-fit max-w-full truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px text-[11px] text-ui-ink-2";
const CHIP_CARD: &str = "inline-block max-w-[160px] truncate whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px align-middle text-[11px] text-ui-ink-2";
const TH: &str = "border-b border-ui-line-soft px-2 py-1 text-left text-xs font-semibold leading-[1.35] text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1 align-middle leading-[1.35]";
const DELETE_TABLE: &str = "h-7 whitespace-nowrap rounded-md border border-ui-line bg-ui-surface px-2 text-xs text-ui-late-ink";
const DELETE_CARD: &str = "h-9 whitespace-nowrap rounded-md border border-ui-line bg-ui-surface px-2.5 text-xs text-ui-late-ink";
const SHEET_NOTE: &str = "text-[11px] text-[#8a9098]";
const SHEET_TITLE: &str = "Dòng đọc từ Google Sheet: sửa hoặc xóa trên Google Sheet";
const UNKNOWN_TITLE: &str = "ID chưa có trong danh sách thiết bị";

/// Same frame and size as the loaded block while the first page arrives.
#[component]
pub fn LichSuSkeleton() -> impl IntoView {
    view! {
        <div
            class="flex flex-col gap-2 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-5 md:py-4"
            aria-busy="true"
            data-slow-hint=""
        >
            {(0..10).map(|_| view! { <div class="h-11 rounded-lg bg-ui-line-soft"></div> }).collect_view()}
        </div>
    }
}

fn dash(s: &str) -> String {
    if s.trim().is_empty() {
        "—".to_string()
    } else {
        s.to_string()
    }
}

/// Table cell of "Kỳ kế tiếp": the date never breaks, " · quá hạn" may drop to a second line in the narrow column.
fn next_due_cell(item: &HistoryItem) -> AnyView {
    if item.next_due.is_empty() {
        "—".into_any()
    } else if item.next_overdue {
        view! { <span class="whitespace-nowrap">{item.next_due.clone()}</span>" · quá hạn" }.into_any()
    } else {
        view! { <span class="whitespace-nowrap">{item.next_due.clone()}</span> }.into_any()
    }
}

/// Tooltip of the content cell: the content, then the note (D7).
fn content_title(item: &HistoryItem) -> String {
    if item.note.trim().is_empty() {
        item.content.clone()
    } else {
        format!("{}\nGhi chú: {}", item.content, item.note)
    }
}

/// Name of the row: the device name, or the name written on the Sheet when the ID is not in the device list.
fn name_text(item: &HistoryItem) -> String {
    dash(&item.name)
}

#[component]
pub fn BangLichSu(data: HistoryPageData, q: PlanQueryHandle, on_delete: Callback<HistoryItem>) -> impl IntoView {
    let HistoryPageData { year, items, total, page, page_size, can_edit, month, filter, .. } = data;
    let empty = items.is_empty();
    let filtered = month != 0 || !filter.type_label.is_empty() || !filter.group.is_empty();
    // Column widths in % (sum 100). The spec has Ngày 8 / Kỳ kế tiếp 8 / Xóa 3, too narrow for "dd/mm/yyyy" and the Xóa button.
    let content_width = if can_edit { "w-[19%]" } else { "w-[25%]" };

    let table_rows = items
        .iter()
        .map(|item| {
            let name_class = if item.known { "[overflow-wrap:anywhere]" } else { "text-ui-late-ink [overflow-wrap:anywhere]" };
            let name_title = (!item.known).then_some(UNKNOWN_TITLE);
            let chip = (!item.type_label.trim().is_empty()).then(|| {
                let label = item.type_label.clone();
                let title = label.clone();
                view! { <span class=CHIP_TABLE title=title>{label}</span> }
            });
            let group = dash(&item.group_name);
            let form = dash(&item.form);
            let who = dash(&item.performed_by);
            let content = dash(&item.content);
            let next_class = if item.next_overdue && !item.next_due.is_empty() { "text-ui-late-ink" } else { "text-ui-ink-2" };
            let action = can_edit.then(|| {
                let cell = if item.deletable {
                    let target = item.clone();
                    view! {
                        <button type="button" class=DELETE_TABLE on:click=move |_| on_delete.run(target.clone())>
                            "Xóa"
                        </button>
                    }
                    .into_any()
                } else {
                    view! { <span class=SHEET_NOTE title=SHEET_TITLE>"Sheet"</span> }.into_any()
                };
                view! { <td class=format!("{TD} text-right")>{cell}</td> }
            });
            view! {
                <tr>
                    <td class=format!("{TD} whitespace-nowrap")>{item.date.clone()}</td>
                    <td class=format!("{TD} font-mono text-xs")>
                        <a href=format!("/equipment/{}", item.code) class="font-semibold text-ui-accent no-underline">
                            {item.code.clone()}
                        </a>
                    </td>
                    <td class=TD>
                        <span class=name_class title=name_title>{name_text(item)}</span>
                    </td>
                    <td class=format!("{TD} overflow-hidden")>{chip}</td>
                    <td class=format!("{TD} overflow-hidden")>
                        <span class="block truncate" title=item.group_name.clone()>{group}</span>
                    </td>
                    <td class=format!("{TD} overflow-hidden")>
                        <span class="block truncate" title=item.form.clone()>{form}</span>
                    </td>
                    <td class=TD>
                        <span class="line-clamp-2 [overflow-wrap:anywhere]" title=content_title(item)>{content}</span>
                    </td>
                    <td class=format!("{TD} overflow-hidden")>
                        <span class="block truncate" title=item.performed_by.clone()>{who}</span>
                    </td>
                    <td class=format!("{TD} text-xs {next_class}")>{next_due_cell(item)}</td>
                    {action}
                </tr>
            }
        })
        .collect_view();

    let cards = items
        .iter()
        .map(|item| {
            let name_class = if item.known {
                "min-w-0 truncate text-[15px] font-semibold text-ui-ink"
            } else {
                "min-w-0 truncate text-[15px] font-semibold text-ui-late-ink"
            };
            let name_title = (!item.known).then_some(UNKNOWN_TITLE);
            let chip = (!item.type_label.trim().is_empty()).then(|| {
                let label = item.type_label.clone();
                let title = label.clone();
                view! { <span class=CHIP_CARD title=title>{label}</span> }
            });
            let group = (!item.group_name.trim().is_empty()).then(|| {
                let g = item.group_name.clone();
                let title = g.clone();
                view! { <span class="max-w-[160px] truncate text-xs text-ui-muted" title=title>{g}</span> }
            });
            let action = if item.deletable && can_edit {
                let target = item.clone();
                view! {
                    <button type="button" class=DELETE_CARD on:click=move |_| on_delete.run(target.clone())>
                        "Xóa"
                    </button>
                }
                .into_any()
            } else if can_edit {
                view! { <span class=SHEET_NOTE title=SHEET_TITLE>"Sheet"</span> }.into_any()
            } else {
                ().into_any()
            };
            let body = match (item.form.trim().is_empty(), item.content.trim().is_empty()) {
                (true, true) => "—".to_string().into_any(),
                (false, true) => view! { <b>{format!("{}:", item.form)}</b>" —" }.into_any(),
                (true, false) => item.content.clone().into_any(),
                (false, false) => view! { <b>{format!("{}:", item.form)}</b>{format!(" {}", item.content)} }.into_any(),
            };
            let who = (!item.performed_by.trim().is_empty()).then(|| item.performed_by.clone());
            let next = (!item.next_due.is_empty()).then(|| {
                let overdue = item.next_overdue;
                let text = format!("Kỳ kế tiếp: {}", item.next_due);
                view! {
                    <span class=if overdue { "text-ui-late-ink" } else { "" }>
                        {text}
                        {overdue.then_some(" · quá hạn")}
                    </span>
                }
            });
            let footer = match (who, next) {
                (None, None) => None,
                (Some(w), None) => Some(view! { <span>{w}</span> }.into_any()),
                (None, Some(n)) => Some(n.into_any()),
                (Some(w), Some(n)) => Some(view! { <span>{w}" · "</span>{n} }.into_any()),
            };
            view! {
                <li class="flex flex-col gap-[3px] border-t border-ui-line-soft px-3 py-2.5 first:border-t-0">
                    <div class="flex min-h-9 items-center justify-between gap-2">
                        <span class="text-xs text-ui-muted">{item.date.clone()}</span>
                        {action}
                    </div>
                    <a href=format!("/equipment/{}", item.code) class="flex min-w-0 items-baseline gap-2 no-underline">
                        <span class="font-mono text-[13px] font-semibold text-ui-accent">{item.code.clone()}</span>
                        <span class=name_class title=name_title>{name_text(item)}</span>
                    </a>
                    <div class="flex min-w-0 flex-wrap items-center gap-1.5">{chip}{group}</div>
                    <p class="m-0 line-clamp-3 text-[13px] text-ui-ink-2 [overflow-wrap:anywhere]" title=content_title(item)>{body}</p>
                    {footer.map(|f| view! { <p class="m-0 text-xs text-ui-muted">{f}</p> })}
                </li>
            }
        })
        .collect_view();

    let message = if filtered {
        "Không có lần bảo trì nào phù hợp với bộ lọc.".to_string()
    } else {
        format!("Chưa có lần bảo trì nào trong năm {}.", year)
    };

    view! {
        <div class="flex flex-col gap-2 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <div class="hidden overflow-x-auto px-1.5 pt-2 md:block">
                <table class="w-full min-w-[980px] table-fixed border-separate border-spacing-0 text-[13px] [&_tbody_tr:last-child_td]:border-b-0">
                    <thead>
                        <tr>
                            <th scope="col" class=format!("{TH} w-[9%]")>"Ngày"</th>
                            <th scope="col" class=format!("{TH} w-[7%]")>"ID"</th>
                            <th scope="col" class=format!("{TH} w-[13%]")>"Tên thiết bị"</th>
                            <th scope="col" class=format!("{TH} w-[9%]")>"Loại"</th>
                            <th scope="col" class=format!("{TH} w-[8%]")>"Nhóm"</th>
                            <th scope="col" class=format!("{TH} w-[8%]")>"Hình thức"</th>
                            <th scope="col" class=format!("{TH} {content_width}")>"Nội dung"</th>
                            <th scope="col" class=format!("{TH} w-[11%]")>"Người thực hiện"</th>
                            <th scope="col" class=format!("{TH} w-[10%]")>"Kỳ kế tiếp"</th>
                            {can_edit.then(|| view! { <th scope="col" class=format!("{TH} w-[6%]")><span class="sr-only">"Xóa"</span></th> })}
                        </tr>
                    </thead>
                    <tbody>{table_rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden" class:hidden=empty>
                {cards}
            </ul>
            {empty
                .then(|| {
                    view! {
                        <p class="m-0 rounded-xl border border-ui-line bg-ui-surface px-4 py-10 text-center text-sm text-ui-ink-3 md:rounded-none md:border-0 md:py-12">
                            {message}
                        </p>
                    }
                })}
            <PhanTrang total=total page=page page_size=page_size q=q path=PATH unit="dòng" />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item() -> HistoryItem {
        HistoryItem {
            id: "1".into(),
            date: "14/12/2026".into(),
            code: "A0001".into(),
            name: "Amply".into(),
            type_label: "AMPLY".into(),
            group_name: "ÂM THANH".into(),
            form: "Định kỳ".into(),
            content: "Vệ sinh".into(),
            performed_by: "An".into(),
            helper: String::new(),
            note: String::new(),
            origin: "manual".into(),
            known: true,
            next_due: String::new(),
            next_overdue: false,
            deletable: true,
        }
    }

    #[test]
    fn content_title_appends_note() {
        let mut i = item();
        assert_eq!(content_title(&i), "Vệ sinh");
        i.note = "Thay cầu chì".into();
        assert_eq!(content_title(&i), "Vệ sinh\nGhi chú: Thay cầu chì");
    }
}
