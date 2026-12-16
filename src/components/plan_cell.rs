//! Ô kế hoạch tự động (bản mẫu `.pc/.pd/.pu/.po`): ngày đã bảo trì (xanh), "X" đến kỳ chưa làm (vàng),
//! "X" quá hạn (đỏ, gồm hạn đúng hôm nay), hoặc trống. Dùng ở Kế hoạch năm, Lịch tháng và Chi tiết thiết bị.

use leptos::prelude::*;

use crate::api::plan::{PlanCell, PlanStats};
use crate::components::format::fmt_int;

const BASE: &str = "inline-flex h-[22px] min-w-9 items-center justify-center rounded-[5px]";

#[component]
pub fn PlanCellView(cell: PlanCell) -> impl IntoView {
    match cell {
        PlanCell::Empty => view! { <span class=format!("{BASE} text-[#a3a8ad]")>"·"</span> }.into_any(),
        PlanCell::Done { label, tip } => view! {
            <span title=tip class=format!("{BASE} bg-[#e5f2ea] text-[11px] font-semibold text-[#1d5e37]")>{label}</span>
        }
        .into_any(),
        PlanCell::Due { overdue, tip } => {
            let color = if overdue { "bg-[#fde2da] text-[#9a3412]" } else { "bg-[#fff1d6] text-[#8a4b00]" };
            view! { <span title=tip class=format!("{BASE} text-xs font-bold {color}")>"X"</span> }.into_any()
        }
    }
}

/// Chú thích ý nghĩa các ô.
#[component]
pub fn PlanLegend() -> impl IntoView {
    view! {
        <div class="mb-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-xs text-slate-400">
            <span class="flex items-center gap-2">
                <PlanCellView cell=PlanCell::Done { label: "08/01".into(), tip: String::new() } />
                "Đã bảo trì: hiện ngày thực hiện (lấy từ Lịch sử bảo trì)"
            </span>
            <span class="flex items-center gap-2">
                <PlanCellView cell=PlanCell::Due { overdue: false, tip: String::new() } />
                "Đến kỳ, chưa thực hiện"
            </span>
            <span class="flex items-center gap-2">
                <PlanCellView cell=PlanCell::Due { overdue: true, tip: String::new() } />
                "Đã quá hạn, chưa thực hiện"
            </span>
            <span class="flex items-center gap-2">
                <PlanCellView cell=PlanCell::Empty />
                "Không có kỳ bảo trì"
            </span>
        </div>
    }
}

/// Dòng tóm tắt dưới bộ lọc. `lead` là phần đầu (ví dụ "Năm 2026: 52 thiết bị có tần suất bảo trì").
#[component]
pub fn PlanSummary(#[prop(into)] lead: String, stats: PlanStats) -> impl IntoView {
    view! {
        <p class="mb-2 text-sm text-slate-300">
            {lead}
            " · "
            <b>{fmt_int(stats.total())}</b>
            " lượt: đã làm "
            <b class="text-emerald-300">{fmt_int(stats.done)}</b>
            ", chưa làm "
            <b class="text-amber-300">{fmt_int(stats.pending)}</b>
            {(stats.overdue > 0).then(|| view! {
                " (trong đó "
                <b class="text-rose-300">{fmt_int(stats.overdue)}</b>
                " quá hạn)"
            })}
        </p>
    }
}
