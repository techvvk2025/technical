//! Calendar mode of the monthly page: one card per week (week number, day range, Mon-Sun strip, device count) and the
//! devices of that week as "code . name" cells (3 columns on desktop, 1 on phones). A plain component.

use leptos::prelude::*;

use crate::api::monthly::CalendarWeek;

const WEEKDAYS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

#[component]
pub fn LichTuan(year: i32, month: u32, weeks: Vec<CalendarWeek>, truncated: bool) -> impl IntoView {
    let cards = weeks
        .into_iter()
        .map(|cw| {
            let CalendarWeek { week, entries } = cw;
            let count = entries.len();
            let strip = week
                .days
                .iter()
                .zip(WEEKDAYS)
                .map(|(d, weekday)| {
                    let class = if d.in_month {
                        "flex size-7 items-center justify-center rounded-md bg-ui-line-soft text-xs text-ui-ink"
                    } else {
                        "flex size-7 items-center justify-center rounded-md text-xs text-[#9aa0a6]"
                    };
                    view! {
                        <div class="flex flex-col items-center gap-0.5">
                            <span class="text-[0.5625rem] text-[#8a9098]">{weekday}</span>
                            <span class=class>{d.day}</span>
                        </div>
                    }
                })
                .collect_view();
            let body = if entries.is_empty() {
                // A week without devices: only the card head (week, dates, "0 thiết bị"), no sentence (spec I4)
                ().into_any()
            } else {
                let cells = entries
                    .into_iter()
                    .map(|e| {
                        let href = format!("/equipment/{}", e.code);
                        let title = if e.tip.is_empty() { e.name.clone() } else { format!("{} · {}", e.name, e.tip) };
                        view! {
                            <a
                                href=href
                                title=title
                                class="flex min-w-0 items-center gap-2 rounded-lg bg-ui-bg px-2.5 py-1.5 text-xs text-ui-ink no-underline"
                            >
                                <span class="shrink-0 font-mono font-semibold text-ui-accent">{e.code}</span>
                                <span class="min-w-0 flex-1 truncate">{e.name}</span>
                            </a>
                        }
                    })
                    .collect_view();
                view! { <div class="grid grid-cols-1 gap-1.5 md:grid-cols-3">{cells}</div> }.into_any()
            };
            view! {
                <section class="flex flex-col gap-2.5 rounded-xl border border-ui-line bg-ui-surface px-4 py-3">
                    <div class="flex flex-wrap items-center justify-between gap-2.5">
                        <div>
                            <p class="m-0 text-[0.9375rem] font-bold text-ui-ink">{format!("Tuần {}", week.week)}</p>
                            <p class="m-0 text-xs text-ui-muted">{week.range.clone()}</p>
                        </div>
                        <div class="flex items-center gap-3">
                            <div class="flex gap-1">{strip}</div>
                            <span class="rounded-full bg-ui-accent-bg px-2.5 py-[3px] text-xs font-semibold text-ui-accent">
                                {format!("{count} thiết bị")}
                            </span>
                        </div>
                    </div>
                    {body}
                </section>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-2.5" aria-label=format!("Lịch tháng {month}/{year}")>{cards}</div>
        {truncated
            .then(|| {
                view! {
                    <p class="m-0 text-xs text-ui-warn-ink">
                        "Có nhiều dòng hơn mức hiển thị được. Hãy dùng bộ lọc Loại hoặc Nhóm để thu hẹp."
                    </p>
                }
            })}
    }
}
