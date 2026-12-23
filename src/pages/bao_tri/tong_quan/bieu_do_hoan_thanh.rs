//! "Hoàn thành theo tuần / theo tháng": one stacked column per week or month (người dùng chốt 22/12/2026).
//! Từ dưới lên: Đã hoàn thành (xanh lá) · Sắp đến hạn (vàng) · Trễ hạn (đỏ); phần nào bằng 0 thì không hiện. Số nằm
//! trong từng phần, tổng ở dưới cột. Cả kỳ lọc sau hôm nay thì phần kế hoạch đổi sang xanh da trời.

use leptos::prelude::*;

use crate::api::maintenance_overview::Bar;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

const DONE: &str = "bg-ui-bar-done text-[#fff]";
const DUE: &str = "bg-ui-bar-due text-ui-ink";
const LATE: &str = "bg-ui-bar-late text-[#fff]";
const FUTURE: &str = "bg-ui-bar-future text-ui-ink";
/// Lowest height of a segment in px, so its number always fits.
const SEGMENT_MIN: i64 = 18;

/// Column height in percent of the tallest column (rounded down, so server and browser print the same string).
fn percent(value: i64, max: i64) -> i64 {
    if max <= 0 {
        0
    } else {
        (value * 100 / max).clamp(0, 100)
    }
}

/// The non-empty segments, bottom to top: (label, colours, jobs).
fn segments(done: i64, upcoming: i64, late: i64, future: bool) -> Vec<(&'static str, &'static str, i64)> {
    let due = if future { ("Kế hoạch dự kiến", FUTURE, upcoming) } else { ("Sắp đến hạn", DUE, upcoming) };
    [("Đã hoàn thành", DONE, done), due, ("Trễ hạn", LATE, late)].into_iter().filter(|s| s.2 > 0).collect()
}

/// Hover text: week range, then each segment, then the total.
fn tooltip(b: &Bar, parts: &[(&str, &str, i64)]) -> String {
    let head = if b.range.is_empty() { b.label.clone() } else { format!("{} ({})", b.label, b.range) };
    std::iter::once(head)
        .chain(parts.iter().map(|(name, _, n)| format!("{name}: {}", fmt_int(*n))))
        .chain(std::iter::once(format!("Tổng: {}", fmt_int(b.plan()))))
        .collect::<Vec<_>>()
        .join("\n")
}

#[component]
pub fn CompletionChart(#[prop(into)] label: String, quarter: bool, future: bool, bars: Vec<Bar>) -> impl IntoView {
    let title = if quarter { "Hoàn thành theo tháng" } else { "Hoàn thành theo tuần" };
    let max = bars.iter().map(Bar::plan).max().unwrap_or(0);
    let body = if max <= 0 {
        // No job in the period: keep the title and scope, no sentence (spec I4)
        ().into_any()
    } else {
        let sum = |f: fn(&Bar) -> i64| bars.iter().map(f).sum::<i64>();
        let legend = segments(sum(|b| b.done), sum(|b| b.upcoming), sum(|b| b.late), future)
            .into_iter()
            .map(|(name, colour, _)| {
                view! {
                    <span class="flex items-center gap-1.5">
                        <span class=format!("inline-block h-2.5 w-2.5 rounded-[2px] {colour}")></span>
                        {name}
                    </span>
                }
            })
            .collect_view();
        let columns = bars
            .into_iter()
            .map(|b| {
                let parts = segments(b.done, b.upcoming, b.late, future);
                let tip = tooltip(&b, &parts);
                // 2px gaps between segments are part of the lowest height
                let low = parts.len() as i64 * (SEGMENT_MIN + 2);
                let style = format!("height: {}%; min-height: {low}px", percent(b.plan(), max));
                let stack = parts
                    .into_iter()
                    .rev()
                    .map(|(_, colour, n)| {
                        view! {
                            <div
                                class=format!("thanh-3d doc flex items-center justify-center text-xs font-semibold leading-none {colour}")
                                style=format!("flex: {n} 1 0px; min-height: {SEGMENT_MIN}px")
                            >
                                {fmt_int(n)}
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="noi-3d nen flex min-w-0 flex-1 flex-col items-center gap-1 md:gap-1.5" title=tip>
                        <div class="flex h-[9.375rem] w-full items-end justify-center border-b border-ui-line md:h-[11.875rem]">
                            <div class="flex w-9 flex-col gap-0.5 overflow-hidden rounded-t md:w-12" style=style>{stack}</div>
                        </div>
                        <div class="text-sm font-semibold">{fmt_int(b.plan())}</div>
                        <div class="text-xs text-ui-muted">{b.label.clone()}</div>
                    </div>
                }
            })
            .collect_view();
        view! {
            <div class="flex flex-col gap-3 px-4 pb-4 pt-3 md:gap-3.5 md:px-5 md:pb-5 md:pt-1.5">
                <div class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-ui-ink-3">{legend}</div>
                <div class="flex">{columns}</div>
            </div>
        }
        .into_any()
    };
    view! {
        <SectionCard title=title scope=label>
            {body}
        </SectionCard>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_are_relative_to_the_tallest_column_and_round_down() {
        assert_eq!(percent(4, 4), 100);
        assert_eq!(percent(1, 4), 25);
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(0, 4), 0);
        assert_eq!(percent(5, 0), 0);
    }

    #[test]
    fn only_non_empty_segments_and_blue_for_a_future_period() {
        assert_eq!(segments(2, 0, 4, false), [("Đã hoàn thành", DONE, 2), ("Trễ hạn", LATE, 4)]);
        assert_eq!(segments(0, 3, 0, false), [("Sắp đến hạn", DUE, 3)]);
        assert_eq!(segments(0, 3, 0, true), [("Kế hoạch dự kiến", FUTURE, 3)]);
        assert!(segments(0, 0, 0, false).is_empty());
    }

    #[test]
    fn tooltip_lists_range_parts_and_total() {
        let b = Bar { label: "Tuần 1".into(), range: "01/12 – 06/12".into(), done: 1, upcoming: 0, late: 4 };
        assert_eq!(tooltip(&b, &segments(1, 0, 4, false)), "Tuần 1 (01/12 – 06/12)\nĐã hoàn thành: 1\nTrễ hạn: 4\nTổng: 5");
    }
}
