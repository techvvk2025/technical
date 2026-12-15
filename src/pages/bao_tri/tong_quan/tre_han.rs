//! "Trễ hạn": late jobs, longest first. Table on desktop, list on phones; "Xem cả N" expands in place.

use leptos::prelude::*;

use crate::api::maintenance_overview::LateRow;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

/// Rows shown before "Xem cả N việc trễ hạn".
const SHOWN: usize = 5;

fn visible(rows: &[LateRow], expanded: bool) -> Vec<LateRow> {
    if expanded {
        rows.to_vec()
    } else {
        rows.iter().take(SHOWN).cloned().collect()
    }
}

fn desktop_chip(days: i64) -> String {
    if days <= 0 {
        "Hôm nay".to_string()
    } else {
        format!("{days} ngày")
    }
}

fn phone_chip(days: i64) -> String {
    if days <= 0 {
        "Hôm nay".to_string()
    } else {
        format!("Trễ {days} ngày")
    }
}

#[component]
pub fn LateList(late: i64, rows: Vec<LateRow>) -> impl IntoView {
    // Only read synchronously (view closures and the click handler), never inside async code.
    let expanded = RwSignal::new(false);
    let scope = format!("{} việc · xếp theo số ngày trễ", fmt_int(late));
    let scope_phone = format!("{} việc", fmt_int(late));
    if late <= 0 {
        return view! {
            <SectionCard title="Trễ hạn" scope=scope scope_phone=scope_phone>
                <p class="px-4 pb-4 text-sm text-ui-muted md:px-5 md:pb-5">"Không có việc trễ hạn."</p>
            </SectionCard>
        }
        .into_any();
    }
    let total_rows = rows.len() as i64;
    let desktop_rows = rows.clone();
    let phone_rows = rows;
    view! {
        <SectionCard title="Trễ hạn" scope=scope scope_phone=scope_phone>
            <div class="hidden overflow-x-auto px-1.5 pb-1.5 md:block">
                <table class="w-full min-w-[320px] border-collapse text-sm">
                    <thead>
                        <tr class="text-left text-xs font-semibold text-ui-muted">
                            <th class="w-[14%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Mã"</th>
                            <th class="w-[56%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Thiết bị"</th>
                            <th class="w-[24%] border-b border-ui-line-soft px-3.5 py-[11px] font-semibold">"Trễ"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {move || {
                            let list = visible(&desktop_rows, expanded.get());
                            let last = list.len().saturating_sub(1);
                            list.into_iter()
                                .enumerate()
                                .map(|(i, r)| {
                                    let border = if i == last { "" } else { "border-b border-ui-line-soft" };
                                    view! {
                                        <tr>
                                            <td class=format!("px-3.5 py-[11px] {border}")>{r.code}</td>
                                            <td class=format!("px-3.5 py-[11px] [overflow-wrap:anywhere] {border}")>{r.name}</td>
                                            <td class=format!("px-3.5 py-[11px] {border}")>
                                                <span class="whitespace-nowrap rounded-full bg-ui-late-bg px-2 py-[3px] text-xs text-ui-late-ink">
                                                    {desktop_chip(r.days)}
                                                </span>
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()
                        }}
                    </tbody>
                </table>
            </div>
            <ul class="m-0 list-none p-0 md:hidden">
                {move || {
                    visible(&phone_rows, expanded.get())
                        .into_iter()
                        .map(|r| {
                            view! {
                                <li class="flex flex-col gap-1 border-t border-ui-line-soft px-4 py-3">
                                    <div class="flex items-center justify-between gap-2 text-xs text-ui-muted">
                                        <span>{r.code}</span>
                                        <span class="whitespace-nowrap rounded-full bg-ui-late-bg px-2 py-0.5 text-ui-late-ink">
                                            {phone_chip(r.days)}
                                        </span>
                                    </div>
                                    <div class="text-sm [overflow-wrap:anywhere]">{r.name}</div>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            {move || {
                (expanded.get() && late > total_rows)
                    .then(|| view! {
                        <p class="m-0 px-4 pb-2 text-sm text-ui-muted md:px-5">
                            {format!("Còn {} việc trễ hạn khác", fmt_int(late - total_rows))}
                        </p>
                    })
            }}
            {(late > SHOWN as i64)
                .then(|| view! {
                    <div class="flex border-t border-ui-line-soft md:border-t-0">
                        <button
                            type="button"
                            class="min-h-11 cursor-pointer border-0 bg-transparent px-4 text-left text-sm font-semibold text-ui-accent md:min-h-7 md:px-5 md:pb-4"
                            on:click=move |_| expanded.update(|e| *e = !*e)
                        >
                            {move || {
                                if expanded.get() { "Thu gọn".to_string() } else { format!("Xem cả {} việc trễ hạn ›", fmt_int(late)) }
                            }}
                        </button>
                    </div>
                })}
        </SectionCard>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(n: i64) -> LateRow {
        LateRow { code: format!("C{n}"), name: String::new(), days: n }
    }

    #[test]
    fn collapsed_shows_five_and_expanded_shows_all() {
        let rows: Vec<LateRow> = (0..8).map(row).collect();
        assert_eq!(visible(&rows, false).len(), 5);
        assert_eq!(visible(&rows, true).len(), 8);
        assert_eq!(visible(&rows[..3], false).len(), 3);
    }

    #[test]
    fn chips_say_today_for_zero_days() {
        assert_eq!(desktop_chip(0), "Hôm nay");
        assert_eq!(phone_chip(0), "Hôm nay");
        assert_eq!(desktop_chip(4), "4 ngày");
        assert_eq!(phone_chip(4), "Trễ 4 ngày");
    }
}
