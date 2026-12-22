//! Khối ngày của Lịch tuần: tổng ngày, dòng ca, ngày hiện tại, ngày đã qua.

use leptos::prelude::*;
use crate::event_visual::api::*;
use crate::event_visual::stage_text::day_total_lines;
use super::the_phieu_beo::beo_card;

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

/// Một ngày: dòng tiêu đề bấm được (▸ ngày · số phiếu · Xem / ▾ … Thu gọn), bên trong là tổng sân khấu, hàng Sáng, hàng Chiều.
/// Mở trang chỉ khối Hôm nay mở sẵn; ngày đã qua và ngày sắp tới cùng một kiểu dòng thu gọn.
#[component]
pub(super) fn DayBlock(d: BeoDay, year: i32, week: u32) -> impl IntoView {
    let today = d.is_today;
    let open = RwSignal::new(today);
    let title = if today {
        format!("Hôm nay · {} · {}", d.label, d.display)
    } else {
        format!("{} · {}", d.label, d.display)
    };
    let n = format!("{} phiếu", d.cards.len());
    let (cards, totals) = (d.cards, d.totals);
    view! {
        <section class=if today { "lt-day today" } else { "lt-day" }>
            <button
                type="button"
                class="lt-dh"
                aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span>{move || if open.get() { "▾" } else { "▸" }}</span>
                <b>{title}</b>
                <span class="n">{n}</span>
                <span class="go">{move || if open.get() { "Thu gọn" } else { "Xem" }}</span>
            </button>
            {move || {
                open.get()
                    .then(|| {
                        let (am, pm): (Vec<BeoCard>, Vec<BeoCard>) = cards.iter().cloned().partition(|c| c.morning);
                        view! {
                            <div class="lt-body">
                                {day_totals_view(&totals)}
                                {slot_row("Sáng", "a", am, year, week)}
                                {slot_row("Chiều", "p", pm, year, week)}
                            </div>
                        }
                    })
            }}
        </section>
    }
}
