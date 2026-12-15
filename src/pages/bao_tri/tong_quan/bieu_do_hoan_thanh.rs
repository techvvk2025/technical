//! "Hoàn thành theo tuần / theo tháng": plan vs done per column.

use leptos::prelude::*;

use crate::api::maintenance_overview::Bar;
use crate::components::format::fmt_int;
use crate::components::ui::SectionCard;

/// Bar height in percent of the tallest plan (rounded down, so server and browser print the same string).
fn percent(value: i64, max_plan: i64) -> i64 {
    if max_plan <= 0 {
        0
    } else {
        (value * 100 / max_plan).clamp(0, 100)
    }
}

#[component]
pub fn CompletionChart(#[prop(into)] label: String, quarter: bool, bars: Vec<Bar>) -> impl IntoView {
    let title = if quarter { "Hoàn thành theo tháng" } else { "Hoàn thành theo tuần" };
    let max_plan = bars.iter().map(|b| b.plan).max().unwrap_or(0);
    let body = if max_plan <= 0 {
        view! { <p class="px-4 pb-4 text-sm text-ui-muted md:px-5 md:pb-5">"Chưa có việc bảo trì nào trong kỳ."</p> }.into_any()
    } else {
        let columns = bars
            .into_iter()
            .map(|b| {
                let title = (!b.range.is_empty()).then(|| b.range.clone());
                let (plan_h, done_h) = (percent(b.plan, max_plan), percent(b.done, max_plan));
                view! {
                    <div class="flex min-w-0 flex-1 flex-col items-center gap-1 md:gap-1.5" title=title>
                        <div class="flex h-[120px] w-full items-end justify-center gap-[3px] md:h-[160px] md:gap-1">
                            <div class="w-3.5 rounded-t-[3px] bg-ui-plan md:w-[18px]" style=format!("height: {plan_h}%")></div>
                            <div class="w-3.5 rounded-t-[3px] bg-ui-accent-2 md:w-[18px]" style=format!("height: {done_h}%")></div>
                        </div>
                        <div class="text-xs text-ui-muted">{b.label}</div>
                        <div class="text-xs">{format!("{}/{}", fmt_int(b.done), fmt_int(b.plan))}</div>
                    </div>
                }
            })
            .collect_view();
        view! {
            <div class="flex flex-col gap-3 px-4 pb-4 pt-1 md:gap-3.5 md:px-5 md:pb-5 md:pt-1.5">
                <div class="flex gap-4 text-xs text-ui-ink-3">
                    <span class="flex items-center gap-1.5">
                        <span class="inline-block h-2.5 w-2.5 rounded-[2px] bg-ui-plan"></span>
                        "Kế hoạch"
                    </span>
                    <span class="flex items-center gap-1.5">
                        <span class="inline-block h-2.5 w-2.5 rounded-[2px] bg-ui-accent-2"></span>
                        "Đã hoàn thành"
                    </span>
                </div>
                <div class="flex gap-2 border-b border-ui-line pb-1 md:gap-3">{columns}</div>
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
    fn heights_are_relative_to_the_tallest_plan_and_round_down() {
        assert_eq!(percent(4, 4), 100);
        assert_eq!(percent(1, 4), 25);
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(0, 4), 0);
        assert_eq!(percent(5, 0), 0);
    }
}
