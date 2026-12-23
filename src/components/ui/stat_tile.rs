//! Overview number tile: label + one big number. Pure display (props only, no Resource).

use leptos::prelude::*;

use super::card_frame::{number_font_size, APP_FRAME, APP_STRIP};
use super::mau::mau_theo_ten;
use crate::components::format::fmt_int;

/// Label strip in the application's colour (14px) + big number (30px desktop / 26px phone, bold, line-height 1.1).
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
    let mau = mau_theo_ten(&label);
    let size_style = number_font_size(std::slice::from_ref(&text));
    let number = if warn {
        "whitespace-nowrap text-[1.625rem] font-bold leading-[1.1] text-[color:var(--app,#b4410c)] md:text-[1.875rem]"
    } else {
        "whitespace-nowrap text-[1.625rem] font-bold leading-[1.1] md:text-[1.875rem]"
    };
    view! {
        <div class=format!("flex min-w-0 flex-col {APP_FRAME} [--card-num:1.625rem] md:[--card-num:1.875rem] {mau} {class}")>
            <div class=format!("px-3.5 py-2 text-sm font-semibold leading-snug md:px-[1.125rem] {APP_STRIP}")>{label}</div>
            // `mt-auto`: the numbers of a row stay on one line when a label wraps
            <div class="mt-auto px-3.5 py-2.5 md:px-[1.125rem] md:py-3">
                <div class="[container-type:inline-size]">
                    <div class=number style=size_style>{text}</div>
                </div>
            </div>
        </div>
    }
}
