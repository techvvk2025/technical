//! Trang Lịch tiệc tháng (`/events`): ghép đầu trang, lưới tháng và danh sách tiệc của ngày đang chọn.
//! Mỗi khối một file: `dau_trang.rs`, `luoi_thang.rs`, `danh_sach_ngay.rs`; thẻ tiệc ở `../the_tiec.rs`.

mod danh_sach_ngay;
mod dau_trang;
mod luoi_thang;

use super::chung::initial_day;
use super::khop_beo::MatchSheet;
use super::khung::{err_text, Protected};
use crate::components::ui::{errors_visible, LoadError};
use crate::event_visual::api::*;
use crate::state::UserContext;
use danh_sach_ngay::DanhSachNgay;
use dau_trang::DauTrang;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use luoi_thang::LuoiThang;
use std::sync::Arc;

#[component]
pub fn LichThangPage() -> impl IntoView {
    let query = use_query_map();
    let data = Resource::new(
        move || {
            let q = query.get();
            (q.get("y").and_then(|v| v.parse::<i32>().ok()), q.get("m").and_then(|v| v.parse::<u32>().ok()))
        },
        |(y, m)| load_party_month(y, m),
    );
    let user = expect_context::<UserContext>();
    let refetch = Callback::new(move |_: ()| data.refetch());
    view! {
        <Protected>
            <div class="flex flex-col gap-2.5 text-ui-ink">
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        match data.await {
                            Ok(pm) => view! { <MonthBody pm refetch/> }.into_any(),
                            Err(e) => {
                                // Only an Admin sees the error (I4/J4); everyone else gets an empty area.
                                let show = errors_visible(user).await;
                                // `ErrorNotice` uses the dark-theme palette (rose-200 on rose-400/10), only readable inside `.theme-warm`; the message line is rose-200/80 (contrast 4.45), so force full opacity (6.0).
                                view! { <div class="theme-warm [&_p]:text-rose-200!"><LoadError show title="Không tải được lịch tiệc" message=err_text(&e)/></div> }.into_any()
                            }
                        }
                    })}
                </Transition>
            </div>
        </Protected>
    }
}

#[component]
fn MonthBody(pm: PartyMonth, refetch: Callback<()>) -> impl IntoView {
    let query = use_query_map();
    let is_admin = use_context::<UserInfo>().map(|u| u.is_admin).unwrap_or(false);
    let m = pm.month;
    let (year, month) = (m.year, m.month);

    // Selected day on open: see `initial_day` (today in the current month, ?d= when coming back, else first party day).
    let want = query.get_untracked().get("d").and_then(|v| v.parse::<u32>().ok());
    let today_day = m
        .today
        .strip_prefix(&format!("{year:04}-{month:02}-"))
        .and_then(|d| d.parse::<u32>().ok());
    let party_days: Vec<u32> = m.days.iter().map(|d| d.day).collect();
    let sel = RwSignal::new(initial_day(today_day, want, &party_days));
    let sheet = RwSignal::new(None::<String>);

    view! {
        <DauTrang month=m.clone() sel today_day/>
        <div class="flex flex-wrap items-start gap-2.5">
            <LuoiThang month=m.clone() sel today_day/>
            <DanhSachNgay
                parties=Arc::new(pm.parties)
                first_weekday=m.first_weekday
                year
                month
                sel
                today_day
                next_party=pm.next_party
                is_admin
                sheet
            />
        </div>
        {move || {
            sheet
                .get()
                .map(|key| view! { <MatchSheet key=key sheet refetch/> })
        }}
    }
}
