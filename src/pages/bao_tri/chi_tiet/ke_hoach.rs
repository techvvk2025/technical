//! "Kế hoạch bảo trì" block: last maintenance, next due date and the 12 month cells of the year.

use leptos::prelude::*;

use crate::api::equipment::DevicePlan;
use crate::components::plan_cell::PlanCellView;

#[component]
fn Dong(label: &'static str, value: String, #[prop(optional)] late: bool) -> impl IntoView {
    let color = if late { "text-ui-warn-ink" } else { "" };
    view! {
        <div class="flex items-start justify-between gap-4 border-t border-ui-line-soft py-1.5 text-sm md:py-[0.5625rem]">
            <dt class="shrink-0 whitespace-nowrap text-ui-muted">{label}</dt>
            <dd class=format!("m-0 break-words text-right font-semibold {color}")>{value}</dd>
        </div>
    }
}

/// Plain component (the plan is computed on the server and arrives with the detail).
#[component]
pub fn KeHoach(plan: DevicePlan) -> impl IntoView {
    let body = if !plan.has_frequency {
        view! {
            <p class="m-0 py-6 text-center text-sm text-ui-muted">
                "Thiết bị chưa có tần suất bảo trì (1 tháng, 6 tháng, 1 năm...) nên không lên kế hoạch."
            </p>
        }
        .into_any()
    } else {
        let next = match (plan.next_due.clone(), plan.overdue) {
            (Some(d), true) => format!("{d} (đã quá hạn)"),
            (Some(d), false) => d,
            (None, _) => "Chưa bảo trì".to_string(),
        };
        let cells = plan
            .cells
            .into_iter()
            .enumerate()
            .map(|(i, cell)| {
                view! {
                    <div class="flex flex-col items-center gap-1">
                        <span class="text-[0.5625rem] text-[#8a9098] md:text-[0.625rem]">{format!("T{}", i + 1)}</span>
                        <PlanCellView cell=cell />
                    </div>
                }
            })
            .collect_view();
        view! {
            <dl class="m-0">
                <Dong
                    label="Bảo trì gần nhất"
                    value=plan.last_done.clone().unwrap_or_else(|| "Chưa có trong Lịch sử bảo trì".to_string())
                />
                <Dong label="Kỳ tiếp theo" value=next late=plan.overdue />
            </dl>
            <p class="m-0 mb-1.5 mt-3 text-xs text-ui-muted">{format!("Năm {}", plan.year)}</p>
            <div class="grid grid-cols-6 gap-x-1 gap-y-0.5 md:grid-cols-12 md:gap-1.5">{cells}</div>
        }
        .into_any()
    };
    view! {
        <section class="min-w-0 rounded-xl border border-ui-line bg-ui-surface">
            <h2 class="m-0 px-3 pb-1.5 pt-2.5 text-base font-bold md:px-[1.125rem] md:pt-3.5">"Kế hoạch bảo trì"</h2>
            <div class="px-3 pb-2.5 pt-1 md:px-[1.125rem] md:pb-4">{body}</div>
        </section>
    }
}
