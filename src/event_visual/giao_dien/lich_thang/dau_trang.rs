//! Khối đầu trang Lịch tiệc tháng: tiêu đề, ‹ tháng ▾ ›, tổng số tiệc/khách, nút Hôm nay, nút Xuất (Excel · CSV).

use super::super::chung::thousands;
use crate::components::ui::ExportButtons;
use crate::event_visual::api::*;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;

// Plain `<a>` (the router still handles the click): `<A>` would set aria-current="page" because only the path is compared.
const NAV_BTN: &str = "flex size-10 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface text-sm text-ui-ink! no-underline hover:bg-ui-chip-soft max-md:size-[2.375rem]";

#[component]
pub(super) fn DauTrang(month: MonthView, sel: RwSignal<u32>, today_day: Option<u32>) -> impl IntoView {
    let navigate = use_navigate();
    let (year, mon) = (month.year, month.month);
    let on_pick = {
        let navigate = navigate.clone();
        move |ev: leptos::ev::Event| {
            let v = event_target_value(&ev);
            if let Some((y, mo)) = v.split_once('-') {
                if let (Ok(y), Ok(mo)) = (y.parse::<i32>(), mo.parse::<u32>()) {
                    navigate(&format!("/events?y={y}&m={mo}"), Default::default());
                }
            }
        }
    };
    // Back to the current month: a different month changes the URL (the page reloads and `initial_day` picks today);
    // the current month only needs the selection moved to today.
    let go_today = move |_| {
        navigate("/events", NavigateOptions { replace: true, ..Default::default() });
        if let Some(t) = today_day {
            sel.set(t);
        }
    };
    view! {
        <header class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
            <h1 class="m-0 whitespace-nowrap text-[1.75rem] font-bold max-md:order-1 max-md:text-xl">"Lịch tiệc tháng"</h1>
            <div class="contents md:flex md:flex-wrap md:items-center md:gap-2">
                <span class="flex items-center gap-1.5 whitespace-nowrap text-sm max-md:order-2 max-md:ml-auto max-md:text-xs md:order-2">
                    <b>{format!("{} tiệc", thousands(month.total_events))}</b>
                    " · "
                    <b>{format!("{} khách", thousands(month.total_guests))}</b>
                </span>
                <div class="max-md:order-3 max-md:grid max-md:w-full max-md:grid-cols-[2.375rem_minmax(0,1fr)_2.375rem_auto] max-md:items-center max-md:gap-1.5 md:contents">
                    <div role="group" aria-label="Chọn tháng" class="max-md:contents md:order-1 md:flex md:items-center md:gap-1">
                        <a href=format!("/events?y={}&m={}", month.prev.0, month.prev.1) class=NAV_BTN aria-label="Tháng trước">
                            "‹"
                        </a>
                        <span class="relative flex min-h-10 items-center justify-center rounded-lg border border-ui-line-strong bg-ui-surface px-3.5 text-sm font-semibold max-md:min-h-[2.375rem]">
                            {format!("Tháng {mon}/{year} ▾")}
                            <input
                                type="month"
                                aria-label="Chọn tháng"
                                class="absolute inset-0 size-full min-w-0! cursor-pointer border-0! p-0! opacity-0"
                                prop:value=format!("{year:04}-{mon:02}")
                                on:change=on_pick
                            />
                        </span>
                        <a href=format!("/events?y={}&m={}", month.next.0, month.next.1) class=NAV_BTN aria-label="Tháng sau">
                            "›"
                        </a>
                    </div>
                    <button
                        type="button"
                        class="flex min-h-10 cursor-pointer items-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-3.5 text-sm text-ui-ink hover:bg-ui-chip-soft max-md:min-h-[2.375rem] max-md:rounded-lg md:order-3"
                        on:click=go_today
                    >
                        "Hôm nay"
                    </button>
                </div>
                <div class="max-md:order-4 max-md:ml-auto md:order-4">
                    <ExportButtons query=format!("loai=thang&y={year}&m={mon}") feature="events.export" path="/events/xuat"/>
                </div>
            </div>
        </header>
    }
}
