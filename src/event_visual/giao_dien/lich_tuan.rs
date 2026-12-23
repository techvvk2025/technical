//! Trang Lịch tuần (`/events/week`).

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::hooks::use_query_map;
use super::khung::{Protected, err_text};
use super::khoi_ngay::DayBlock;
use crate::components::ui::ExportButtons;

// ---------------------------------------------------------------- Lịch Tuần

#[component]
pub fn LichTuanPage() -> impl IntoView {
    let query = use_query_map();
    let data = Resource::new(
        move || {
            let q = query.get();
            (q.get("y").and_then(|v| v.parse::<i32>().ok()), q.get("w").and_then(|v| v.parse::<u32>().ok()))
        },
        |(y, w)| load_beo_week(y, w),
    );
    view! {
        <Protected>
            <div class="lt">
                <Transition fallback=|| view! { <p class="loading">"Đang tải lịch tuần…"</p> }>
                    {move || Suspend::new(async move {
                        match data.await {
                            Ok(w) => view! { <WeekBody w/> }.into_any(),
                            Err(e) => view! { <p class="error">{err_text(&e)}</p> }.into_any(),
                        }
                    })}
                </Transition>
            </div>
        </Protected>
    }
}

#[component]
fn WeekBody(w: BeoWeek) -> impl IntoView {
    let link = |(y, wk): (i32, u32)| format!("/events/week?y={y}&w={wk}");
    let (year, week) = (w.year, w.week);
    let body = if w.outside {
        view! { <div class="lt-note"><div>"∅"</div><b>"Không có dữ liệu"</b></div> }.into_any()
    } else {
        let empty = w.days.iter().all(|d| d.cards.is_empty()).then(|| {
            view! { <p class="lt-empty">"Chưa có phiếu trong tuần này."</p> }
        });
        // Xếp theo ngày, thứ 2 → CN: ngày đã qua nằm trên hôm nay, ngày sắp tới nằm dưới. Chỉ khối Hôm nay mở sẵn.
        let mut days = w.days.clone();
        days.sort_by(|a, b| a.date.cmp(&b.date));
        view! {
            {empty}
            <div class="lt-days">{days.into_iter().map(|d| view! { <DayBlock d year week/> }).collect_view()}</div>
        }
        .into_any()
    };
    // `<a>` thường (router vẫn bắt cú bấm): `<A>` tự gắn aria-current="page" vì chỉ so đường dẫn.
    view! {
        <header class="lt-stk">
            <h1>"Lịch tiệc tuần"</h1>
            <div class="lt-wk" role="group" aria-label="Chọn tuần">
                <a href=link(w.prev) class="lt-btn" aria-label="Tuần trước">"‹"</a>
                <b>{format!("Tuần {} · {} – {}", w.week, w.from, w.to)}</b>
                <a href=link(w.next) class="lt-btn" aria-label="Tuần sau">"›"</a>
            </div>
            <a href="/events/week" class="lt-btn">"Hôm nay"</a>
            <span class="lt-n">{format!("{} phiếu", w.total)}</span>
            <span class="lt-xuat"><ExportButtons query=format!("loai=tuan&y={year}&w={week}") feature="events.export" path="/events/xuat"/></span>
        </header>
        {body}
    }
}
