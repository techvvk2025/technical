use leptos::prelude::*;

use crate::api::annual::{annual_status_counts, list_annual_plan, AnnualFilter};
use crate::api::equipment::equipment_filter_options;
use crate::api::export::annual_query;
use crate::components::annual_grid::AnnualGrid;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::export_links::ExportLinks;
use crate::components::page::PageHeader;
use crate::components::plan_filters::PlanFilterBar;
use crate::components::year_select::YearSelect;
use crate::state::AppState;

/// Kế hoạch bảo trì năm: chỉ xem, tự tính từ tần suất và Lịch sử bảo trì (xem `server/auto_plan.rs`).
#[component]
pub fn AnnualPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    let filter = RwSignal::new(AnnualFilter::default());
    let rows = Resource::new(
        move || (state.year.get(), filter.get()),
        |(year, f)| list_annual_plan(year, f),
    );
    let options = Resource::new(|| (), |_| equipment_filter_options());
    // Số lượt theo trạng thái: phụ thuộc năm, tháng và nhóm, KHÔNG phụ thuộc nút trạng thái đang chọn
    let counts = Resource::new(
        move || (state.year.get(), filter.with(|f| (f.month, f.group.clone()))),
        |(year, (month, group))| annual_status_counts(year, month, group),
    );

    // Đổi năm: về trang đầu
    Effect::new(move |previous: Option<i32>| {
        let year = state.year.get();
        if previous.is_some_and(|p| p != year) {
            filter.update(|f| f.page = 1);
        }
        year
    });

    let groups = Signal::derive(move || {
        options.get().and_then(|r| r.ok()).map(|o| o.groups).unwrap_or_default()
    });

    view! {
        <PageHeader
            title="Kế hoạch bảo trì năm"
            description="Tự tính từ tần suất của thiết bị và ngày bảo trì gần nhất trong Lịch sử bảo trì. Không cần nhập tay."
        >
            <YearSelect />
            <ExportLinks dataset="annual" query=Signal::derive(move || annual_query(state.year.get(), &filter.get())) />
        </PageHeader>

        <PlanFilterBar
            groups=groups
            month=Signal::derive(move || filter.with(|f| f.month))
            month_all_label=Some("Cả năm")
            group=Signal::derive(move || filter.with(|f| f.group.clone()))
            status=Signal::derive(move || filter.with(|f| f.status.clone()))
            counts=Signal::derive(move || counts.get().and_then(|r| r.ok()))
            on_month=Callback::new(move |m: i32| filter.update(|f| {
                f.month = m;
                f.page = 1;
            }))
            on_group=Callback::new(move |g: String| filter.update(|f| {
                f.group = g;
                f.page = 1;
            }))
            on_status=Callback::new(move |s: String| filter.update(|f| {
                f.status = s;
                f.page = 1;
            }))
            on_clear=Callback::new(move |_| filter.update(|f| {
                f.month = 0;
                f.group.clear();
                f.status.clear();
                f.page = 1;
            }))
        />

        <div class="mt-4">
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    rows.get().map(|result| match result {
                        Ok(data) => view! { <AnnualGrid data=data filter=filter /> }.into_any(),
                        Err(e) => view! {
                            <ErrorNotice title="Không tải được kế hoạch năm." message=e.to_string() />
                        }
                        .into_any(),
                    })
                }}
            </Transition>
        </div>
    }
}
