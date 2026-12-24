//! Table block of the equipment list: count line, desktop table with sortable headers, phone cards and the page buttons
//! (an empty list shows only the header row, no message and no page buttons). A plain component: it gets the loaded rows (which carry the filter the server used) and
//! builds its links from that, so it reads no Resource and no URL while rendering.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::go_to;
use super::xem_nhanh::{KhungXemNhanh, XemNhanh};
use crate::api::equipment::EquipmentRows;
use crate::components::format::fmt_int;

const NUT_SUA: &str = "h-8 shrink-0 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft";
const CHIP: &str = "whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px text-[0.6875rem] text-ui-ink-2";

fn dang_boi_chu() -> bool {
    #[cfg(feature = "hydrate")]
    {
        window().get_selection().ok().flatten().is_some_and(|s| !s.is_collapsed())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

/// Same frame and size as the loaded table while the first page arrives.
#[component]
pub fn BangSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2 md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-5 md:py-4" aria-busy="true" data-slow-hint="">
            {(0..10).map(|_| view! { <div class="h-11 rounded-lg bg-ui-line-soft"></div> }).collect_view()}
        </div>
    }
}

/// `can_update`: hiện nút Sửa ở từng dòng; bấm thì gọi `on_sua` với mã thiết bị.
#[component]
pub fn BangThietBi(data: EquipmentRows, can_update: bool, on_sua: Callback<String>) -> impl IntoView {
    let navigate = use_navigate();
    let filter = data.filter.clone();
    let total_pages = data.total_pages();
    let page = data.page;
    let empty = data.items.is_empty();
    let xem = XemNhanh::new();

    // One sort button per column: same column flips the direction, another column starts ascending.
    let sort_header = {
        let filter = filter.clone();
        let navigate = navigate.clone();
        move |label: &'static str, key: &'static str, width: &'static str| {
            let arrow = if filter.sort != key {
                ""
            } else if filter.desc {
                "▼"
            } else {
                "▲"
            };
            let (filter, navigate) = (filter.clone(), navigate.clone());
            let on_click = move |_| {
                let mut f = filter.clone();
                if f.sort == key {
                    f.desc = !f.desc;
                } else {
                    f.sort = key.to_string();
                    f.desc = false;
                }
                f.page = 1;
                go_to(&navigate, &f);
            };
            view! {
                <th class=format!("whitespace-nowrap px-3 py-1.5 text-left text-xs font-semibold text-ui-muted {width}")>
                    <button type="button" class="inline-flex h-7 items-center gap-1 font-semibold" on:click=on_click>
                        {label}
                        <span class="w-2.5 text-[0.625rem] text-ui-accent-2">{arrow}</span>
                    </button>
                </th>
            }
        }
    };

    let cards = data
        .items
        .iter()
        .map(|item| {
            let rest: Vec<String> = [item.location.clone(), Some(item.frequency_label.clone())]
                .into_iter()
                .flatten()
                .filter(|s| !s.trim().is_empty())
                .collect();
            let rest = format!("· {}", rest.join(" · "));
            let type_chip = item
                .type_label
                .clone()
                .filter(|t| !t.trim().is_empty())
                .map(|t| view! { <span class=CHIP>{t}</span> });
            view! {
                <li class="flex items-center border-t border-ui-line-soft first:border-t-0">
                    <a href=format!("/equipment/{}", item.code) class="flex min-w-0 flex-1 items-center gap-2.5 px-3 py-2.5 no-underline">
                        {item.anh.as_ref().map(|a| view! { <img src=format!("/equipment/anh/{a}") alt="" loading="lazy" class="size-11 shrink-0 rounded-lg bg-ui-chip-soft object-cover" /> })}
                        <div class="flex min-w-0 flex-1 flex-col gap-[3px]">
                        <div class="flex min-w-0 items-baseline gap-2">
                            <span class="font-mono text-[0.8125rem] font-semibold text-ui-accent">{item.code.clone()}</span>
                            <span class="min-w-0 truncate text-[0.9375rem] font-semibold text-ui-ink">{item.name.clone()}</span>
                        </div>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <span class=CHIP>{item.group_name.clone()}</span>
                            {type_chip}
                            <span class="text-xs text-ui-muted">{rest}</span>
                        </div>
                        </div>
                    </a>
                    {can_update.then(|| {
                        let ma = item.code.clone();
                        view! { <button type="button" class=format!("{NUT_SUA} mr-3") aria-label=format!("Sửa thiết bị {ma}") on:click=move |_| on_sua.run(ma.clone())>"Sửa"</button> }
                    })}
                </li>
            }
        })
        .collect_view();

    let rows = data
        .items
        .into_iter()
        .map(|item| {
            // Bấm chỗ nào trên dòng cũng mở chi tiết; đang bôi chữ để chép thì không mở
            let mo = {
                let (navigate, dich) = (navigate.clone(), format!("/equipment/{}", item.code));
                move |e: leptos::ev::MouseEvent| {
                    if !e.default_prevented() && !dang_boi_chu() {
                        if e.ctrl_key() || e.meta_key() {
                            let _ = window().open_with_url_and_target(&dich, "_blank");
                        } else {
                            navigate(&dich, Default::default());
                        }
                    }
                }
            };
            let ma = item.code.clone();
            let anh = StoredValue::new(item.anh.clone().map(|a| (format!("/equipment/anh/{a}"), format!("{} · {}", item.code, item.name))));
            view! {
                <tr
                    class="cursor-pointer border-t border-ui-line-soft align-top"
                    on:click=mo
                    on:mouseenter=move |e| xem.vao(anh.get_value(), e.client_x(), e.client_y())
                    on:mousemove=move |e| xem.di(e.client_x(), e.client_y())
                    on:mouseleave=move |_| xem.ra()
                >
                    <td class="whitespace-nowrap px-3 py-[5px] font-mono text-xs leading-[1.35]">
                        <a href=format!("/equipment/{}", item.code) class="font-semibold text-ui-accent no-underline" on:click=|e| e.stop_propagation()>
                            {item.code.clone()}
                        </a>
                    </td>
                    <td class="px-3 py-[5px] leading-[1.35]">{item.name}</td>
                    <td class="px-3 py-[5px] leading-[1.35]"><span class=CHIP>{item.group_name}</span></td>
                    <td class="whitespace-nowrap px-3 py-[5px] leading-[1.35]">{item.type_label.unwrap_or_default()}</td>
                    <td class="px-3 py-[5px] leading-[1.35]">{item.location.unwrap_or_default()}</td>
                    <td class="px-3 py-[5px] font-mono text-xs leading-[1.35] text-ui-ink-3">{item.model_code.unwrap_or_default()}</td>
                    <td class="whitespace-nowrap px-3 py-[5px] leading-[1.35]">{item.frequency_label}</td>
                    {can_update.then(|| view! {
                        <td class="px-3 py-[3px] text-right">
                            <button
                                type="button"
                                class=NUT_SUA
                                aria-label=format!("Sửa thiết bị {ma}")
                                on:click=move |e| {
                                    e.stop_propagation();
                                    xem.ra();
                                    on_sua.run(ma.clone());
                                }
                            >"Sửa"</button>
                        </td>
                    })}
                </tr>
            }
        })
        .collect_view();

    let go_page = {
        let filter = filter.clone();
        let navigate = navigate.clone();
        move |target: i64| {
            let mut f = filter.clone();
            f.page = target.max(1);
            go_to(&navigate, &f);
        }
    };
    let go_prev = go_page.clone();
    let go_next = go_page;

    let at_first = page <= 1;
    let at_last = page >= total_pages;
    let page_button = |enabled: bool| {
        if enabled {
            "h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-3 font-semibold text-ui-accent md:h-9 md:px-3.5"
        } else {
            "h-10 rounded-lg border border-ui-line bg-ui-chip-soft px-3 text-[#8a9098] md:h-9 md:px-3.5"
        }
    };

    view! {
        <KhungXemNhanh xem />
        <div class="flex flex-col gap-2 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <p class="m-0 text-xs text-ui-muted md:px-5 md:pb-1.5 md:pt-3.5 md:text-sm md:text-ui-ink-3">
                <b class="text-ui-ink">{fmt_int(data.total)}</b>
                {format!(" thiết bị · {} thiết bị mỗi trang", data.page_size)}
            </p>
            <div class="hidden bang-cuon px-1.5 md:block">
                <table class="w-full min-w-[47.5rem] border-collapse text-[0.8125rem]">
                    <thead>
                        <tr>
                            {sort_header("ID", "code", "w-[8.75rem]")}
                            {sort_header("Tên thiết bị", "name", "w-[28%]")}
                            {sort_header("Nhóm", "group", "w-[14%]")}
                            {sort_header("Loại", "type", "w-[12%]")}
                            {sort_header("Vị trí", "location", "w-[13%]")}
                            <th class="w-[12%] whitespace-nowrap px-3 py-1.5 text-left text-xs font-semibold text-ui-muted">
                                "Mã tài sản"
                            </th>
                            {sort_header("Tần suất", "frequency", "w-[11%]")}
                            {can_update.then(|| view! { <th class="w-px"></th> })}
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            <ul class="m-0 list-none overflow-hidden rounded-xl border border-ui-line bg-ui-surface p-0 md:hidden" class:hidden=empty>
                {cards}
            </ul>
            // No rows: header row only, no page buttons (spec I4, Tuấn msg 20922)
            {(!empty)
                .then(|| {
                    view! {
                        <nav
                            class="flex items-center justify-between gap-2 text-[0.8125rem] text-ui-ink-3 md:justify-end md:border-t md:border-ui-line-soft md:px-5 md:py-3 md:text-sm"
                            aria-label="Phân trang"
                        >
                            <span class="md:mr-1">{format!("Trang {page} / {total_pages}")}</span>
                            <span class="flex gap-1.5 md:gap-2">
                                <button
                                    type="button"
                                    class=page_button(!at_first)
                                    disabled=at_first
                                    on:click=move |_| go_prev(page - 1)
                                >
                                    "Trước"
                                </button>
                                <button
                                    type="button"
                                    class=page_button(!at_last)
                                    disabled=at_last
                                    on:click=move |_| go_next(page + 1)
                                >
                                    "Sau"
                                </button>
                            </span>
                        </nav>
                    }
                })}
        </div>
    }
}
