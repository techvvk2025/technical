//! Small labels shared by the table row and the phone card.

use leptos::prelude::*;
use crate::api::settings::{role_badge_class, role_label};

pub(super) fn role_pill(role: &str) -> impl IntoView {
    view! { <span class=role_badge_class(role)>{role_label(role)}</span> }
}

/// Text colour that reads on the department colour `#rrggbb`: white on dark colours, dark ink on light ones.
/// (The warm theme inverts `text-white`, so the colour is set explicitly.)
pub(super) fn dept_text_color(bg: &str) -> &'static str {
    let hex = bg.trim().trim_start_matches('#');
    let channel = |i: usize| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok());
    match (hex.len(), channel(0), channel(2), channel(4)) {
        (6, Some(r), Some(g), Some(b)) => {
            let luma = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
            if luma < 150.0 { "#ffffff" } else { "#16202a" }
        }
        _ => "#ffffff",
    }
}

/// Department label ("Chưa phân" in muted text when the account has none; "★" for the head).
pub(super) fn dept_pill(name: String, color: String, is_head: bool) -> impl IntoView {
    if name.is_empty() {
        view! { <span class="text-xs text-ui-muted">"Chưa phân"</span> }.into_any()
    } else {
        view! {
            <span
                class="inline-flex items-center whitespace-nowrap rounded-full px-2.5 py-1 text-xs font-medium"
                style=format!("background-color:{};color:{}", color, dept_text_color(&color))
            >
                {format!("{}{}", name, if is_head { " ★" } else { "" })}
            </span>
        }
        .into_any()
    }
}

pub(super) fn status_pill(is_active: bool) -> impl IntoView {
    if is_active {
        view! {
            <span class="inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#e5f2ea] px-2 text-xs font-semibold text-[#1d5e37]">
                "Hoạt động"
            </span>
        }
        .into_any()
    } else {
        view! {
            <span class="inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#fde2da] px-2 text-xs font-semibold text-[#9a3412]">
                "Đã khóa"
            </span>
        }
        .into_any()
    }
}

pub(super) fn warn_pill(text: String) -> impl IntoView {
    view! {
        <span class="inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-[#fff1d6] px-2 text-[0.6875rem] font-semibold text-[#8a4b00]">
            {text}
        </span>
    }
}

pub(super) fn me_pill() -> impl IntoView {
    view! {
        <span class="inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-ui-accent-bg px-2 text-[0.6875rem] font-semibold text-ui-accent">
            "Bạn"
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::dept_text_color;

    #[test]
    fn light_text_on_dark_and_dark_text_on_light() {
        assert_eq!(dept_text_color("#0f7c80"), "#ffffff");
        assert_eq!(dept_text_color("#1e293b"), "#ffffff");
        assert_eq!(dept_text_color("#fde68a"), "#16202a");
        assert_eq!(dept_text_color("#ffffff"), "#16202a");
        assert_eq!(dept_text_color("bad"), "#ffffff");
    }
}
