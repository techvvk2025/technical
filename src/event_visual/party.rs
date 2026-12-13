//! Mục LỊCH TIỆC: hai thẻ Lịch Tháng (tiệc từ Google Sheet, mở mặc định) và Lịch Tuần (phiếu BEO từ mail).
//! Bố cục theo ảnh mockup đã duyệt. Tiệc đã ghép được phiếu BEO (khớp trên 80%) có nút "XEM PHIẾU BEO ›" và hiện
//! tên theo BEO (tên chính thức); chưa ghép thì chỉ có nhãn "Tiệc chưa gửi beo" (không bấm được).
//! Quản trị viên bấm chip "khớp %" để xem từng tiêu chí và xác nhận hoặc đổi phiếu thủ công.

use super::stage_text::{card_line, day_total_lines};
use super::app::{err_text, Protected};
use crate::event_visual::api::*;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use std::sync::Arc;

const WEEKDAYS: [&str; 7] = ["THỨ 2", "THỨ 3", "THỨ 4", "THỨ 5", "THỨ 6", "THỨ 7", "CN"];

fn thousands(n: i64) -> String {
    crate::components::format::fmt_int(n)
}

/// Màu nhãn sảnh: Nora màu tím, còn lại (Felix và sảnh khác) màu xanh.
fn hall_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "lt-hall n"
    } else {
        "lt-hall"
    }
}

/// Hai thẻ ở đầu trang: Lịch Tháng (mặc định) và Lịch Tuần.
#[component]
fn CalTabs(week: bool) -> impl IntoView {
    view! {
        <div class="lt-tabs">
            <A href="/events" attr:class=if week { "lt-tab" } else { "lt-tab on" }>"LỊCH THÁNG"</A>
            <A href="/events/week" attr:class=if week { "lt-tab on" } else { "lt-tab" }>"LỊCH TUẦN"</A>
        </div>
    }
}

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

/// Một tiệc trong danh sách của ngày đang chọn.
fn party_card(p: Party, ym: (i32, u32), is_admin: bool, sheet: RwSignal<Option<String>>) -> impl IntoView {
    let cls = if p.morning { "lt-ev a" } else { "lt-ev" };
    let detail = {
        let mut parts: Vec<String> = Vec::new();
        if !p.hall_detail.is_empty() {
            parts.push(p.hall_detail.clone());
        }
        if p.guests > 0 {
            parts.push(format!("{} khách", thousands(p.guests)));
        }
        parts.join(" · ")
    };
    let name_tag = if p.beo.is_some() {
        view! { <span class="lt-bo">"✓ BEO"</span> }.into_any()
    } else {
        view! { <span class="lt-du">"tên dự kiến"</span> }.into_any()
    };
    let action = match &p.beo {
        Some(b) => {
            let href = format!("/events/{}?from=month&y={}&m={}&d={}", b.id, ym.0, ym.1, p.day);
            let text = if b.manual { format!("thủ công · {}%", b.score) } else { format!("khớp {}%", b.score) };
            let chip = if is_admin {
                let key = p.key.clone();
                view! {
                    <button type="button" class="lt-chip" on:click=move |_| sheet.set(Some(key.clone()))>
                        {format!("{text} ⓘ")}
                    </button>
                }
                .into_any()
            } else {
                view! { <span class="lt-chip">{text}</span> }.into_any()
            };
            view! {
                <div class="lt-row">
                    <A href=href attr:class="lt-go">"XEM PHIẾU BEO ›"</A>
                    {chip}
                </div>
            }
            .into_any()
        }
        None => view! { <span class="lt-dis">"Tiệc chưa gửi beo"</span> }.into_any(),
    };
    view! {
        <div class=cls>
            <b class="lt-time">{p.time_text.clone()}</b>
            <div class="lt-nm">{p.name.clone()}{name_tag}</div>
            <small>
                <span class=hall_class(&p.hall_label)>{p.hall_label.clone()}</span>
                {detail}
            </small>
            {p.skew.is_some().then(|| view! { <div class="lt-red">{SKEW_LINE}</div> })}
            {action}
        </div>
    }
}

// ---------------------------------------------------------------- Quản trị viên: điểm khớp, xác nhận, đổi phiếu

#[derive(Clone, Copy)]
enum Op {
    Confirm,
    Clear,
    Set(i64),
}

#[component]
fn MatchSheet(key: String, sheet: RwSignal<Option<String>>, refetch: Callback<()>) -> impl IntoView {
    let choose = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let detail = {
        let key = key.clone();
        Resource::new(|| (), move |_| match_detail(key.clone()))
    };
    let run = Callback::new(move |op: Op| {
        busy.set(true);
        error.set(None);
        let key = key.clone();
        leptos::task::spawn_local(async move {
            let r = match op {
                Op::Confirm => confirm_party_match(key).await,
                Op::Clear => clear_party_match(key).await,
                Op::Set(id) => set_party_match(key, id).await,
            };
            match r {
                Ok(()) => {
                    sheet.set(None);
                    refetch.run(());
                }
                Err(e) => {
                    error.set(Some(err_text(&e)));
                    busy.set(false);
                }
            }
        });
    });
    view! {
        <div class="lt-ov" on:click=move |_| sheet.set(None)></div>
        <div class="lt-sh">
            <Suspense fallback=|| view! { <p class="loading">"ĐANG TẢI…"</p> }>
                {move || Suspend::new(async move {
                    match detail.await {
                        Ok(d) => view! { <MatchBody d choose busy run sheet/> }.into_any(),
                        Err(e) => view! { <p class="lt-err">{err_text(&e)}</p> }.into_any(),
                    }
                })}
            </Suspense>
            {move || error.get().map(|e| view! { <p class="lt-err">{e}</p> })}
        </div>
    }
}

#[component]
fn MatchBody(
    d: PartyMatchInfo,
    choose: RwSignal<bool>,
    busy: RwSignal<bool>,
    run: Callback<Op>,
    sheet: RwSignal<Option<String>>,
) -> impl IntoView {
    let picked = RwSignal::new(d.current.as_ref().map(|c| c.id));
    let current = d.current.clone();
    let planned = d.planned_name.clone();
    let candidates = d.candidates.clone();

    let summary = move || {
        let Some(c) = current.clone() else {
            return view! { <p class="lt-empty">"Tiệc này chưa ghép được phiếu BEO."</p> }.into_any();
        };
        let ok = c.total > 80;
        let rows = c
            .rows
            .iter()
            .map(|r| {
                let cls = if r.full { "p g" } else { "p" };
                view! {
                    <tr>
                        <td>{r.label.clone()}</td>
                        <td>{r.banquet.clone()}</td>
                        <td>{r.beo.clone()}</td>
                        <td class=cls>{r.points.clone()}</td>
                    </tr>
                }
            })
            .collect_view();
        let manual = c.manual;
        view! {
            <h4>{format!("KHỚP {}%", c.total)}<span class="lt-ad">"ADMIN"</span></h4>
            <div class="lt-sub">{format!("Tiệc Banquet ↔ phiếu BEO: {}", c.title)}</div>
            <table>
                <tr><th>"TIÊU CHÍ"</th><th>"BANQUET"</th><th>"PHIẾU BEO"</th><th></th></tr>
                {rows}
            </table>
            <div class="lt-tot">
                <span>"TỔNG"</span>
                <span>{format!("{} / 100 · {}", c.total, if ok { "trên 80%" } else { "chưa đạt 80%" })}</span>
            </div>
            <div class="lt-md">
                <button
                    type="button"
                    class=if manual { "" } else { "on" }
                    disabled=move || busy.get()
                    on:click=move |_| if manual { run.run(Op::Clear) }
                >
                    {if manual { "○ TỰ ĐỘNG" } else { "● TỰ ĐỘNG (mặc định)" }}
                </button>
                <button
                    type="button"
                    class=if manual { "on" } else { "" }
                    disabled=move || busy.get()
                    on:click=move |_| if !manual { run.run(Op::Confirm) }
                >
                    {if manual { "● THỦ CÔNG" } else { "○ THỦ CÔNG" }}
                </button>
            </div>
            {(!manual)
                .then(|| {
                    view! {
                        <button type="button" class="lt-b1" disabled=move || busy.get() on:click=move |_| run.run(Op::Confirm)>
                            "XÁC NHẬN PHIẾU NÀY"
                        </button>
                    }
                })}
            <button type="button" class="lt-b2" on:click=move |_| choose.set(true)>"ĐỔI PHIẾU KHÁC ›"</button>
        }
        .into_any()
    };

    let list = move || {
        let items = candidates
            .iter()
            .cloned()
            .map(|c| {
                let id = c.id;
                let note = if c.current {
                    " · đang chọn".to_string()
                } else if let Some(t) = &c.taken_by {
                    format!(" · đã ghép với tiệc khác ({t})")
                } else {
                    String::new()
                };
                view! {
                    <button
                        type="button"
                        class=move || if picked.get() == Some(id) { "lt-cd cur" } else { "lt-cd" }
                        on:click=move |_| picked.set(Some(id))
                    >
                        <input type="radio" name="lt-pick" prop:checked=move || picked.get() == Some(id)/>
                        <span class="body">
                            <span class="pc">{format!("{}%  ", c.score)}</span>
                            <b>{c.title.clone()}</b>
                            <br/>
                            <span class=hall_class(&c.hall_label)>{c.hall_label.clone()}</span>
                            {format!("{}{note}", c.time)}
                        </span>
                    </button>
                }
            })
            .collect_view();
        view! {
            <h4>"CHỌN PHIẾU CHO TIỆC NÀY"<span class="lt-ad">"ADMIN"</span></h4>
            <div class="lt-sub">{format!("{planned} · các phiếu BEO cùng ngày, xếp theo điểm khớp")}</div>
            {items}
            <button
                type="button"
                class="lt-b1"
                disabled=move || busy.get() || picked.get().is_none()
                on:click=move |_| {
                    if let Some(id) = picked.get_untracked() {
                        run.run(Op::Set(id));
                    }
                }
            >
                "CHỌN PHIẾU ĐÃ TÍCH · ĐẶT THỦ CÔNG"
            </button>
            <button type="button" class="lt-b2" disabled=move || busy.get() on:click=move |_| run.run(Op::Clear)>
                "BỎ GHÉP · VỀ TỰ ĐỘNG"
            </button>
            <button type="button" class="lt-b2" on:click=move |_| choose.set(false)>"« QUAY LẠI"</button>
        }
    };

    view! {
        {move || if choose.get() { list().into_any() } else { summary() }}
        <button type="button" class="lt-b2" on:click=move |_| sheet.set(None)>"ĐÓNG"</button>
    }
}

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

/// Dòng đỏ dưới tên sảnh khi BEO ghi sân khấu lệch.
const SKEW_LINE: &str = "Sân khấu lệch, kiểm tra kỹ beo và layout.";

/// Hai dòng "Tổng sân khấu / Tổng catwalk" dưới tiêu đề ngày.
fn day_totals_view(t: &Option<DayTotals>) -> Option<impl IntoView> {
    let t = t.as_ref()?;
    let lines = day_total_lines(t);
    (!lines.is_empty()).then(|| {
        view! {
            <div class="lt-tiles">
                {lines
                    .into_iter()
                    .map(|l| {
                        view! {
                            <div>
                                <b>{l.label}</b>
                                {l
                                    .parts
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, p)| {
                                        view! {
                                            {(i > 0).then_some(" · ")}
                                            {p.main}
                                            " "
                                            <span class="sp">{p.split}</span>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        }
    })
}

fn beo_card(c: BeoCard, year: i32, week: u32) -> impl IntoView {
    let href = format!("/events/{}?from=week&y={year}&w={week}", c.id);
    let cls = if c.morning { "lt-card a" } else { "lt-card" };
    let detail = c.hall_detail.clone();
    let tile_line = card_line(c.tiles.stage.as_ref(), c.tiles.catwalk.as_ref());
    view! {
        <A href=href attr:class=cls>
            <div class="t"><span>{c.time.clone()}</span><span class="go">"CHI TIẾT ›"</span></div>
            <div class="nm">{c.title.clone()}</div>
            <div class="m"><span class=hall_class(&c.hall_label)>{c.hall_label.clone()}</span>{detail}</div>
            {c.skew.is_some().then(|| view! { <div class="lt-red">{SKEW_LINE}</div> })}
            {tile_line.map(|t| view! { <div class="lt-ti">{t}</div> })}
        </A>
    }
}

fn slot_row(label: &'static str, cls: &'static str, cards: Vec<BeoCard>, year: i32, week: u32) -> impl IntoView {
    let body = if cards.is_empty() {
        view! { <div class="lt-empty">"Chưa có phiếu"</div> }.into_any()
    } else {
        cards.into_iter().map(|c| beo_card(c, year, week)).collect_view().into_any()
    };
    view! {
        <div class="lt-slot">
            <div class=format!("lt-lab {cls}")>{label}</div>
            <div class="lt-cards">{body}</div>
        </div>
    }
}

/// Một ngày còn hiệu lực (hôm nay hoặc sắp tới): tiêu đề ngày, hàng Sáng và hàng Chiều.
#[component]
fn DayBlock(d: BeoDay, year: i32, week: u32) -> impl IntoView {
    let title = if d.is_today {
        format!("HÔM NAY · {} · {}", d.label, d.display)
    } else {
        format!("{} · {}", d.label, d.display)
    };
    let n = format!("{} phiếu", d.cards.len());
    let totals_view = day_totals_view(&d.totals);
    let (am, pm): (Vec<BeoCard>, Vec<BeoCard>) = d.cards.into_iter().partition(|c| c.morning);
    view! {
        <div class="lt-day">
            <div class=if d.is_today { "lt-dh today" } else { "lt-dh" }><b>{title}</b><span>{n}</span></div>
            {totals_view}
            {slot_row("SÁNG", "a", am, year, week)}
            {slot_row("CHIỀU", "p", pm, year, week)}
        </div>
    }
}

/// Ngày đã qua: mặc định chỉ một dòng thu gọn (thứ, ngày, số phiếu); bấm mới mở ra để người dùng tập trung vào hôm nay.
#[component]
fn PastDay(d: BeoDay, year: i32, week: u32) -> impl IntoView {
    let open = RwSignal::new(false);
    let title = format!("{} · {}", d.label, d.display);
    let n = format!("{} phiếu", d.cards.len());
    let cards = d.cards;
    let totals = d.totals;
    view! {
        <div class="lt-day">
            <button
                type="button"
                class="lt-past"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span>{move || if open.get() { "▾" } else { "▸" }}</span>
                <b>{title}</b>
                <span class="n">{n}</span>
                <span class="go">{move || if open.get() { "THU GỌN" } else { "XEM" }}</span>
            </button>
            {move || {
                open.get()
                    .then(|| {
                        let (am, pm): (Vec<BeoCard>, Vec<BeoCard>) = cards.iter().cloned().partition(|c| c.morning);
                        view! {
                            {day_totals_view(&totals)}
                            {slot_row("SÁNG", "a", am, year, week)}
                            {slot_row("CHIỀU", "p", pm, year, week)}
                        }
                    })
            }}
        </div>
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
