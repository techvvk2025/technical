//! Hai thẻ Lịch tiệc của trang chủ: "Lịch tiệc 7 ngày tới" và "Lịch tiệc tháng" (có nút chuyển tháng ngay tại chỗ).
//! Nằm trong gói Lịch tiệc để trang chủ chỉ việc đặt `<UpcomingCard/>` và `<MonthCard/>`; sửa thẻ ở đây không đụng trang chủ.
use leptos::prelude::*;
use leptos_router::components::A;

use super::api::{load_banquet_month, upcoming_banquet, EventSummary};
use crate::components::cards::ChartCard;
use crate::components::format::fmt_int;

const NOT_LOADED: &str = "Không tải được dữ liệu.";

/// Buổi trong ngày theo giờ bắt đầu (8, 11, 18 giờ).
fn slot_label(slot: i32) -> &'static str {
    match slot {
        8 => "Sáng",
        11 => "Trưa",
        18 => "Tối",
        _ => "",
    }
}

/// "2026-12-12" -> "12/12". Chuỗi lạ thì giữ nguyên.
fn short_date(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [_, m, d] => format!("{d}/{m}"),
        _ => iso.to_string(),
    }
}

/// `with_slot`: có ghi buổi (Sáng/Trưa/Tối) không. Banquet chỉ phân buổi gần đúng (trước/sau 14 giờ) nên không ghi buổi,
/// giờ thật nằm ở nhãn bên phải.
fn event_list(items: Vec<EventSummary>, empty: &'static str, with_slot: bool) -> AnyView {
    if items.is_empty() {
        return view! { <p class="py-8 text-center text-sm text-slate-500">{empty}</p> }.into_any();
    }
    let rows = items
        .into_iter()
        .map(|e| {
            let when = if with_slot { format!("{} · {}", short_date(&e.date), slot_label(e.slot)) } else { short_date(&e.date) };
            view! {
                <li class="flex items-start justify-between gap-3 py-3">
                    <div class="min-w-0">
                        <p class="text-xs text-slate-400">{when}</p>
                        <p class="truncate text-sm text-slate-100">{e.event_name}</p>
                    </div>
                    <span class="shrink-0 rounded-full bg-cyan-400/10 px-2 py-0.5 text-[0.6875rem] text-cyan-300">{e.event_type}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="divide-y divide-white/5">{rows}</ul> }.into_any()
}

#[component]
pub fn UpcomingCard() -> impl IntoView {
    let list = Resource::new(|| (), |_| upcoming_banquet(7));
    view! {
        <ChartCard title="Lịch tiệc 7 ngày tới" subtitle="Từ Banquet, kèm giờ">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || list.get().map(|r| match r {
                    Ok(items) => event_list(items, "Không có tiệc nào trong 7 ngày tới.", false),
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}

/// Lịch tháng gọn của trang chủ: cùng dữ liệu với trang Lịch (`load_banquet_month`), có nút chuyển tháng ngay tại chỗ.
#[component]
pub fn MonthCard() -> impl IntoView {
    let ym = RwSignal::new((None::<i32>, None::<u32>));
    let data = Resource::new(move || ym.get(), |(y, m)| load_banquet_month(y, m));
    let go = move |prev: bool| {
        if let Some(Ok(m)) = data.get_untracked() {
            let (y, mo) = if prev { m.prev } else { m.next };
            ym.set((Some(y), Some(mo)));
        }
    };
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5 xl:col-span-3 md:col-span-2">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || data.get().map(|r| match r {
                    Ok(m) => {
                        let first = m.first_weekday as usize;
                        let today = m.today.clone();
                        let (year, month) = (m.year, m.month);
                        let heads = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"]
                            .map(|h| view! { <div class="pb-1 text-center text-[0.6875rem] font-semibold text-slate-400">{h}</div> })
                            .into_iter()
                            .collect_view();
                        let blanks = (0..first).map(|_| view! { <div></div> }).collect_view();
                        let days = (1..=m.days_in_month)
                            .map(|day| {
                                let date = format!("{year:04}-{month:02}-{day:02}");
                                let ring = if date == today { " ring-2 ring-rose-400" } else { "" };
                                match m.days.iter().find(|d| d.day == day) {
                                    Some(d) => {
                                        let href = format!("/events?y={year}&m={month}&d={}", d.day);
                                        let n_txt = format!("{} tiệc", d.events);
                                        let guests = (d.guests > 0).then(|| {
                                            let g = fmt_int(d.guests);
                                            view! { <span class="block text-amber-300">{g}</span> }
                                        });
                                        view! {
                                            <A
                                                href=href
                                                attr:class=format!("block min-h-[3.4rem] rounded-md border border-white/10 border-t-2 border-t-cyan-400 bg-slate-950/40 p-1 text-[0.6875rem] leading-tight hover:bg-slate-900{ring}")
                                            >
                                                <i class="block text-[0.625rem] not-italic text-slate-500">{day}</i>
                                                <b class="block text-cyan-300">{n_txt}</b>
                                                {guests}
                                            </A>
                                        }
                                        .into_any()
                                    }
                                    None => view! {
                                        <div class=format!("min-h-[3.4rem] rounded-md border border-white/10 bg-slate-950/40 p-1{ring}")>
                                            <i class="block text-[0.625rem] not-italic text-slate-500">{day}</i>
                                        </div>
                                    }
                                    .into_any(),
                                }
                            })
                            .collect_view();
                        view! {
                            <div class="flex items-start justify-between gap-3">
                                <div>
                                    <h2 class="text-base font-semibold text-white">{format!("Lịch tiệc tháng {}/{}", m.month, m.year)}</h2>
                                    <p class="mb-3 mt-0.5 text-xs text-slate-400">
                                        {format!("{} tiệc · {} khách", fmt_int(m.total_events), fmt_int(m.total_guests))}
                                    </p>
                                </div>
                                <div class="flex shrink-0 gap-1">
                                    <button type="button" aria-label="Tháng trước" class="rounded-lg border border-white/10 px-2.5 py-1 text-slate-300 hover:bg-white/5" on:click=move |_| go(true)>"◀"</button>
                                    <button type="button" aria-label="Tháng sau" class="rounded-lg border border-white/10 px-2.5 py-1 text-slate-300 hover:bg-white/5" on:click=move |_| go(false)>"▶"</button>
                                </div>
                            </div>
                            <div class="grid grid-cols-7 gap-1">{heads}{blanks}{days}</div>
                        }
                        .into_any()
                    }
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </div>
    }
}
