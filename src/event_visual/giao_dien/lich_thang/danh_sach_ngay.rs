//! Danh sách tiệc của ngày đang chọn (bên phải lưới tháng): đầu danh sách, nhóm ☀ Sáng / ☾ Chiều, thẻ tiệc.
//! Hôm nay không có tiệc: "Hôm nay chưa có tiệc" + nút "Ngày có tiệc tiếp theo: dd/mm ›" (chữ do đặc tả tự ghi).

use super::super::chung::{thousands, weekday_vi};
use super::super::the_tiec::party_card;
use crate::event_visual::api::*;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use std::sync::Arc;

/// "2026-12-18" -> (2026, 12, 18)
fn parse_ymd(s: &str) -> Option<(i32, u32, u32)> {
    let mut it = s.split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok()?;
    let d = it.next()?.parse().ok()?;
    it.next().is_none().then_some((y, m, d))
}

#[component]
pub(super) fn DanhSachNgay(
    parties: Arc<Vec<Party>>,
    first_weekday: u32,
    year: i32,
    month: u32,
    sel: RwSignal<u32>,
    today_day: Option<u32>,
    next_party: Option<String>,
    is_admin: bool,
    sheet: RwSignal<Option<String>>,
) -> impl IntoView {
    let navigate = use_navigate();
    let next = next_party.as_deref().and_then(parse_ymd);
    let panel = move || {
        let d = sel.get();
        let list: Vec<Party> = parties.iter().filter(|p| p.day == d).cloned().collect();
        if list.is_empty() {
            if d != 0 && today_day == Some(d) {
                let navigate = navigate.clone();
                let go_next = next.map(|(ny, nm, nd)| {
                    let on_click = move |_| {
                        if (ny, nm) == (year, month) {
                            sel.set(nd);
                        } else {
                            navigate(&format!("/events?y={ny}&m={nm}&d={nd}"), Default::default());
                        }
                    };
                    view! {
                        <button
                            type="button"
                            class="flex min-h-9 w-fit cursor-pointer items-center rounded-lg border border-ui-accent-2 bg-ui-surface px-3 text-[0.8125rem] font-semibold text-ui-accent hover:bg-ui-accent-bg-soft max-md:w-full max-md:justify-center"
                            on:click=on_click
                        >
                            {format!("Ngày có tiệc tiếp theo: {nd:02}/{nm:02} ›")}
                        </button>
                    }
                });
                return view! {
                    <p class="m-0 text-base font-semibold">"Hôm nay chưa có tiệc"</p>
                    {go_next}
                }
                .into_any();
            }
            return ().into_any();
        }
        let guests: i64 = list.iter().map(|p| p.guests).sum();
        let wd = weekday_vi((first_weekday as usize + d as usize - 1) % 7);
        let section = |morning: bool| {
            let items: Vec<Party> = list.iter().filter(|p| p.morning == morning).cloned().collect();
            (!items.is_empty()).then(|| {
                let (cls, label) = if morning {
                    ("flex items-center gap-1.5 text-xs font-bold tracking-[0.06em] text-ui-am-ink", "☀ Sáng")
                } else {
                    ("flex items-center gap-1.5 text-xs font-bold tracking-[0.06em] text-ui-pm", "☾ Chiều")
                };
                let cards = items.into_iter().map(|p| party_card(p, (year, month), is_admin, sheet)).collect_view();
                view! { <div class=cls>{label}</div>{cards} }
            })
        };
        view! {
            <h2 class="m-0 text-base font-bold max-md:text-[0.9375rem]">
                {format!("{wd}, {d:02}/{month:02}")}
                <span class="max-md:hidden">{format!("/{year}")}</span>
                {format!(" · {} tiệc · {} khách", list.len(), thousands(guests))}
            </h2>
            {section(true)}
            {section(false)}
        }
        .into_any()
    };
    view! {
        <section class="flex min-w-0 flex-[1_1_360px] flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5 max-md:w-full max-md:border-0 max-md:bg-transparent max-md:p-0">
            {panel}
        </section>
    }
}
