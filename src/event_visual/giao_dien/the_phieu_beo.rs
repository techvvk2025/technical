//! Thẻ phiếu BEO trong Lịch tuần.

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use crate::event_visual::stage_text::card_line;
use super::chung::{SKEW_LINE, hall_class};

pub(super) fn beo_card(c: BeoCard, year: i32, week: u32) -> impl IntoView {
    let href = format!("/events/{}?from=week&y={year}&w={week}", c.id);
    let cls = if c.morning { "lt-card a" } else { "lt-card" };
    let detail = c.hall_detail.clone();
    let tile_line = card_line(c.tiles.stage.as_ref(), c.tiles.catwalk.as_ref());
    view! {
        <A href=href attr:class=cls>
            <div class="t"><span>{c.time.clone()}</span><span class="go">"Chi tiết ›"</span></div>
            <div class="nm">{c.title.clone()}</div>
            <div class="m"><span class=hall_class(&c.hall_label)>{c.hall_label.clone()}</span>{detail}</div>
            {c.skew.is_some().then(|| view! { <div class="lt-red">{SKEW_LINE}</div> })}
            {tile_line.map(|t| view! { <div class="lt-ti">{t}</div> })}
        </A>
    }
}
