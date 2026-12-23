//! Ô kế hoạch tự động (bản mẫu `.pc/.pd/.pu/.po`): ngày đã bảo trì (xanh), "X" đến kỳ chưa làm (vàng),
//! "X" quá hạn (đỏ, gồm hạn đúng hôm nay), hoặc trống. Dùng ở Kế hoạch năm, Lịch tháng và Chi tiết thiết bị.

use leptos::prelude::*;

use crate::api::plan::PlanCell;

const BASE: &str = "inline-flex h-[1.375rem] min-w-9 items-center justify-center rounded-[5px]";

#[component]
pub fn PlanCellView(cell: PlanCell) -> impl IntoView {
    match cell {
        PlanCell::Empty => view! { <span class=format!("{BASE} text-[#a3a8ad]")>"·"</span> }.into_any(),
        PlanCell::Done { label, tip } => view! {
            <span title=tip class=format!("{BASE} bg-[#e5f2ea] text-[0.6875rem] font-semibold text-[#1d5e37]")>{label}</span>
        }
        .into_any(),
        PlanCell::Due { overdue, tip } => {
            let color = if overdue { "bg-[#fde2da] text-[#9a3412]" } else { "bg-[#fff1d6] text-[#8a4b00]" };
            view! { <span title=tip class=format!("{BASE} text-xs font-bold {color}")>"X"</span> }.into_any()
        }
    }
}
