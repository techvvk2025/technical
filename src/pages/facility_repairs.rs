//! Sửa chữa cơ sở: hàng đợi yêu cầu sửa thiết bị. Mở một dòng để xem thông số thiết bị và dòng thời gian xử lý;
//! "Nhận sửa" lưu người nhận và giờ nhận. Mọi thao tác ghi do máy chủ kiểm quyền (EDITOR trở lên, người nhận hoặc Admin).

use leptos::prelude::*;

use crate::api::equipment::MutationResult;
use crate::api::facility_repairs::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::modal::Modal;
use crate::components::page::PageHeader;
use crate::components::toast::Toasts;

const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";
const PRIMARY_BTN: &str = "h-9 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const GHOST_BTN: &str = "h-9 rounded-xl border border-white/10 px-4 text-sm text-slate-200 transition hover:bg-white/10 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const FIELD: &str = "w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 py-2.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

fn status_pill(status: &str) -> &'static str {
    match status {
        STATUS_OPEN => "inline-flex whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-1 text-xs text-rose-300",
        STATUS_IN_PROGRESS => "inline-flex whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs text-emerald-300",
        _ => "inline-flex whitespace-nowrap rounded-full bg-slate-400/15 px-2.5 py-1 text-xs text-slate-300",
    }
}

fn or_dash(s: Option<&str>) -> String {
    match s.map(str::trim) {
        Some(t) if !t.is_empty() => t.to_string(),
        _ => "—".to_string(),
    }
}

/// Hiện kết quả một thao tác: thông báo, và làm mới danh sách khi thành công.
fn finish(toasts: Toasts, result: Result<MutationResult, ServerFnError>, refresh: RwSignal<u32>) -> bool {
    match result {
        Ok(r) => {
            toasts.push(r.ok, r.message.clone());
            // Thất bại do người khác vừa nhận/xong: vẫn làm mới để thấy tình trạng mới nhất
            refresh.update(|n| *n += 1);
            r.ok
        }
        Err(_) => {
            toasts.push(false, NETWORK_ERROR);
            false
        }
    }
}

#[component]
pub fn FacilityRepairsPage() -> impl IntoView {
    let status = RwSignal::new(STATUS_OPEN.to_string());
    let group = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let applied = RwSignal::new(String::new());
    let page = RwSignal::new(1i64);
    let refresh = RwSignal::new(0u32);
    let expanded = RwSignal::new(None::<String>);
    let report_open = RwSignal::new(false);

    let groups = Resource::new(|| (), |_| facility_repair_groups());
    let rows = Resource::new(
        move || (status.get(), group.get(), applied.get(), page.get(), refresh.get()),
        |(status, group, search, page, _)| list_facility_repairs(RepairFilter { status, group, search, page, page_size: DEFAULT_PAGE_SIZE }),
    );

    let chip = move |key: &'static str, label: &'static str, count: Option<i64>| {
        let text = match count {
            Some(n) => format!("{label} ({n})"),
            None => label.to_string(),
        };
        view! {
            <button
                type="button"
                class=move || if status.get() == key {
                    "rounded-full bg-cyan-400 px-4 py-1.5 text-xs font-semibold text-slate-950"
                } else {
                    "rounded-full bg-white/5 px-4 py-1.5 text-xs text-slate-300 transition hover:bg-white/10"
                }
                on:click=move |_| {
                    status.set(key.to_string());
                    page.set(1);
                    expanded.set(None);
                }
            >
                {text}
            </button>
        }
    };

    view! {
        <PageHeader title="Sửa chữa cơ sở" description="Hàng đợi yêu cầu sửa thiết bị: nhận sửa, ghi chú và hoàn tất">
            <Transition fallback=|| ()>
                {move || rows.get().and_then(|r| r.ok()).filter(|r| r.me_can_edit).map(|_| view! {
                    <button type="button" class=PRIMARY_BTN on:click=move |_| report_open.set(true)>"+ Báo hỏng"</button>
                })}
            </Transition>
        </PageHeader>

        <form
            class="mb-3 flex flex-wrap items-center gap-2"
            on:submit=move |ev| {
                ev.prevent_default();
                applied.set(search.get_untracked());
                page.set(1);
                expanded.set(None);
            }
        >
            <input
                type="search"
                placeholder="Tìm tên, mã thiết bị, vị trí, mô tả..."
                class="h-10 min-w-0 flex-1 rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 sm:max-w-sm"
                prop:value=move || search.get()
                on:input=move |ev| search.set(event_target_value(&ev))
            />
            <button type="submit" class="h-10 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300">"Tìm"</button>
            <Transition fallback=|| ()>
                {move || groups.get().and_then(|r| r.ok()).map(|list| view! {
                    <select
                        class="h-10 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none"
                        on:change=move |ev| {
                            group.set(event_target_value(&ev));
                            page.set(1);
                            expanded.set(None);
                        }
                    >
                        <option class="bg-slate-900" value="">"Mọi nhóm thiết bị"</option>
                        {list.into_iter().map(|g| view! { <option class="bg-slate-900" value=g.clone()>{g.clone()}</option> }).collect_view()}
                    </select>
                })}
            </Transition>
        </form>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || rows.get().map(|result| match result {
                Err(e) => view! { <ErrorNotice title="Không tải được hàng đợi sửa chữa." message=e.to_string() /> }.into_any(),
                Ok(data) => {
                    let c = data.counts.clone();
                    let chips = view! {
                        <div class="mb-3 flex flex-wrap gap-2">
                            {chip(STATUS_OPEN, "Đang hỏng", Some(c.open))}
                            {chip(STATUS_IN_PROGRESS, "Đang sửa", Some(c.in_progress))}
                            {chip(FILTER_DONE_TODAY, "Đã xong hôm nay", Some(c.done_today))}
                        </div>
                    };
                    let (me_id, is_admin, can_edit) = (data.me_id.clone(), data.me_is_admin, data.me_can_edit);
                    let total = data.total;
                    let pages = data.total_pages();
                    let current = data.page;
                    let body = if data.items.is_empty() {
                        view! {
                            <p class="rounded-2xl border border-dashed border-white/10 p-6 text-sm text-slate-400">
                                {if status.get_untracked() == STATUS_OPEN { "Không có thiết bị nào đang chờ sửa." } else { "Không có yêu cầu nào trong mục này." }}
                            </p>
                        }
                        .into_any()
                    } else {
                        data.items
                            .into_iter()
                            .map(|item| view! { <RepairRow item=item me_id=me_id.clone() is_admin=is_admin can_edit=can_edit expanded=expanded refresh=refresh /> })
                            .collect_view()
                            .into_any()
                    };
                    view! {
                        {chips}
                        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">{body}</div>
                        <div class="mt-3 flex items-center justify-between text-xs text-slate-400">
                            <span>{format!("{total} yêu cầu · trang {current}/{pages}")}</span>
                            <span class="flex gap-2">
                                <button type="button" class=GHOST_BTN disabled=(current <= 1) on:click=move |_| { page.set(current - 1); expanded.set(None); }>"Trước"</button>
                                <button type="button" class=GHOST_BTN disabled=(current >= pages) on:click=move |_| { page.set(current + 1); expanded.set(None); }>"Sau"</button>
                            </span>
                        </div>
                    }
                    .into_any()
                }
            })}
        </Transition>

        {move || report_open.get().then(|| view! {
            <ReportModal
                on_close=Callback::new(move |_| report_open.set(false))
                on_done=Callback::new(move |_| { report_open.set(false); refresh.update(|n| *n += 1); })
            />
        })}
    }
}

#[component]
fn RepairRow(item: RepairItem, me_id: String, is_admin: bool, can_edit: bool, expanded: RwSignal<Option<String>>, refresh: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let id = item.id.clone();
    let is_open = {
        let id = id.clone();
        Memo::new(move |_| expanded.get().as_deref() == Some(id.as_str()))
    };
    let mine = item.claimed_by_id.as_deref() == Some(me_id.as_str());
    let can_act = can_edit && (mine || is_admin);
    let stopped = item.severity == SEVERITY_STOPPED;

    let claim_id = id.clone();
    let claim = move |ev: leptos::ev::MouseEvent| {
        ev.stop_propagation();
        busy.set(true);
        let id = claim_id.clone();
        leptos::task::spawn_local(async move {
            finish(toasts, claim_facility_repair(id).await, refresh);
            busy.set(false);
        });
    };
    let toggle_id = id.clone();
    let toggle = move |_| {
        let id = toggle_id.clone();
        expanded.update(|cur| *cur = if cur.as_deref() == Some(id.as_str()) { None } else { Some(id) });
    };

    let status_cell = match item.status.as_str() {
        STATUS_IN_PROGRESS => {
            let who = if mine { "Bạn".to_string() } else { or_dash(item.claimed_by_name.as_deref()) };
            view! {
                <span class=status_pill(STATUS_IN_PROGRESS)>"Đang sửa"</span>
                <span class="text-xs text-slate-400">{format!("{who} nhận {}", or_dash(item.claimed_at.as_deref()))}</span>
            }
            .into_any()
        }
        other => view! { <span class=status_pill(other)>{status_label(other)}</span> }.into_any(),
    };
    let action = (item.status == STATUS_OPEN && can_edit).then(|| {
        view! { <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=claim>{move || if busy.get() { "Đang lưu..." } else { "Nhận sửa" }}</button> }
    });

    let detail_item = item.clone();
    view! {
        <div class="border-t border-white/5 first:border-t-0">
            <div
                class="flex cursor-pointer flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3 transition hover:bg-white/[0.03]"
                role="button"
                tabindex="0"
                on:click=toggle
            >
                <div class="min-w-0 flex-1 basis-64">
                    <p class="truncate text-sm font-medium text-white">{format!("{} · {}", item.name, item.code)}</p>
                    <p class="truncate text-xs text-slate-400">{format!("{} · báo {} bởi {}", or_dash(item.location.as_deref()), item.reported_at, item.reported_by_name)}</p>
                    <p class="mt-0.5 line-clamp-2 text-xs text-slate-300">{item.description.clone()}</p>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <span class="inline-flex whitespace-nowrap rounded-full bg-white/5 px-2.5 py-1 text-xs text-slate-300">{item.group_name.clone()}</span>
                    {stopped.then(|| view! { <span class="inline-flex whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-1 text-xs text-rose-300">"Ngưng hoạt động"</span> })}
                </div>
                <div class="flex flex-col items-start gap-1">{status_cell}</div>
                <div class="flex items-center gap-2">
                    {action}
                    <span class="text-xs text-slate-500" aria-hidden="true">{move || if is_open.get() { "▲" } else { "▼" }}</span>
                </div>
            </div>
            {move || is_open.get().then(|| view! { <RepairDetailPanel item=detail_item.clone() can_edit=can_edit can_act=can_act refresh=refresh /> })}
        </div>
    }
}

#[component]
fn RepairDetailPanel(item: RepairItem, can_edit: bool, can_act: bool, refresh: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let text = RwSignal::new(String::new());
    let id = item.id.clone();
    let detail_id = id.clone();
    let detail = Resource::new(move || (detail_id.clone(), refresh.get()), |(id, _)| facility_repair_detail(id));
    let status = item.status.clone();
    // Ghi chú: đang chờ thì EDITOR nào cũng ghi; đang sửa thì người nhận hoặc Admin; đã xong thì không ghi
    let can_note = can_edit && ((status == STATUS_OPEN) || (status == STATUS_IN_PROGRESS && can_act));

    let run = move |kind: &'static str| {
        let id = id.clone();
        let t = text.get_untracked();
        busy.set(true);
        leptos::task::spawn_local(async move {
            let result = match kind {
                "note" => note_facility_repair(id, t).await,
                "done" => complete_facility_repair(id, t).await,
                _ => release_facility_repair(id, t).await,
            };
            if finish(toasts, result, refresh) {
                text.set(String::new());
            }
            busy.set(false);
        });
    };
    let run_note = run.clone();
    let run_done = run.clone();
    let run_release = run;

    view! {
        <div class="border-t border-white/5 bg-white/[0.02] px-4 py-4">
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || detail.get().map(|r| match r {
                    Err(e) => view! { <p class=ERROR_CLASS role="alert">{e.to_string()}</p> }.into_any(),
                    Ok(None) => view! { <p class="text-sm text-slate-400">"Không tìm thấy yêu cầu này."</p> }.into_any(),
                    Ok(Some(d)) => {
                        let cell = |label: &'static str, value: String| view! {
                            <div>
                                <p class="text-[11px] uppercase tracking-wide text-slate-500">{label}</p>
                                <p class="text-sm text-slate-100">{value}</p>
                            </div>
                        };
                        let events = d.events.iter().map(|e| view! {
                            <li class="text-xs text-slate-300">
                                <span class="text-slate-500">{e.at.clone()}</span>
                                " · " <span class="font-medium text-slate-100">{e.user_name.clone()}</span>
                                " · " {event_label(&e.kind)}
                                {e.note.clone().map(|n| format!(": {n}"))}
                            </li>
                        }).collect_view();
                        view! {
                            <p class="mb-2 text-xs font-semibold text-slate-300">"Thông số thiết bị"</p>
                            <div class="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-3 lg:grid-cols-4">
                                {cell("Mã", d.code.clone())}
                                {cell("Mã thiết bị (sheet)", or_dash(d.device_code.as_deref()))}
                                {cell("Model", or_dash(d.model_code.as_deref()))}
                                {cell("Nhóm", d.group_name.clone())}
                                {cell("Loại", or_dash(d.type_label.as_deref()))}
                                {cell("Vị trí", or_dash(d.location.as_deref()))}
                                {cell("Chu kỳ bảo trì", d.frequency_label.clone())}
                                {cell("Bảo trì gần nhất", or_dash(d.last_maintenance.as_deref()))}
                                {cell("Lần sửa gần đây", or_dash(d.last_repair.as_deref()))}
                            </div>
                            {d.resolution.clone().map(|r| view! { <p class="mt-3 text-sm text-slate-200"><span class="text-slate-500">"Cách xử lý: "</span>{r}</p> })}
                            <p class="mb-1 mt-4 text-xs font-semibold text-slate-300">"Lịch sử yêu cầu này"</p>
                            <ul class="space-y-1">{events}</ul>
                        }
                        .into_any()
                    }
                })}
            </Transition>
            {can_note.then(|| view! {
                <div class="mt-4 space-y-2">
                    <textarea
                        rows="2"
                        maxlength="1000"
                        class=FIELD
                        placeholder="Ghi chú xử lý (cũng dùng làm cách xử lý khi hoàn tất)"
                        prop:value=move || text.get()
                        on:input=move |ev| text.set(event_target_value(&ev))
                    ></textarea>
                    <div class="flex flex-wrap gap-2">
                        <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| run_note("note")>"Ghi chú xử lý"</button>
                        {(status == STATUS_IN_PROGRESS && can_act).then(|| view! {
                            <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| run_done("done")>"Hoàn tất sửa"</button>
                            <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| run_release("release")>"Trả lại hàng đợi"</button>
                        })}
                    </div>
                </div>
            })}
            {(status == STATUS_IN_PROGRESS && can_edit && !can_act).then(|| view! {
                <p class="mt-3 text-xs text-slate-500">"Chỉ người đã nhận sửa hoặc Admin mới ghi chú, hoàn tất hoặc trả lại được."</p>
            })}
        </div>
    }
}

#[component]
fn ReportModal(on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let query = RwSignal::new(String::new());
    let chosen = RwSignal::new(None::<DeviceHit>);
    let description = RwSignal::new(String::new());
    let severity = RwSignal::new(SEVERITY_USABLE.to_string());
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    let hits = Resource::new(move || query.get(), |q| async move {
        if q.trim().chars().count() < 2 { Ok(Vec::new()) } else { search_repair_devices(q).await }
    });

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        let Some(device) = chosen.get_untracked() else {
            error.set(Some("Chọn thiết bị cần báo hỏng.".to_string()));
            return;
        };
        busy.set(true);
        let (desc, sev) = (description.get_untracked(), severity.get_untracked());
        leptos::task::spawn_local(async move {
            match report_facility_repair(device.id, desc, sev).await {
                Ok(r) if r.ok => {
                    toasts.push(true, r.message);
                    on_done.run(());
                }
                Ok(r) => error.set(Some(r.message)),
                Err(_) => error.set(Some(NETWORK_ERROR.to_string())),
            }
            busy.set(false);
        });
    };

    let sev_chip = move |key: &'static str| {
        view! {
            <button
                type="button"
                class=move || if severity.get() == key {
                    "rounded-full bg-cyan-400 px-4 py-1.5 text-xs font-semibold text-slate-950"
                } else {
                    "rounded-full bg-white/5 px-4 py-1.5 text-xs text-slate-300 hover:bg-white/10"
                }
                on:click=move |_| severity.set(key.to_string())
            >
                {severity_label(key)}
            </button>
        }
    };

    view! {
        <Modal title="Báo hỏng thiết bị" on_close=on_close>
            <form class="space-y-4" on:submit=submit>
                <div>
                    <label class="mb-1.5 block text-xs font-medium text-slate-300" for="repair_device">"Thiết bị"</label>
                    {move || match chosen.get() {
                        Some(d) => view! {
                            <div class="flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-slate-900/70 px-3.5 py-2.5">
                                <span class="min-w-0 text-sm text-white">
                                    {format!("{} · {}", d.name, d.code)}
                                    <span class="block text-xs text-slate-400">{format!("{} · {}", d.group_name, or_dash(d.location.as_deref()))}</span>
                                </span>
                                <button type="button" class="text-xs text-cyan-300 hover:text-cyan-200" on:click=move |_| chosen.set(None)>"Đổi"</button>
                            </div>
                        }.into_any(),
                        None => view! {
                            <input
                                id="repair_device"
                                type="search"
                                autocomplete="off"
                                placeholder="Gõ tên hoặc mã, ví dụ MX-002"
                                class=FIELD
                                prop:value=move || query.get()
                                on:input=move |ev| query.set(event_target_value(&ev))
                            />
                            <Transition fallback=|| ()>
                                {move || hits.get().map(|r| match r {
                                    Ok(list) if list.is_empty() && query.get().trim().chars().count() >= 2 => view! { <p class="mt-2 text-xs text-slate-400">"Không tìm thấy thiết bị phù hợp."</p> }.into_any(),
                                    Ok(list) => view! {
                                        <ul class="mt-2 max-h-48 space-y-1 overflow-y-auto">
                                            {list.into_iter().map(|d| {
                                                let pick = d.clone();
                                                view! {
                                                    <li>
                                                        <button type="button" class="w-full rounded-lg px-3 py-2 text-left text-sm text-slate-100 hover:bg-white/10" on:click=move |_| chosen.set(Some(pick.clone()))>
                                                            {format!("{} · {}", d.name, d.code)}
                                                            <span class="block text-xs text-slate-400">{format!("{} · {}", d.group_name, or_dash(d.location.as_deref()))}</span>
                                                        </button>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    }.into_any(),
                                    Err(_) => view! { <p class="mt-2 text-xs text-rose-300">"Không tìm được thiết bị."</p> }.into_any(),
                                })}
                            </Transition>
                        }.into_any(),
                    }}
                </div>
                <div>
                    <label class="mb-1.5 block text-xs font-medium text-slate-300" for="repair_description">"Mô tả sự cố"</label>
                    <textarea
                        id="repair_description"
                        rows="3"
                        maxlength="1000"
                        class=FIELD
                        placeholder="Máy không quay, có tiếng kêu lạ"
                        prop:value=move || description.get()
                        on:input=move |ev| description.set(event_target_value(&ev))
                    ></textarea>
                </div>
                <div>
                    <p class="mb-1.5 text-xs font-medium text-slate-300">"Mức độ"</p>
                    <div class="flex flex-wrap gap-2">{sev_chip(SEVERITY_USABLE)}{sev_chip(SEVERITY_STOPPED)}</div>
                </div>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <div class="flex justify-end gap-2 pt-1">
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=PRIMARY_BTN disabled=move || busy.get()>{move || if busy.get() { "Đang gửi..." } else { "Gửi báo hỏng" }}</button>
                </div>
            </form>
        </Modal>
    }
}
