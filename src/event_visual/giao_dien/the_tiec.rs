//! Thẻ tiệc trong Lịch tiệc tháng (một tiệc trong danh sách của ngày đang chọn).

use super::chung::{hall_badge_class, thousands, SKEW_LINE};
use crate::event_visual::api::*;
use leptos::prelude::*;
use leptos_router::components::A;

/// Một tiệc trong danh sách của ngày đang chọn. Nhãn "khớp N%" và cửa sổ Khớp BEO chỉ Admin thấy (L4).
pub(super) fn party_card(p: Party, ym: (i32, u32), is_admin: bool, sheet: RwSignal<Option<String>>) -> impl IntoView {
    let side = if p.morning { "border-l-ui-am" } else { "border-l-ui-pm" };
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
        view! {
            <span class="inline-flex h-5 items-center rounded-[5px] bg-ui-beo-bg px-1.5 text-[0.6875rem] font-bold text-ui-beo-ink max-md:order-2 md:order-3">
                "✓ BEO"
            </span>
        }
        .into_any()
    } else {
        view! {
            <span class="inline-flex h-5 items-center rounded-[5px] bg-ui-chip px-1.5 text-[0.6875rem] text-ui-muted max-md:order-2 md:order-3">
                "tên dự kiến"
            </span>
        }
        .into_any()
    };
    let action = match &p.beo {
        Some(b) => {
            let href = format!("/events/{}?from=month&y={}&m={}&d={}", b.id, ym.0, ym.1, p.day);
            let text = if b.manual { format!("thủ công · {}%", b.score) } else { format!("khớp {}%", b.score) };
            let chip = is_admin.then(|| {
                let key = p.key.clone();
                view! {
                    <button
                        type="button"
                        class="inline-flex h-[1.625rem] cursor-pointer items-center rounded-full border border-ui-line-strong bg-ui-surface px-2 text-xs text-ui-ink-3 hover:bg-ui-chip-soft max-md:h-[1.875rem]"
                        on:click=move |_| sheet.set(Some(key.clone()))
                    >
                        {format!("{text} ⓘ")}
                    </button>
                }
            });
            view! {
                <div class="flex items-center gap-2 max-md:mt-0.5">
                    <A
                        href=href
                        attr:class="inline-flex min-h-8 items-center rounded-lg bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface! no-underline hover:bg-ui-accent max-md:min-h-[2.375rem] max-md:flex-1 max-md:justify-center"
                    >
                        "Xem phiếu BEO ›"
                    </A>
                    {chip}
                </div>
            }
            .into_any()
        }
        None => view! { <span class="text-[0.8125rem] text-ui-faint">"Tiệc chưa gửi beo"</span> }.into_any(),
    };
    view! {
        <article class=format!("the-noi flex flex-col gap-1 rounded-lg border border-l-4 border-ui-line bg-ui-surface px-2.5 py-2 {side} max-md:gap-[3px]")>
            <div class="flex flex-wrap items-center gap-2 max-md:gap-1.5">
                <b class="text-[0.8125rem] max-md:order-1">{p.time_text.clone()}</b>
                <span class="text-sm font-semibold max-md:order-3 max-md:basis-full md:order-2">{p.name.clone()}</span>
                {name_tag}
            </div>
            <div class="flex flex-wrap items-center gap-2 text-[0.8125rem] text-ui-ink-3 max-md:gap-1.5 max-md:text-xs">
                <span class=hall_badge_class(&p.hall_label)>{p.hall_label.clone()}</span>
                {detail}
            </div>
            {p.skew.is_some().then(|| view! { <div class="text-[0.8125rem] font-semibold text-ui-danger">{SKEW_LINE}</div> })}
            {action}
        </article>
    }
}
