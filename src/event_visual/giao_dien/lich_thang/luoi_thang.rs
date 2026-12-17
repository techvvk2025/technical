//! Lưới tháng T2–CN của Lịch tiệc tháng: số ngày, vòng tròn số tiệc (3 mức), vạch sáng/chiều, nhãn Hôm nay.
//! Ô là nút bấm khi ngày có tiệc hoặc là hôm nay; ô trống khác chỉ là khung.

use crate::event_visual::api::*;
use leptos::prelude::*;

const DOW: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

const CELL: &str = "flex min-h-[84px] flex-col gap-1.5 rounded-lg border bg-ui-surface p-1.5 text-left text-ui-ink max-md:min-h-14 max-md:items-center max-md:gap-0.5 max-md:rounded-md max-md:p-[3px]";

/// Count ring colour by number of parties: under 3, 3-4, 5 or more (thresholds kept from the old page).
fn ring_class(events: i64) -> &'static str {
    // Full class names must appear literally for Tailwind to generate them.
    if events >= 5 {
        "inline-flex h-[26px] min-w-[26px] items-center justify-center rounded-full bg-ui-count-3-bg text-[13px] font-bold text-ui-count-3-ink max-md:h-5 max-md:min-w-5 max-md:text-[11px]"
    } else if events >= 3 {
        "inline-flex h-[26px] min-w-[26px] items-center justify-center rounded-full bg-ui-count-2-bg text-[13px] font-bold text-ui-count-2-ink max-md:h-5 max-md:min-w-5 max-md:text-[11px]"
    } else {
        "inline-flex h-[26px] min-w-[26px] items-center justify-center rounded-full bg-ui-count-1-bg text-[13px] font-bold text-ui-count-1-ink max-md:h-5 max-md:min-w-5 max-md:text-[11px]"
    }
}

#[component]
pub(super) fn LuoiThang(month: MonthView, sel: RwSignal<u32>, today_day: Option<u32>) -> impl IntoView {
    let first = month.first_weekday as usize;
    let total_cells = (first + month.days_in_month as usize).div_ceil(7) * 7;
    let cells = (0..total_cells)
        .map(|i| {
            let day = i as i64 - first as i64 + 1;
            if day < 1 || day > i64::from(month.days_in_month) {
                return view! { <div class="min-h-[84px] max-md:min-h-14"></div> }.into_any();
            }
            let day = day as u32;
            let is_today = today_day == Some(day);
            let info = month.days.iter().find(|d| d.day == day);
            if info.is_none() && !is_today {
                return view! {
                    <div class=format!("{CELL} border-ui-line")>
                        <b class="text-sm max-md:text-xs">{day}</b>
                    </div>
                }
                .into_any();
            }
            let (ring, am, pm) = match info {
                Some(d) => (Some((d.events, ring_class(d.events))), d.morning > 0, d.afternoon > 0),
                None => (None, false, false),
            };
            let today_label = is_today.then(|| {
                view! { <span class="whitespace-nowrap text-[10px] font-semibold text-ui-accent max-[1180px]:hidden">"Hôm nay"</span> }
            });
            let num_cls = if is_today { "text-sm text-ui-accent max-md:text-xs" } else { "text-sm max-md:text-xs" };
            view! {
                <button
                    type="button"
                    aria-pressed=move || (sel.get() == day).to_string()
                    class=move || {
                        if sel.get() == day {
                            format!("{CELL} cursor-pointer border-ui-accent-2 ring-2 ring-inset ring-ui-accent-2 max-md:bg-ui-accent-bg-soft")
                        } else {
                            format!("{CELL} cursor-pointer border-ui-line hover:bg-ui-chip-soft")
                        }
                    }
                    on:click=move |_| sel.set(day)
                >
                    <span class="flex w-full items-center justify-between max-md:justify-center">
                        <b class=num_cls>{day}</b>
                        {today_label}
                    </span>
                    <span class="flex w-full flex-1 items-center justify-center">
                        {ring.map(|(n, cls)| view! { <span class=cls>{n}</span> })}
                    </span>
                    <span class="flex w-full gap-[3px] max-md:gap-0.5">
                        {if am {
                            view! { <span title="Sáng" class="h-1 flex-1 rounded-sm bg-ui-am max-md:h-[3px]"></span> }.into_any()
                        } else {
                            view! { <span class="flex-1"></span> }.into_any()
                        }}
                        {if pm {
                            view! { <span title="Chiều" class="h-1 flex-1 rounded-sm bg-ui-pm max-md:h-[3px]"></span> }.into_any()
                        } else {
                            view! { <span class="flex-1"></span> }.into_any()
                        }}
                    </span>
                </button>
            }
            .into_any()
        })
        .collect_view();

    // `[display:grid]` instead of the `grid` utility: `.event-visual .grid` in public/event-visual.css would override the columns.
    view! {
        <section class="flex min-w-0 flex-[1_1_520px] flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface p-2.5 max-md:gap-1 max-md:p-1.5">
            <div class="[display:grid] grid-cols-7 items-center gap-1.5 max-md:gap-[3px]">
                {DOW.map(|l| view! { <div class="text-center text-xs font-semibold text-ui-muted max-md:text-[11px]">{l}</div> }).into_iter().collect_view()}
            </div>
            <div class="[display:grid] grid-cols-7 gap-1.5 max-md:gap-[3px]">{cells}</div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_level_by_party_count() {
        assert!(ring_class(1).contains("count-1"));
        assert!(ring_class(2).contains("count-1"));
        assert!(ring_class(3).contains("count-2"));
        assert!(ring_class(4).contains("count-2"));
        assert!(ring_class(5).contains("count-3"));
        assert!(ring_class(12).contains("count-3"));
    }
}
