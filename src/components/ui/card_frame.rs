//! Card frame shared by the home page and the overview pages: name, scope (top right), 3 numbers, one note line.
//! Pure display (props + children, no Resource): a page card wraps its own `<Suspense>`.

use leptos::prelude::*;
use leptos_router::components::A;

use super::mau::mau_theo_ten;
use crate::components::bong_bong::BongBong;
use crate::components::format::fmt_int;

/// Border and light background in the application's colour (`.mau-<app>` in style/tailwind.css); white outside of it.
pub const APP_FRAME: &str = "the-noi overflow-hidden rounded-xl border border-[var(--app,#e4e2dc)] bg-[var(--app-bg,#ffffff)]";
/// Name strip in the application's colour.
pub const APP_STRIP: &str = "bg-[var(--app-dai,var(--app,transparent))] text-[color:var(--app-on,#16202a)]";
/// One content cell inside a home card: its own colour (`mau_theo_ten`), else the application's.
/// Two equal rows: label sits right above its number, numbers stay on one line when a label wraps or the card is stretched.
pub const APP_CELL: &str = "grid min-w-0 grid-rows-[1fr_1fr] gap-1 rounded-lg border-l-4 border-[var(--app-dai,var(--app,#e4e2dc))] bg-[var(--app-bg,#ffffff)] px-2 py-2 md:px-2.5";
pub const APP_CELL_LABEL: &str = "self-end text-sm font-semibold leading-snug text-[color:var(--app,#3b4650)]";
const FRAME_CLASS: &str = "the-noi flex h-full flex-col overflow-hidden rounded-xl border border-[var(--app,#e4e2dc)] bg-ui-surface text-ui-ink";
const BODY_CLASS: &str = "flex flex-1 flex-col gap-3 p-4 md:gap-4 md:p-5";
const LINK_CLASS: &str = "no-underline hover:shadow-md focus-visible:outline-2 focus-visible:outline-ui-accent";

/// The frame. With `href` the whole card is a link (no "Xem tổng quan ›" text).
#[component]
pub fn CardFrame(
    #[prop(into)] title: String,
    #[prop(into)] scope: Signal<String>,
    #[prop(optional, into)] href: Option<String>,
    /// Application key (`apps::APPS`): picks the colour `.mau-<app>`
    #[prop(optional)] app: &'static str,
    children: Children,
) -> impl IntoView {
    let frame = format!("{FRAME_CLASS} mau-{app}");
    const SCOPE_CLASS: &str = "shrink-0 whitespace-nowrap text-[0.8125rem] font-medium";
    let head = view! {
        <div class=format!("flex items-baseline justify-between gap-2 px-4 py-2.5 md:px-5 {APP_STRIP}")>
            <div class="flex min-w-0 items-center gap-2">
                <h2 class="m-0 min-w-0 text-[1.0625rem] font-bold leading-[normal] [overflow-wrap:anywhere]">{title}</h2>
                <BongBong app=app />
            </div>
            // `scope` may come from a Resource: read it inside Suspense (hydrate rule), same size while loading
            // The scope never wraps (a long title wraps instead, like "MAINTENANCE REQUIRED" in a 237px card)
            <Suspense fallback=|| view! { <span class=SCOPE_CLASS>"\u{a0}"</span> }>
                <span class=SCOPE_CLASS>{move || scope.get()}</span>
            </Suspense>
        </div>
    };
    match href {
        Some(href) => view! {
            <A href=href attr:class=format!("{frame} {LINK_CLASS}")>
                {head}
                <div class=BODY_CLASS>{children()}</div>
            </A>
        }
        .into_any(),
        None => view! {
            <section class=frame>
                {head}
                <div class=BODY_CLASS>{children()}</div>
            </section>
        }
        .into_any(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardStat {
    pub label: String,
    pub value: i64,
    /// Warning number (for example "Trễ hạn"), drawn in the danger colour.
    pub warn: bool,
}

/// Advance width (em) of each digit in Be Vietnam Pro 700, measured in Chrome (`canvas.measureText`, 100px, 2026-12-15).
const DIGIT_EM: [f32; 10] = [0.700, 0.431, 0.664, 0.680, 0.720, 0.682, 0.700, 0.598, 0.668, 0.700];
/// Width of the thousands separator "." and of any other character (worst case: a wide digit).
const DOT_EM: f32 = 0.335;
const OTHER_EM: f32 = 0.72;
/// Safety margin on top of the measured width (rendering differences between platforms).
const WIDTH_MARGIN: f32 = 1.01;

/// Width of a formatted number in em (font-size 1em). Pure, so the server and the browser print the same string.
pub fn number_width_em(s: &str) -> f32 {
    let sum: f32 = s
        .chars()
        .map(|c| match c {
            '0'..='9' => DIGIT_EM[c as usize - '0' as usize],
            '.' => DOT_EM,
            _ => OTHER_EM,
        })
        .sum();
    sum * WIDTH_MARGIN
}

/// Inline `font-size` that keeps the widest of the numbers inside its column: never above `--card-num`
/// (28px desktop / 24px phone), shrinking with the column width (container query units).
/// A browser without `cqi` drops the whole declaration and keeps the Tailwind size class.
pub fn number_font_size(numbers: &[String]) -> String {
    let em = numbers.iter().map(|n| number_width_em(n)).fold(0.0_f32, f32::max).max(1.0);
    format!("font-size: min(var(--card-num), calc(100cqi / {em:.2}))")
}

/// Three numbers side by side. Numbers shrink with the column instead of overflowing the card (RV-2-02).
#[component]
pub fn CardStats(stats: Vec<CardStat>) -> impl IntoView {
    let texts: Vec<String> = stats.iter().map(|s| fmt_int(s.value)).collect();
    let size_style = number_font_size(&texts);
    view! {
        // `minmax(0,1fr)` like the sample: equal thirds; each cell is a size container for `cqi`.
        <div class="grid flex-1 grid-cols-[repeat(3,minmax(0,1fr))] gap-2 [--card-num:1.5rem] md:gap-2.5 md:[--card-num:1.75rem]">
            {stats
                .into_iter()
                .zip(texts)
                .map(|(s, text)| {
                    let mau = mau_theo_ten(&s.label);
                    let number = if s.warn {
                        "whitespace-nowrap text-2xl font-bold leading-[1.1] text-[color:var(--app,#b4410c)] md:text-[1.75rem]"
                    } else {
                        "whitespace-nowrap text-2xl font-bold leading-[1.1] md:text-[1.75rem]"
                    };
                    view! {
                        <div class=format!("{APP_CELL} {mau}")>
                            <div class=APP_CELL_LABEL>{s.label}</div>
                            <div class="[container-type:inline-size]"><div class=number style=size_style.clone()>{text}</div></div>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Note line under the numbers; `warn` = orange warning style (for example "2 tiệc cần kiểm tra sân khấu").
#[component]
pub fn CardNote(#[prop(optional)] warn: bool, children: Children) -> impl IntoView {
    let class = if warn {
        "rounded-lg bg-ui-warn-bg px-2.5 py-[7px] text-sm font-medium text-ui-warn-ink md:py-2"
    } else {
        "rounded-lg bg-ui-chip-soft px-2.5 py-[7px] text-sm text-ui-ink-2 md:py-2"
    };
    view! { <div class=class>{children()}</div> }
}

/// Progress: a bar with "done / total" on desktop; a note line "label done / total unit" on phones.
#[component]
pub fn CardProgress(#[prop(into)] label: String, #[prop(into)] unit: String, done: i64, total: i64) -> impl IntoView {
    let percent = if total <= 0 { 0 } else { (done * 100 / total).clamp(0, 100) };
    let phone = format!("{label} {} / {} {unit}", fmt_int(done), fmt_int(total));
    let desktop_label = format!("{label} ({unit})");
    let desktop_count = format!("{} / {}", fmt_int(done), fmt_int(total));
    view! {
        <div class="hidden flex-col gap-1.5 md:flex">
            <div class="flex justify-between text-sm text-ui-ink-2">
                <span>{desktop_label}</span>
                <span>{desktop_count}</span>
            </div>
            <div class="h-2 overflow-hidden rounded bg-ui-line">
                <div class="h-full bg-[var(--app,#0f5f63)]" style=format!("width: {percent}%")></div>
            </div>
        </div>
        <div class="rounded-lg bg-ui-chip-soft px-2.5 py-[7px] text-sm text-ui-ink-2 md:hidden">{phone}</div>
    }
}

/// Placeholder with the same height as 3 numbers + a note, so the card does not jump when data arrives.
#[component]
pub fn CardLoading() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 md:gap-4" aria-busy="true">
            <div class="grid grid-cols-3 gap-2 md:gap-2.5">
                {(0..3)
                    .map(|_| view! { <div class="h-[3.25rem] rounded bg-ui-line-soft md:h-[3.625rem]"></div> })
                    .collect_view()}
            </div>
            <div class="h-8 rounded-lg bg-ui-line-soft"></div>
        </div>
    }
}

/// The card could not load its numbers (name and scope stay visible).
#[component]
pub fn CardError(#[prop(optional, into)] message: Option<String>) -> impl IntoView {
    let text = message.unwrap_or_else(|| "Không tải được".to_string());
    view! { <p class="text-sm text-ui-muted">{text}</p> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_grows_with_digits_and_is_stable() {
        let w: Vec<f32> = ["7", "148", "1.500", "12.345", "1.234.567"].iter().map(|s| number_width_em(s)).collect();
        assert!(w.windows(2).all(|p| p[0] < p[1]), "widths must increase: {w:?}");
        let list = vec!["7".to_string(), "148".to_string(), "1.500".to_string()];
        assert_eq!(number_font_size(&list), number_font_size(&list));
    }

    #[test]
    fn font_size_uses_the_widest_number_with_two_decimals() {
        let s = number_font_size(&["1".to_string(), "999".to_string(), "20".to_string()]);
        // 999 = 3 x 0.700 x 1.01 = 2.121
        assert_eq!(s, "font-size: min(var(--card-num), calc(100cqi / 2.12))");
    }

    #[test]
    fn three_digit_numbers_fit_a_237px_card_at_28px() {
        // 1280px layout: card 237px, inner 195px, column (195 - 2 x 10) / 3 = 58.3px
        let column = 58.3_f32;
        let size = (column / number_width_em("148")).min(28.0);
        assert!((size - 28.0).abs() < 0.5, "148 shrank to {size}px");
    }

    #[test]
    fn million_fits_a_220px_card_without_overflow() {
        // 220px card: inner 178px, column 52.7px
        let column = 52.7_f32;
        let size = (column / number_width_em("9.999.999")).min(28.0);
        assert!(size * number_width_em("9.999.999") <= column + 0.01);
    }
}
