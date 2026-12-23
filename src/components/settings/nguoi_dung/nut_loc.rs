//! Five status buttons with counts. Desktop: Hoạt động · Đã khóa · Chưa đặt mật khẩu · Chưa từng đăng nhập · Tổng.
//! Phone: one row that scrolls sideways, "Tổng tài khoản" first.

use leptos::prelude::*;
use super::bo_loc::StatusChip;

fn colors(chip: StatusChip) -> &'static str {
    match chip {
        StatusChip::Active => "bg-[#e5f2ea] text-[#1d5e37]",
        StatusChip::Locked => "bg-[#fde2da] text-[#9a3412]",
        StatusChip::MustChange => "bg-[#fff1d6] text-[#8a4b00]",
        StatusChip::NeverLoggedIn => "bg-[#ecebe6] text-[#4a535d]",
        StatusChip::All => "bg-ui-surface text-ui-ink",
    }
}

#[component]
pub(super) fn NutLocTrangThai(counts: [usize; 5], chip: RwSignal<StatusChip>) -> impl IntoView {
    let buttons = StatusChip::ALL
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let order = if c == StatusChip::All { " order-first md:order-none" } else { "" };
            view! {
                <button
                    type="button"
                    class=move || {
                        let edge = if chip.get() == c {
                            "border-ui-accent-2 ring-1 ring-ui-accent-2"
                        } else {
                            "border-ui-line-strong"
                        };
                        format!(
                            "flex min-h-9 shrink-0 items-baseline gap-1.5 whitespace-nowrap rounded-full border px-2.5 text-[0.8125rem] md:min-h-10 md:rounded-[10px] md:px-3.5 {} {}{}",
                            colors(c), edge, order
                        )
                    }
                    aria-pressed=move || if chip.get() == c { "true" } else { "false" }
                    on:click=move |_| chip.set(c)
                >
                    <span class="self-center md:self-auto">{c.label()}</span>
                    <b class="self-center text-[0.8125rem] md:self-auto md:text-[1.125rem]">{counts[i].to_string()}</b>
                </button>
            }
        })
        .collect_view();
    view! {
        <div
            role="group"
            aria-label="Lọc theo trạng thái"
            class="flex items-center gap-1.5 overflow-x-auto py-0.5 md:flex-wrap md:gap-2 md:overflow-visible"
        >
            {buttons}
        </div>
    }
}
