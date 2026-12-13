//! Các khối của trang chủ. Mỗi khối gắn với một tính năng (`crate::apps::FEATURES`) và CHỈ được dựng khi người dùng
//! được dùng tính năng đó: tính năng bị tắt thì khối ẩn hẳn và không gọi dữ liệu của nó.
use leptos::prelude::*;

use crate::api::apps::home_recent_activity;
use crate::api::dashboard::{dashboard_data, DashboardData};
use crate::components::cards::{CardNote, ChartCard, GroupList, SourceLine, StatCard};
use crate::components::charts::{BarChart, GroupDonut};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::icons::IconKind;
use crate::components::year_select::YearSelect;
use crate::event_visual::ui::{MonthCard, UpcomingCard};
use crate::pages::dashboard::{overdue_list, recent_list, upcoming_list};
use crate::state::AppState;

const NOT_LOADED: &str = "Không tải được dữ liệu.";

/// Toàn bộ phần thân trang chủ, theo danh sách tính năng người dùng được dùng.
#[component]
pub fn HomeBlocks(features: Vec<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let has = |k: &str| features.iter().any(|f| f == k);
    let overview = has("maintenance.overview");
    // Một lần gọi dữ liệu Tổng quan cho cả các thẻ lẫn khối "Theo nhóm"; không được dùng Tổng quan thì không gọi
    let data = Resource::new(move || state.year.get(), move |y| async move {
        if overview { dashboard_data(y, None).await.map(Some) } else { Ok(None) }
    });
    let banquet = has("events.week");
    let events = has("events.week");

    view! {
        {overview.then(|| view! { <OverviewBlocks data=data /> })}
        <div class="grid grid-cols-1 gap-3 sm:gap-4 md:grid-cols-2 xl:grid-cols-3">
            {overview.then(|| view! { <GroupCard data=data /> })}
            {banquet.then(|| view! { <UpcomingCard /> })}
            <ActivityCard />
            {events.then(|| view! { <MonthCard /> })}
        </div>
    }
}

/// Thẻ số, biểu đồ tuần, sắp đến hạn, theo nhóm: cùng thuộc tính năng Tổng quan, dùng chung một lần gọi dữ liệu.
#[component]
fn OverviewBlocks(data: Resource<Result<Option<DashboardData>, ServerFnError>>) -> impl IntoView {
    view! {
        <div class="flex justify-end">
            <YearSelect />
        </div>
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                data.get().map(|r| match r {
                    Ok(None) => ().into_any(),
                    Ok(Some(d)) => {
                        let (year, month) = (d.year, d.month);
                        let mp_total = d.month_plan.total();
                        let counts: Vec<i64> = d.week_plan.iter().map(|w| w.count).collect();
                        let labels: Vec<String> = d.week_plan.iter().map(|w| format!("Tuần {}", w.week)).collect();
                        let ranges: Vec<String> = d.week_plan.iter().map(|w| w.range.clone()).collect();
                        let current = d.week_plan.iter().position(|w| w.current).map(|i| i as i32 + 1).unwrap_or(0);
                        let empty = if mp_total > 0 {
                            String::new()
                        } else {
                            format!("Tháng {month}/{year} chưa có lượt bảo trì nào (cần thiết bị có tần suất và lịch sử bảo trì)")
                        };
                        // Trang chủ xếp "Sắp đến hạn" và "Quá hạn" chồng nhau cạnh biểu đồ: mỗi thẻ 3 dòng cho vừa chiều cao
                        // biểu đồ (ảnh mẫu đã duyệt). Danh sách đầy đủ ở Bảo trì → Tổng quan.
                        let upcoming: Vec<_> = d.upcoming.iter().take(3).cloned().collect();
                        let overdue: Vec<_> = d.overdue.iter().take(3).cloned().collect();
                        let overdue_total = d.overdue_total;
                        let year_label = d.year;
                        view! {
                            <DetailCards data=d.clone() />
                            <div class="grid grid-cols-1 gap-3 sm:gap-4 lg:grid-cols-3">
                                <div class="lg:col-span-2">
                                    <ChartCard
                                        title=format!("Kế hoạch bảo trì theo tuần · tháng {month}/{year}")
                                        subtitle="Số thiết bị có ngày bảo trì hoặc đến kỳ mỗi tuần"
                                    >
                                        <BarChart counts=counts labels=labels sub_labels=ranges selected=current empty_message=empty />
                                    </ChartCard>
                                </div>
                                <div class="flex flex-col gap-3 sm:gap-4">
                                    <ChartCard title="Sắp đến hạn" subtitle="Đến hạn trong 30 ngày tới">
                                        {upcoming_list(upcoming)}
                                    </ChartCard>
                                    <ChartCard
                                        title="Quá hạn"
                                        subtitle=format!("Kỳ bảo trì năm {year_label} đã đến hạn mà chưa có thực hiện")
                                    >
                                        {overdue_list(overdue, overdue_total)}
                                    </ChartCard>
                                </div>
                            </div>
                        }
                        .into_any()
                    }
                    Err(e) => view! { <ErrorNotice title="Không tải được số liệu." message=e.to_string() /> }.into_any(),
                })
            }}
        </Transition>
    }
}

/// Sáu thẻ chi tiết: tổng thiết bị, cần bảo trì trong năm và tháng, công việc đã hoàn thành / chưa hoàn thành / quá hạn
/// (ba thẻ cuối kèm số thiết bị theo nhóm). Số liệu lấy từ kế hoạch tự tính của năm và tháng đang chọn.
#[component]
fn DetailCards(data: DashboardData) -> impl IntoView {
    let (year, month) = (data.year, data.month);
    let yp = data.year_plan.clone();
    let mp = data.month_plan.clone();
    let has_year = yp.devices_with_frequency > 0;
    let empty_year = "Chưa có thiết bị nào có tần suất bảo trì";
    let no_history = yp.no_history;
    let (in_a, in_b, in_c) = {
        let t = format!("Trong tháng {month}/{year}");
        (t.clone(), t.clone(), t)
    };
    let month_has = mp.devices_with_frequency > 0;
    let groups = data.month_groups.clone();
    let (m_in_period, m_total, m_done, m_pending, m_overdue) = (mp.devices_in_period, mp.total(), mp.done, mp.pending, mp.overdue);
    let (y_devices, y_total) = (yp.devices_with_frequency, yp.total());
    view! {
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4 xl:grid-cols-3">
            <StatCard label="Tổng số thiết bị" icon=IconKind::Equipment tile_class="bg-cyan-400/15 text-cyan-300">
                <SourceLine source="Đang quản lý" value=Some(data.equipment_total) empty="" unit="thiết bị" />
                <CardNote text=format!("{} nhóm thiết bị", data.groups.len()) />
            </StatCard>

            <StatCard
                label=format!("Cần bảo trì trong năm {year}")
                icon=IconKind::CalendarYear
                tile_class="bg-blue-400/15 text-blue-300"
            >
                <SourceLine source="Thiết bị có tần suất" value=has_year.then_some(y_devices) empty=empty_year unit="thiết bị" />
                <SourceLine source="Kế hoạch năm" value=has_year.then_some(y_total) empty="" unit="lượt" />
                {(has_year && no_history > 0).then(|| view! {
                    <CardNote text=format!("{no_history} thiết bị chưa có lịch sử nên chưa tính được kỳ") />
                })}
            </StatCard>

            <StatCard
                label=format!("Cần bảo trì trong tháng {month}/{year}")
                icon=IconKind::CalendarMonth
                tile_class="bg-violet-400/15 text-violet-300"
            >
                <SourceLine source="Thiết bị đến kỳ" value=month_has.then_some(m_in_period) empty=empty_year unit="thiết bị" />
                <SourceLine source="Lượt trong tháng" value=month_has.then_some(m_total) empty="" unit="lượt" />
            </StatCard>

            <StatCard label="Công việc đã hoàn thành" icon=IconKind::Check tile_class="bg-emerald-400/15 text-emerald-300">
                <SourceLine source=in_a value=month_has.then_some(m_done) empty=empty_year unit="việc" />
                <GroupList groups=groups.done />
            </StatCard>

            <StatCard label="Công việc chưa hoàn thành" icon=IconKind::History tile_class="bg-amber-400/15 text-amber-300">
                <SourceLine source=in_b value=month_has.then_some(m_pending) empty=empty_year unit="việc" />
                <GroupList groups=groups.pending />
            </StatCard>

            <StatCard label="Công việc quá hạn" icon=IconKind::Alert tile_class="bg-rose-400/15 text-rose-300">
                <SourceLine source=in_c value=month_has.then_some(m_overdue) empty=empty_year unit="việc" />
                {month_has.then(|| view! { <CardNote text="Kỳ đã qua mà chưa có thực hiện (nằm trong công việc chưa hoàn thành)." /> })}
                <GroupList groups=groups.overdue />
            </StatCard>
        </div>
    }
}

/// Khối "Theo nhóm thiết bị": cùng nguồn dữ liệu với các thẻ Tổng quan, nằm chung hàng với lịch tiệc, sự kiện, hoạt động.
#[component]
fn GroupCard(data: Resource<Result<Option<DashboardData>, ServerFnError>>) -> impl IntoView {
    view! {
        <ChartCard title="Theo nhóm thiết bị" subtitle="Tỷ trọng số thiết bị của từng nhóm">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || data.get().map(|r| match r {
                    Ok(Some(d)) => view! { <GroupDonut groups=d.groups /> }.into_any(),
                    _ => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}

#[component]
fn ActivityCard() -> impl IntoView {
    let recent = Resource::new(|| (), |_| home_recent_activity());
    view! {
        <ChartCard title="Hoạt động gần đây" subtitle="Nhập dữ liệu và thay đổi dữ liệu mới nhất">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || recent.get().map(|r| match r {
                    Ok(items) => recent_list(items),
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}
