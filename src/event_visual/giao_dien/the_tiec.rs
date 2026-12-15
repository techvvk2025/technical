//! Thẻ tiệc trong Lịch tháng.

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use super::chung::{SKEW_LINE, hall_class, thousands};

/// Một tiệc trong danh sách của ngày đang chọn.
pub(super) fn party_card(p: Party, ym: (i32, u32), is_admin: bool, sheet: RwSignal<Option<String>>) -> impl IntoView {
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
