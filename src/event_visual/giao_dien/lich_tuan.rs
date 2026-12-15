//! Trang Lịch tuần (`/events/week`).

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;
use super::khung::{Protected, err_text};
use super::tab_lich::CalTabs;
use super::khoi_ngay::{DayBlock, PastDay};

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
                <CalTabs week=true/>
                <Transition fallback=|| view! { <p class="loading">"ĐANG TẢI LỊCH TUẦN…"</p> }>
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
        // Ngày đã qua (nhỏ hơn hôm nay) thu gọn; còn lại: HÔM NAY luôn đứng đầu, rồi các ngày sắp tới theo thứ tự ngày.
        let (mut live, past): (Vec<BeoDay>, Vec<BeoDay>) = w.days.iter().cloned().partition(|d| d.date >= w.today);
        live.sort_by_key(|d| (!d.is_today, d.date.clone()));
        let live_view = (!live.is_empty()).then(|| {
            view! {
                <div class="lt-days">
                    {live.into_iter().map(|d| view! { <DayBlock d year week/> }).collect_view()}
                </div>
            }
        });
        let past_view = (!past.is_empty()).then(|| {
            let head = format!("NGÀY ĐÃ QUA ({}) · BẤM ĐỂ XEM", past.len());
            view! {
                <div class="lt-pasthead">{head}</div>
                <div class="lt-days">
                    {past.into_iter().map(|d| view! { <PastDay d year week/> }).collect_view()}
                </div>
            }
        });
        view! { {empty}{live_view}{past_view} }.into_any()
    };
    view! {
        <div class="lt-stk">
            <div class="lt-btnrow">
                <A href=link(w.prev) attr:class="lt-btn">"◀ TUẦN TRƯỚC"</A>
                <A href="/events/week" attr:class="lt-btn">"HÔM NAY"</A>
                <A href=link(w.next) attr:class="lt-btn">"TUẦN SAU ▶"</A>
            </div>
            <div class="lt-wk">
                <span>{format!("TUẦN {} · {} – {}", w.week, w.from, w.to)}</span>
                <span>{format!("{} PHIẾU", w.total)}</span>
            </div>
        </div>
        {body}
    }
}
