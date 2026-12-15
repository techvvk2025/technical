//! Trang Lịch tháng (`/events`).

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_query_map, use_navigate};
use std::sync::Arc;
use super::khung::{Protected, err_text};
use super::chung::thousands;
use super::tab_lich::CalTabs;
use super::the_tiec::party_card;
use super::khop_beo::MatchSheet;

const WEEKDAYS: [&str; 7] = ["THỨ 2", "THỨ 3", "THỨ 4", "THỨ 5", "THỨ 6", "THỨ 7", "CN"];

// ---------------------------------------------------------------- Lịch Tháng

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
    let refetch = Callback::new(move |_: ()| data.refetch());
    view! {
        <Protected>
            <div class="lt">
                <CalTabs week=false/>
                <Transition fallback=|| view! { <p class="loading">"ĐANG TẢI LỊCH THÁNG…"</p> }>
                    {move || Suspend::new(async move {
                        match data.await {
                            Ok(pm) => view! { <MonthBody pm refetch/> }.into_any(),
                            Err(e) => view! { <p class="error">{err_text(&e)}</p> }.into_any(),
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
    let navigate = use_navigate();
    let is_admin = use_context::<UserInfo>().map(|u| u.is_admin).unwrap_or(false);
    let m = pm.month;
    let (year, month) = (m.year, m.month);
    let has = |day: u32| m.days.iter().any(|d| d.day == day);

    // Ngày được chọn lúc đầu: ?d= (khi quay lại từ chi tiết BEO), rồi hôm nay, rồi ngày đầu tiên có tiệc.
    let want = query.get_untracked().get("d").and_then(|v| v.parse::<u32>().ok());
    let today_d = m
        .today
        .strip_prefix(&format!("{year:04}-{month:02}-"))
        .and_then(|d| d.parse::<u32>().ok());
    let init = want
        .filter(|d| has(*d))
        .or(today_d.filter(|d| has(*d)))
        .or(m.days.first().map(|d| d.day))
        .unwrap_or(0);
    let sel = RwSignal::new(init);
    let sheet = RwSignal::new(None::<String>);

    let on_pick = move |ev: leptos::ev::Event| {
        let v = event_target_value(&ev);
        if let Some((y, mo)) = v.split_once('-') {
            if let (Ok(y), Ok(mo)) = (y.parse::<i32>(), mo.parse::<u32>()) {
                navigate(&format!("/events?y={y}&m={mo}"), Default::default());
            }
        }
    };

    let first = m.first_weekday as usize;
    let total_cells = (first + m.days_in_month as usize).div_ceil(7) * 7;
    let cells = (0..total_cells)
        .map(|i| {
            let day = i as i64 - first as i64 + 1;
            if day < 1 || day > i64::from(m.days_in_month) {
                return view! { <div class="lt-c off"></div> }.into_any();
            }
            let day = day as u32;
            let today_cls = if m.today == format!("{year:04}-{month:02}-{day:02}") { " today" } else { "" };
            match m.days.iter().find(|d| d.day == day) {
                None => view! { <div class=format!("lt-c{today_cls}")><i>{day}</i></div> }.into_any(),
                Some(d) => {
                    let level = if d.events >= 5 {
                        "h3"
                    } else if d.events >= 3 {
                        "h2"
                    } else {
                        "h1"
                    };
                    let (am, pmv, n) = (d.morning > 0, d.afternoon > 0, d.events);
                    view! {
                        <button
                            type="button"
                            class=move || format!("lt-c{today_cls}{}", if sel.get() == day { " sel" } else { "" })
                            on:click=move |_| sel.set(day)
                        >
                            <i>{day}</i>
                            <div class=format!("n {level}")>{n}</div>
                            <div class="d">
                                {am.then(|| view! { <u class="am"></u> })}
                                {pmv.then(|| view! { <u class="pm"></u> })}
                            </div>
                        </button>
                    }
                    .into_any()
                }
            }
        })
        .collect_view();

    let parties = Arc::new(pm.parties);
    let panel = move || {
        let d = sel.get();
        let list: Vec<Party> = parties.iter().filter(|p| p.day == d).cloned().collect();
        if d == 0 || list.is_empty() {
            return view! { <div class="lt-panel"><p class="lt-empty">"Tháng này chưa có tiệc."</p></div> }.into_any();
        }
        let guests: i64 = list.iter().map(|p| p.guests).sum();
        let wd = WEEKDAYS[(first + d as usize - 1) % 7];
        let head = format!("{wd}, {d:02}/{month:02} · {} TIỆC · {} KHÁCH", list.len(), thousands(guests));
        let section = |morning: bool| {
            let items: Vec<Party> = list.iter().filter(|p| p.morning == morning).cloned().collect();
            (!items.is_empty()).then(|| {
                let (cls, label) = if morning { ("lt-sl a", "☀ SÁNG") } else { ("lt-sl p", "☾ CHIỀU") };
                let cards = items.into_iter().map(|p| party_card(p, (year, month), is_admin, sheet)).collect_view();
                view! { <div class=cls>{label}</div>{cards} }
            })
        };
        view! {
            <div class="lt-panel">
                <h3>{head}</h3>
                <p>"Sắp xếp: FELIX trước, NORA sau"</p>
                {section(true)}
                {section(false)}
            </div>
        }
        .into_any()
    };

    view! {
        <div class="lt-split">
            <div class="lt-cal">
                <div class="lt-calhead">
                    <div class="lt-mb">
                        <A href=format!("/events?y={}&m={}", m.prev.0, m.prev.1) attr:class="lt-nav" attr:aria-label="Tháng trước">
                            <span>"◀"</span>
                        </A>
                        <div class="lt-month">
                            {format!("THÁNG {month}/{year} ▾")}
                            <input
                                type="month"
                                aria-label="Chọn tháng"
                                prop:value=format!("{year:04}-{month:02}")
                                on:change=on_pick
                            />
                        </div>
                        <A href=format!("/events?y={}&m={}", m.next.0, m.next.1) attr:class="lt-nav" attr:aria-label="Tháng sau">
                            <span>"▶"</span>
                        </A>
                    </div>
                    <div class="lt-sum">
                        <b>{format!("{} tiệc", thousands(m.total_events))}</b>
                        " - "
                        <b>{format!("{} khách", thousands(m.total_guests))}</b>
                    </div>
                    <div class="lt-dow">
                        {WEEKDAYS.map(|l| view! { <div>{l.replace("THỨ ", "T")}</div> }).into_iter().collect_view()}
                    </div>
                </div>
                <div class="lt-grid">{cells}</div>
                <div class="lt-legend">
                    <span><u class="am"></u>"Sáng"</span>
                    <span><u class="pm"></u>"Chiều"</span>
                    <span>"Số trong vòng tròn = số tiệc"</span>
                </div>
            </div>
            <div class="lt-side">{panel}</div>
        </div>
        {move || {
            sheet
                .get()
                .map(|key| view! { <MatchSheet key=key sheet refetch/> })
        }}
    }
}
