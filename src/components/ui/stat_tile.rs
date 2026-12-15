//! Overview number tile: label + one big number. Pure display (props only, no Resource).

use leptos::prelude::*;

use super::card_frame::number_font_size;
use crate::components::format::fmt_int;

/// Label (13px ink-3) + big number (30px desktop / 26px phone, bold, line-height 1.1).
/// The number shrinks with the tile width instead of overflowing (same rule as `CardStats`).
/// `warn` draws the number in the danger colour; `class` adds layout classes from the parent grid.
#[component]
pub fn StatTile(
    #[prop(into)] label: String,
    value: i64,
    #[prop(optional)] warn: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let text = fmt_int(value);
    let size_style = number_font_size(std::slice::from_ref(&text));
    let number = if warn {
        "whitespace-nowrap text-[26px] font-bold leading-[1.1] text-ui-danger md:text-[30px]"
    } else {
        "whitespace-nowrap text-[26px] font-bold leading-[1.1] md:text-[30px]"
    };
    view! {
        <div class=format!("flex min-w-0 flex-col gap-1 rounded-xl border border-ui-line bg-ui-surface px-3.5 py-3 md:gap-1.5 md:px-[18px] md:py-4 [--card-num:26px] md:[--card-num:30px] {class}")>
            <div class="text-[13px] leading-[normal] text-ui-ink-3">{label}</div>
            <div class="[container-type:inline-size]">
                <div class=number style=size_style>{text}</div>
            </div>
        </div>
    }
}
