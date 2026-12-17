//! Small labels shared by the table row and the phone card.

use leptos::prelude::*;
use crate::api::settings::{role_badge_class, role_label};

pub(super) fn role_pill(role: &str) -> impl IntoView {
    view! { <span class=role_badge_class(role)>{role_label(role)}</span> }
}

/// Department label ("Chưa phân" in muted text when the account has none; "★" for the head).
pub(super) fn dept_pill(name: String, color: String, is_head: bool) -> impl IntoView {
    if name.is_empty() {
        view! { <span class="text-xs text-ui-muted">"Chưa phân"</span> }.into_any()
    } else {
        view! {
            <span
                class="inline-flex items-center whitespace-nowrap rounded-full px-2.5 py-1 text-xs font-medium text-white"
                style=format!("background-color:{}", color)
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
            <span class="inline-flex h-[22px] items-center whitespace-nowrap rounded-full bg-[#e5f2ea] px-2 text-xs font-semibold text-[#1d5e37]">
                "Hoạt động"
            </span>
        }
        .into_any()
    } else {
        view! {
            <span class="inline-flex h-[22px] items-center whitespace-nowrap rounded-full bg-[#fde2da] px-2 text-xs font-semibold text-[#9a3412]">
                "Đã khóa"
            </span>
        }
        .into_any()
    }
}

pub(super) fn warn_pill(text: String) -> impl IntoView {
    view! {
        <span class="inline-flex h-[22px] items-center whitespace-nowrap rounded-full bg-[#fff1d6] px-2 text-[11px] font-semibold text-[#8a4b00]">
            {text}
        </span>
    }
}

pub(super) fn me_pill() -> impl IntoView {
    view! {
        <span class="inline-flex h-[22px] items-center whitespace-nowrap rounded-full bg-ui-accent-bg px-2 text-[11px] font-semibold text-ui-accent">
            "Bạn"
        </span>
    }
}
