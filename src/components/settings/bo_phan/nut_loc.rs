//! Status buttons with counts and the "N người chưa phân bộ phận" link.
//! Desktop: Đang dùng · Ngừng · Tất cả; phone: Tất cả first, one row that scrolls sideways.

use leptos::prelude::*;
use super::bo_loc::{Counts, DeptFilter};

fn colors(f: DeptFilter) -> &'static str {
    match f {
        DeptFilter::Active => "bg-[#e5f2ea] text-[#1d5e37]",
        DeptFilter::Stopped => "bg-ui-chip text-ui-ink-3",
        DeptFilter::All => "bg-ui-surface text-ui-ink",
    }
}

fn label(f: DeptFilter) -> &'static str {
    match f {
        DeptFilter::Active => "Đang dùng",
        DeptFilter::Stopped => "Ngừng",
        DeptFilter::All => "Tất cả",
    }
}

#[component]
pub(super) fn NutLocBoPhan(counts: Counts, filter: RwSignal<DeptFilter>, unassigned: usize) -> impl IntoView {
    let buttons = [
        (DeptFilter::Active, counts.active),
        (DeptFilter::Stopped, counts.stopped),
        (DeptFilter::All, counts.all),
    ]
    .into_iter()
    .map(|(f, n)| {
        let order = if f == DeptFilter::All { " order-first md:order-none" } else { "" };
        view! {
            <button
                type="button"
                class=move || {
                    let edge = if filter.get() == f {
                        "border-ui-accent-2 ring-1 ring-ui-accent-2"
                    } else {
                        "border-ui-line-strong"
                    };
                    format!(
                        "flex min-h-9 shrink-0 items-baseline gap-1.5 whitespace-nowrap rounded-full border px-2.5 text-[0.8125rem] md:min-h-10 md:rounded-[10px] md:px-3.5 {} {}{}",
                        colors(f), edge, order
                    )
                }
                aria-pressed=move || if filter.get() == f { "true" } else { "false" }
                on:click=move |_| filter.set(f)
            >
                <span class="self-center md:self-auto">{label(f)}</span>
                <b class="self-center text-[0.8125rem] md:self-auto md:text-[1.125rem]">{n.to_string()}</b>
            </button>
        }
    })
    .collect_view();
    // Phone: the link is its own line under the (sideways scrolling) filter row; desktop: same row, pushed right
    view! {
        <div class="mb-3 flex flex-col gap-2 md:flex-row md:flex-wrap md:items-center md:justify-between">
            <div
                role="group"
                aria-label="Lọc theo trạng thái"
                class="flex items-center gap-1.5 overflow-x-auto py-0.5 md:flex-wrap md:gap-2 md:overflow-visible"
            >
                {buttons}
            </div>
            {(unassigned > 0).then(|| view! {
                <a
                    href="/settings?tab=users&bo_phan=chua-phan"
                    class="flex min-h-9 items-center self-start whitespace-nowrap rounded-full bg-[#fff1d6] px-3 text-[0.8125rem] font-semibold text-ui-warn-ink no-underline md:min-h-10 md:self-auto md:rounded-[10px]"
                >
                    {format!("{unassigned} người chưa phân bộ phận ›")}
                </a>
            })}
        </div>
    }
}
