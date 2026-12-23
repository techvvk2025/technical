//! Trang `/sua-chua`: bộ lọc, chip tab trạng thái, danh sách phiếu, phân trang và mở các cửa sổ.

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::components::ui::{use_period_query, ExportButtons, PeriodSelect};
use super::chung::{GHOST_BTN, PRIMARY_BTN};
use super::the_phieu::RepairRow;
use super::bao_sua::ReportModal;
use super::chi_tiet::DetailModal;
use super::thao_tac::{CardAction, CardActionHost};

#[component]
pub fn SuaChuaPage() -> impl IntoView {
    let query = use_query_map();
    let tab = RwSignal::new(TAB_OPEN.to_string());
    let category = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let applied = RwSignal::new(String::new());
    let page = RwSignal::new(1i64);
    let refresh = RwSignal::new(0u32);
    // (id phiếu, tên hạng mục = tên cửa sổ Chi tiết)
    let detail = RwSignal::new(None::<(String, String)>);
    // Cửa sổ mở từ nút chính trên thẻ phiếu
    let action = RwSignal::new(None::<(CardAction, String)>);
    // Some(None) = form trống; Some(Some(id)) = form có sẵn thiết bị (từ danh sách thiết bị)
    let report = RwSignal::new(None::<Option<String>>);
    // Lịch sử sửa chữa của một thiết bị (từ danh sách thiết bị): mọi trạng thái
    let history_of = RwSignal::new(query.with_untracked(|q| q.get("thiet-bi").unwrap_or_default()));
    if history_of.get_untracked().is_empty() {
        // mặc định: tab đang chờ
    } else {
        tab.set("ALL".to_string());
    }
    // Mở sẵn form báo sửa khi đi từ danh sách thiết bị (?bao-hong=<id thiết bị>)
    let pre = query.with_untracked(|q| q.get("bao-hong").unwrap_or_default());
    if !pre.is_empty() {
        // Chỉ mở trên trình duyệt: form giữ ảnh bằng tín hiệu cục bộ, máy chủ dựng form thì mở thẳng link này bị treo (L033)
        Effect::new(move |_| report.set(Some(Some(pre.clone()))));
    }

    // Kỳ lọc Tháng/Quý + Năm theo ngày báo sửa (S2), giữ trên địa chỉ trang như các trang khác
    let period = use_period_query();
    // Đổi kỳ thì về trang 1
    Effect::new(move |prev: Option<crate::components::ui::PeriodQuery>| {
        let q = period.get();
        if prev.is_some_and(|p| p != q) {
            page.set(1);
        }
        q
    });
    let options = Resource::new(|| (), |_| suachua_options());
    let no_report = RwSignal::new(false);
    Effect::new(move |_| if let Some(Ok(o)) = options.get() { no_report.set(o.no_report) });
    // Bộ lọc đang xem, dùng cho nút Xuất Excel / CSV
    let export = Signal::derive(move || {
        let q = period.get();
        export_query(&RepairFilter {
            tab: tab.get(),
            category_id: category.get(),
            equipment_id: history_of.get(),
            search: applied.get(),
            ky: q.ky.map(|k| k.param()),
            nam: q.nam,
            ..Default::default()
        })
    });
    let rows = Resource::new(
        move || (tab.get(), category.get(), history_of.get(), applied.get(), page.get(), refresh.get(), period.get()),
        |(tab, category_id, equipment_id, search, page, _, q)| {
            suachua_list(RepairFilter { tab, category_id, equipment_id, search, page, page_size: logic::DEFAULT_PAGE_SIZE, ky: q.ky.map(|k| k.param()), nam: q.nam })
        },
    );
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let changed = Callback::new(move |_: ()| refresh.update(|n| *n += 1));

    let chip = move |key: &'static str, label: &'static str, count: Option<i64>| {
        let text = match count {
            Some(n) => format!("{label} ({n})"),
            None => label.to_string(),
        };
        view! {
            <button
                type="button"
                class=move || if tab.get() == key {
                    "rounded-full bg-cyan-400 px-4 py-1.5 text-xs font-semibold text-slate-950"
                } else {
                    "rounded-full bg-white/5 px-4 py-1.5 text-xs text-slate-300 transition hover:bg-white/10"
                }
                on:click=move |_| {
                    tab.set(key.to_string());
                    page.set(1);
                }
            >
                {text}
            </button>
        }
    };

    view! {
        // Khối trên cố định khi cuộn (máy tính): tiêu đề và bộ lọc trên một dòng (sua-chua.md mục 2).
        <div class="dau-co-dinh">
        <div class="mb-3 flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <h1 class="m-0 text-xl font-bold text-white md:text-[1.75rem]">{crate::apps::SUACHUA_NAME}</h1>
        // Màn hình rộng: cạnh tiêu đề; máy tính hẹp hơn: ở hàng tab để tiêu đề và bộ lọc còn đủ một dòng;
        // điện thoại: dưới danh sách (khung PhieuSuaChua, MPhieuSuaChua)
        <div class="hidden 2xl:block"><ExportButtons query=export feature="suachua.export" path="/sua-chua/xuat" /></div>
        <form
            class="flex w-full flex-wrap items-center gap-2 lg:w-auto lg:flex-1 lg:justify-end"
            on:submit=move |ev| {
                ev.prevent_default();
                applied.set(search.get_untracked());
                page.set(1);
            }
        >
            <input
                type="search"
                placeholder="Tìm mã, đối tượng, vị trí, mô tả, bộ phận..."
                class="h-10 min-w-0 flex-1 rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 sm:max-w-sm"
                prop:value=move || search.get()
                on:input=move |ev| search.set(event_target_value(&ev))
            />
            <button type="submit" class="h-10 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300">"Tìm"</button>
            <Transition fallback=|| ()>
                {move || options.get().and_then(|r| r.ok()).map(|o| view! {
                    <select
                        class="h-10 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none"
                        on:change=move |ev| {
                            category.set(event_target_value(&ev));
                            page.set(1);
                        }
                    >
                        <option class="bg-slate-900" value="">"Mọi hạng mục"</option>
                        {o.categories.into_iter().map(|c| view! { <option class="bg-slate-900" value=c.id.clone()>{c.name.clone()}</option> }).collect_view()}
                    </select>
                })}
            </Transition>
            // Kỳ chỉ áp cho tab Đã đóng; tab khác luôn hiện mọi phiếu đang mở (người dùng chốt 22/12/2026)
            {move || (history_of.get().is_empty() && tab.get() == TAB_CLOSED).then(|| view! { <PeriodSelect app="suachua" compact=true /> })}
        </form>
        </div>
        {move || (!history_of.get().is_empty()).then(|| view! {
            <div class="mb-3 flex flex-wrap items-center gap-3 rounded-xl border border-cyan-400/30 bg-cyan-400/10 px-3.5 py-2.5 text-sm text-cyan-100">
                <span>"Lịch sử sửa chữa của một thiết bị (mọi trạng thái)."</span>
                <button type="button" class="text-cyan-300 underline" on:click=move |_| { history_of.set(String::new()); tab.set(TAB_OPEN.to_string()); page.set(1); }>"Xem tất cả yêu cầu"</button>
            </div>
        })}
        </div>

        <div class="mb-3 flex flex-wrap items-center gap-2">
            <Transition fallback=|| ()>
                {move || rows.get().and_then(|r| r.ok()).map(|data| {
                    let c = data.counts;
                    view! {
                        {chip(TAB_OPEN, "Chờ xử lý", Some(c.open))}
                        {chip(TAB_IN_PROGRESS, "Đang sửa", Some(c.in_progress))}
                        {chip(TAB_WAITING, "Đang chờ duyệt", Some(c.waiting))}
                        {chip(TAB_CLOSED, "Đã đóng", Some(c.closed))}
                        {move || (tab.get() == "ALL").then(|| chip("ALL", "Tất cả", None))}
                    }
                })}
            </Transition>
            // Người theo dõi thuộc bộ phận kỹ thuật không tạo yêu cầu (máy chủ cũng chặn)
            <div class="flex w-full items-center gap-2 sm:ml-auto sm:w-auto">
                <div class="hidden md:block 2xl:hidden"><ExportButtons query=export feature="suachua.export" path="/sua-chua/xuat" /></div>
                {move || (!no_report.get()).then(|| view! { <button type="button" class=format!("{PRIMARY_BTN} w-full sm:w-auto") on:click=move |_| report.set(Some(None))>"+ Tạo yêu cầu sửa chữa"</button> })}
            </div>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || rows.get().map(|result| match result {
                Err(e) => view! { <ErrorNotice title="Không tải được danh sách sửa chữa." message=crate::components::ui::err_text(&e) /> }.into_any(),
                Ok(data) => {
                    let pages = data.total_pages();
                    let current = data.page;
                    let total = data.total;
                    let list = if data.items.is_empty() {
                        view! { <p class="rounded-2xl border border-white/10 bg-slate-900/60 p-8 text-center text-sm text-slate-400">"Không có yêu cầu nào ở mục này."</p> }.into_any()
                    } else {
                        view! {
                            <div class="space-y-2.5">
                                {data.items.into_iter().map(|it| view! { <RepairRow item=it detail=detail action=action busy=busy changed=changed toasts=toasts /> }).collect_view()}
                            </div>
                        }.into_any()
                    };
                    view! {
                        {list}
                        <div class="mt-3 flex items-center justify-between gap-3 text-xs text-slate-400">
                            <span>{format!("{total} yêu cầu · trang {current}/{pages}")}</span>
                            <span class="flex gap-2">
                                <button type="button" class=GHOST_BTN disabled={current <= 1} on:click=move |_| page.set(current - 1)>"Trước"</button>
                                <button type="button" class=GHOST_BTN disabled={current >= pages} on:click=move |_| page.set(current + 1)>"Sau"</button>
                            </span>
                        </div>
                    }.into_any()
                }
            })}
        </Transition>

        <div class="mt-3 flex justify-end md:hidden"><ExportButtons query=export feature="suachua.export" path="/sua-chua/xuat" /></div>

        {move || detail.get().map(|(id, title)| view! {
            <DetailModal id=id title=title on_close=Callback::new(move |_| detail.set(None)) on_changed=changed />
        })}
        {move || action.get().map(|(act, id)| view! {
            <CardActionHost id=id action=act options=options.get_untracked().and_then(|r| r.ok())
                on_close=Callback::new(move |_| action.set(None)) on_done=Callback::new(move |_| { action.set(None); refresh.update(|n| *n += 1); }) />
        })}
        {move || report.get().map(|pre| view! {
            <Suspense fallback=|| ()>
                {move || options.get().and_then(|r| r.ok()).map(|o| view! {
                    <ReportModal options=o prefill=pre.clone() on_close=Callback::new(move |_| report.set(None)) on_done=Callback::new(move |_| { report.set(None); refresh.update(|n| *n += 1); }) />
                })}
            </Suspense>
        })}
    }
}
