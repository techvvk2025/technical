//! Trang `/sua-chua`: danh sách yêu cầu theo trạng thái, form báo sửa (kèm ảnh), cửa sổ chi tiết và ghi kết quả.
//! Mọi cửa sổ nằm giữa màn hình (dùng `Modal`); giao diện tự co theo điện thoại. Quyền do máy chủ quyết định (`allowed`).

use std::future::Future;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;

use super::api::*;
use super::logic;
use super::photo::{self, Picked};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::modal::Modal;
use crate::components::page::PageHeader;
use crate::components::toast::Toasts;

const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

/// Thông báo đúng với loại lỗi: máy chủ đã trả lời (có lý do) khác với không tới được máy chủ.
fn fail_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) if !m.trim().is_empty() => m.clone(),
        ServerFnError::Request(_) => NETWORK_ERROR.to_string(),
        other => format!("Máy chủ trả về phản hồi không đọc được ({other}). Tải lại trang rồi thử lại; nếu vẫn lỗi hãy báo quản trị."),
    }
}
const PRIMARY_BTN: &str = "h-9 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const GHOST_BTN: &str = "h-9 rounded-xl border border-white/10 px-4 text-sm text-slate-200 transition hover:bg-white/10 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const DANGER_BTN: &str = "h-9 rounded-xl border border-rose-400/40 px-4 text-sm text-rose-200 transition hover:bg-rose-400/10 disabled:cursor-not-allowed disabled:opacity-60";
const FIELD: &str = "w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 py-2.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";
const READONLY: &str = "rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-sm text-slate-300";
const FOOTER: &str = "sticky -bottom-6 -mx-6 -mb-6 flex flex-wrap items-center justify-end gap-2 border-t border-white/10 bg-slate-900 px-6 py-3";
const LABEL: &str = "mb-1 block text-xs font-medium text-slate-400";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

fn priority_pill(p: &str) -> &'static str {
    match p {
        "URGENT" => "inline-flex whitespace-nowrap rounded-full bg-rose-400/20 px-2.5 py-0.5 text-xs font-semibold text-rose-200",
        "MONTHLY" => "inline-flex whitespace-nowrap rounded-full bg-blue-400/15 px-2.5 py-0.5 text-xs text-blue-300",
        _ => "inline-flex whitespace-nowrap rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs text-amber-200",
    }
}

fn status_pill(status: &str, confirm: Option<&str>) -> &'static str {
    match (status, confirm) {
        ("OPEN", Some("NEED_INFO")) => "inline-flex whitespace-nowrap rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs text-amber-200",
        ("OPEN", _) => "inline-flex whitespace-nowrap rounded-full bg-rose-400/15 px-2.5 py-0.5 text-xs text-rose-300",
        ("IN_PROGRESS", _) => "inline-flex whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-0.5 text-xs text-emerald-300",
        ("WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP", _) => "inline-flex whitespace-nowrap rounded-full bg-violet-400/15 px-2.5 py-0.5 text-xs text-violet-300",
        _ => "inline-flex whitespace-nowrap rounded-full bg-slate-400/15 px-2.5 py-0.5 text-xs text-slate-300",
    }
}

fn age_border(level: u8) -> &'static str {
    match level {
        2 => "border-l-4 border-l-rose-400",
        1 => "border-l-4 border-l-amber-400",
        _ => "",
    }
}

fn dash(s: &str) -> String {
    if s.trim().is_empty() { "—".to_string() } else { s.to_string() }
}

/// Chạy một thao tác máy chủ, hiện thông báo và làm mới. Trả về true khi thành công (qua `on_ok`).
fn run_action<F>(toasts: Toasts, busy: RwSignal<bool>, fut: F, on_ok: Callback<()>)
where
    F: Future<Output = Result<Outcome, ServerFnError>> + 'static,
{
    busy.set(true);
    spawn_local(async move {
        match fut.await {
            Ok(o) => {
                toasts.push(o.ok, o.message.clone());
                // Thất bại do người khác vừa nhận/xong: vẫn làm mới để thấy tình trạng mới nhất
                on_ok.run(());
            }
            Err(e) => toasts.push(false, fail_text(&e)),
        }
        busy.set(false);
    });
}

#[component]
pub fn SuaChuaPage() -> impl IntoView {
    let query = use_query_map();
    let tab = RwSignal::new(TAB_OPEN.to_string());
    let category = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let applied = RwSignal::new(String::new());
    let page = RwSignal::new(1i64);
    let refresh = RwSignal::new(0u32);
    let detail = RwSignal::new(None::<String>);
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
        report.set(Some(Some(pre)));
    }

    let options = Resource::new(|| (), |_| suachua_options());
    let rows = Resource::new(
        move || (tab.get(), category.get(), history_of.get(), applied.get(), page.get(), refresh.get()),
        |(tab, category_id, equipment_id, search, page, _)| suachua_list(RepairFilter { tab, category_id, equipment_id, search, page, page_size: logic::DEFAULT_PAGE_SIZE }),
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
        <PageHeader title="Sửa chữa" description="Báo sửa thiết bị và cơ sở vật chất, kỹ thuật xác nhận, nhận sửa và ghi kết quả">
            <button type="button" class=PRIMARY_BTN on:click=move |_| report.set(Some(None))>"+ Báo sửa"</button>
        </PageHeader>

        {move || (!history_of.get().is_empty()).then(|| view! {
            <div class="mb-3 flex flex-wrap items-center gap-3 rounded-xl border border-cyan-400/30 bg-cyan-400/10 px-3.5 py-2.5 text-sm text-cyan-100">
                <span>"Lịch sử sửa chữa của một thiết bị (mọi trạng thái)."</span>
                <button type="button" class="text-cyan-300 underline" on:click=move |_| { history_of.set(String::new()); tab.set(TAB_OPEN.to_string()); page.set(1); }>"Xem tất cả yêu cầu"</button>
            </div>
        })}

        <form
            class="mb-3 flex flex-wrap items-center gap-2"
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
        </form>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || rows.get().map(|result| match result {
                Err(e) => view! { <ErrorNotice title="Không tải được danh sách sửa chữa." message=e.to_string() /> }.into_any(),
                Ok(data) => {
                    let c = data.counts.clone();
                    let chips = view! {
                        <div class="mb-3 flex flex-wrap gap-2">
                            {chip(TAB_OPEN, "Chờ xử lý", Some(c.open))}
                            {chip(TAB_IN_PROGRESS, "Đang sửa", Some(c.in_progress))}
                            {chip(TAB_WAITING, "Đang chờ", Some(c.waiting))}
                            {chip(TAB_CLOSED, "Đã đóng", Some(c.closed))}
                            {move || (tab.get() == "ALL").then(|| chip("ALL", "Tất cả", None))}
                        </div>
                    };
                    let pages = data.total_pages();
                    let current = data.page;
                    let total = data.total;
                    let me = data.me.clone();
                    let list = if data.items.is_empty() {
                        view! { <p class="rounded-2xl border border-white/10 bg-slate-900/60 p-8 text-center text-sm text-slate-400">"Không có yêu cầu nào ở mục này."</p> }.into_any()
                    } else {
                        view! {
                            <div class="space-y-2.5">
                                {data.items.into_iter().map(|it| view! { <RepairRow item=it me=me.clone() detail=detail busy=busy changed=changed toasts=toasts /> }).collect_view()}
                            </div>
                        }.into_any()
                    };
                    view! {
                        {chips}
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

        {move || detail.get().map(|id| view! {
            <DetailModal id=id on_close=Callback::new(move |_| detail.set(None)) on_changed=changed />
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

#[component]
fn RepairRow(item: RepairItem, me: Me, detail: RwSignal<Option<String>>, busy: RwSignal<bool>, changed: Callback<()>, toasts: Toasts) -> impl IntoView {
    let id = item.id.clone();
    let id2 = item.id.clone();
    let can_claim = me.can_handle && item.status == "OPEN" && item.confirm_status.as_deref() != Some("NEED_INFO");
    let status_text = logic::status_label(&item.status, item.confirm_status.as_deref());
    let by = match (&item.claimer, item.status.as_str()) {
        (Some(c), "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP") => Some(format!("Nhận sửa: {c}{}", item.claimed_at.as_ref().map(|t| format!(" · {t}")).unwrap_or_default())),
        _ => None,
    };
    let when = match &item.closed_at {
        Some(t) => format!("Đóng {t}"),
        None => format!("Báo {}", item.reported_at),
    };
    view! {
        <div class=format!("rounded-2xl border border-white/10 bg-slate-900/60 p-3.5 sm:p-4 {}", age_border(item.age_level))>
            <div class="flex flex-wrap items-start justify-between gap-3">
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class=priority_pill(&item.priority)>{logic::priority_label(&item.priority)}</span>
                        <span class="font-mono text-xs text-slate-400">{item.code.clone()}</span>
                        <span class=status_pill(&item.status, item.confirm_status.as_deref())>{status_text}</span>
                        {(!item.category.is_empty()).then(|| view! { <span class="text-xs text-slate-500">{item.category.clone()}</span> })}
                    </div>
                    <button type="button" class="mt-1.5 block max-w-full truncate text-left text-base font-medium text-white hover:text-cyan-300" on:click=move |_| detail.set(Some(id.clone()))>
                        {item.target.clone()}
                        {item.equipment_code.clone().map(|c| view! { <span class="ml-2 font-mono text-xs text-slate-400">{c}</span> })}
                    </button>
                    {(!item.location.is_empty()).then(|| view! { <p class="text-sm text-slate-300">"📍 " {item.location.clone()}</p> })}
                    <p class="mt-1 line-clamp-2 text-sm text-slate-400">{item.description.clone()}</p>
                    <p class="mt-1.5 text-xs text-slate-500">
                        {dash(&item.department)} " · " {dash(&item.requester)} " · " {when} " · " {format!("{} {}", item.quantity, item.unit)}
                        {(item.photos > 0).then(|| format!(" · 📷 {}", item.photos))}
                    </p>
                    {by.map(|b| view! { <p class="text-xs text-emerald-300/80">{b}</p> })}
                </div>
                <div class="flex shrink-0 flex-wrap gap-2">
                    {can_claim.then(|| view! {
                        <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| run_action(toasts, busy, suachua_claim(id2.clone()), changed)>"Nhận sửa"</button>
                    })}
                    <button type="button" class=GHOST_BTN on:click={ let id = item.id.clone(); move |_| detail.set(Some(id.clone())) }>"Chi tiết"</button>
                </div>
            </div>
        </div>
    }
}

// ================================================================ Chọn ảnh

#[component]
fn PhotoPicker(picks: RwSignal<Vec<Picked>, LocalStorage>, max: usize, #[prop(into)] label: String) -> impl IntoView {
    let note = RwSignal::new(String::new());
    view! {
        <div>
            <span class=LABEL>{label}</span>
            <div class="flex flex-wrap items-center gap-2">
                {move || picks.get().into_iter().enumerate().map(|(i, p)| view! {
                    <div class="relative">
                        <img src=p.preview.clone() alt=p.name.clone() class="size-16 rounded-lg border border-white/10 object-cover" />
                        <button type="button" aria-label="Bỏ ảnh" class="absolute -right-1.5 -top-1.5 size-5 rounded-full bg-slate-700 text-xs text-white hover:bg-rose-500" on:click=move |_| picks.update(|v| { if i < v.len() { v.remove(i); } })>"×"</button>
                    </div>
                }).collect_view()}
                {move || (picks.get().len() < max).then(|| view! {
                    <label class="flex size-16 cursor-pointer flex-col items-center justify-center rounded-lg border border-dashed border-white/20 text-xs text-slate-400 transition hover:border-cyan-400 hover:text-cyan-300">
                        <span class="text-lg">"📷"</span>
                        <span>"Thêm"</span>
                        <input
                            type="file"
                            accept="image/*"
                            multiple
                            class="hidden"
                            on:change=move |ev| {
                                let room = max.saturating_sub(picks.get_untracked().len());
                                note.set(String::new());
                                spawn_local(async move {
                                    match photo::pick_from_event(ev, room).await {
                                        Ok(list) => { let _ = picks.try_update(|v| v.extend(list)); }
                                        Err(m) => { let _ = note.try_set(m); }
                                    }
                                });
                            }
                        />
                    </label>
                })}
            </div>
            {move || { let n = note.get(); (!n.is_empty()).then(|| view! { <p class="mt-1 text-xs text-rose-300">{n}</p> }) }}
            <p class="mt-1 text-xs text-slate-500">{format!("Tối đa {max} ảnh. Ảnh được thu nhỏ trước khi gửi.")}</p>
        </div>
    }
}

// ================================================================ Báo sửa

#[component]
fn ReportModal(options: Options, prefill: Option<String>, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let category = RwSignal::new(String::new());
    let device = RwSignal::new(None::<DeviceHit>);
    let dev_query = RwSignal::new(String::new());
    let target = RwSignal::new(String::new());
    let area = RwSignal::new(String::new());
    let detail = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let quantity = RwSignal::new("1".to_string());
    let unit = RwSignal::new(options.units.first().cloned().unwrap_or_else(|| "cái".to_string()));
    let priority = RwSignal::new("WEEKLY".to_string());
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let progress = RwSignal::new(String::new());

    // Thiết bị chọn sẵn (từ danh sách thiết bị)
    if let Some(id) = prefill {
        spawn_local(async move {
            if let Ok(hits) = suachua_search_devices(id).await {
                if let Some(h) = hits.into_iter().next() {
                    let _ = device.try_set(Some(h));
                }
            }
        });
    }
    let hits = Resource::new(move || dev_query.get(), |q| async move { if q.trim().chars().count() < 2 { Ok(Vec::new()) } else { suachua_search_devices(q).await } });

    let cats = StoredValue::new(options.categories.clone());
    let requires = move || cats.with_value(|c| c.iter().find(|x| x.id == category.get()).map(|x| x.requires_location).unwrap_or(false));
    let areas = options.areas.clone();
    let units = options.units.clone();
    let my_dept = if options.my_department.is_empty() { "(chưa phân bộ phận)".to_string() } else { options.my_department.clone() };
    let my_name = options.my_name.clone();

    let submit = move |_| {
        error.set(String::new());
        if category.get_untracked().is_empty() {
            error.set("Chọn hạng mục sửa chữa.".to_string());
            return;
        }
        let dev = device.get_untracked();
        let qty: i64 = quantity.get_untracked().trim().parse().unwrap_or(0);
        let check = logic::ReportInput {
            category_requires_location: requires(),
            has_equipment: dev.is_some(),
            target: &target.get_untracked(),
            area: &area.get_untracked(),
            detail: &detail.get_untracked(),
            description: &description.get_untracked(),
            quantity: qty,
            priority: &priority.get_untracked(),
        };
        if let Err(m) = logic::validate_report(&check) {
            error.set(m);
            return;
        }
        let input = ReportInput {
            category_id: category.get_untracked(),
            equipment_id: dev.map(|d| d.id).unwrap_or_default(),
            target: target.get_untracked(),
            area: area.get_untracked(),
            detail: detail.get_untracked(),
            description: description.get_untracked(),
            quantity: qty,
            unit: unit.get_untracked(),
            priority: priority.get_untracked(),
        };
        busy.set(true);
        spawn_local(async move {
            match suachua_report(input).await {
                Ok(o) if o.ok => {
                    let list = picks.get_untracked();
                    let mut failed = 0;
                    if !list.is_empty() {
                        let _ = progress.try_set(format!("Đang gửi {} ảnh…", list.len()));
                        failed = photo::upload_all(&o.code, "REQUEST", &list).await.0;
                    }
                    if failed == 0 {
                        toasts.push(true, o.message);
                    } else {
                        toasts.push(false, format!("{} Nhưng {failed} ảnh chưa gửi được: mở yêu cầu và bấm “Thêm ảnh”.", o.message));
                    }
                    // Thành công: hộp thoại sắp đóng nên không đụng tới tín hiệu của nó nữa
                    on_done.run(());
                    return;
                }
                Ok(o) => { let _ = error.try_set(o.message); }
                Err(e) => { let _ = error.try_set(fail_text(&e)); }
            }
            let _ = busy.try_set(false);
            let _ = progress.try_set(String::new());
        });
    };

    view! {
        <Modal title="Báo sửa chữa" on_close=on_close wide=true>
            <div class="space-y-4">
                <div class="grid gap-3 sm:grid-cols-2">
                    <div>
                        <span class=LABEL>"Bộ phận yêu cầu"</span>
                        <p class=READONLY>{my_dept}</p>
                    </div>
                    <div>
                        <span class=LABEL>"Người yêu cầu"</span>
                        <p class=READONLY>{my_name}</p>
                    </div>
                </div>

                <div>
                    <label class=LABEL>"Hạng mục sửa chữa *"</label>
                    <select class=FIELD on:change=move |ev| category.set(event_target_value(&ev))>
                        <option class="bg-slate-900" value="">"Chọn hạng mục…"</option>
                        {options.categories.iter().map(|c| view! { <option class="bg-slate-900" value=c.id.clone()>{c.name.clone()}</option> }).collect_view()}
                    </select>
                </div>

                <div>
                    <label class=LABEL>"Thiết bị trong danh sách (không bắt buộc; bàn, cửa... thì bỏ qua)"</label>
                    {move || match device.get() {
                        Some(d) => view! {
                            <div class="flex items-center justify-between gap-3 rounded-xl border border-cyan-400/30 bg-cyan-400/10 px-3.5 py-2.5 text-sm text-cyan-100">
                                <span class="min-w-0 truncate"><b>{d.code.clone()}</b>" · "{d.name.clone()}{d.location.clone().map(|l| format!(" · {l}"))}</span>
                                <button type="button" class="shrink-0 text-xs text-cyan-300 underline" on:click=move |_| device.set(None)>"Bỏ chọn"</button>
                            </div>
                        }.into_any(),
                        None => view! {
                            <div class="relative">
                                <input class=FIELD placeholder="Gõ tên hoặc mã thiết bị…" prop:value=move || dev_query.get() on:input=move |ev| dev_query.set(event_target_value(&ev)) />
                                <Suspense fallback=|| ()>
                                    {move || hits.get().and_then(|r| r.ok()).filter(|h| !h.is_empty()).map(|list| view! {
                                        <ul class="mt-1 max-h-52 overflow-y-auto rounded-xl border border-white/10 bg-slate-950/90">
                                            {list.into_iter().map(|h| {
                                                let blocked = h.active_code.clone().map(|c| format!("Đang có yêu cầu {c}")).or(h.out_of_service.then(|| "Ngưng sử dụng".to_string()));
                                                let hh = h.clone();
                                                let is_blocked = blocked.is_some();
                                                view! {
                                                    <li>
                                                        <button type="button" disabled=is_blocked class="flex w-full flex-wrap items-center justify-between gap-2 px-3.5 py-2 text-left text-sm text-slate-200 hover:bg-white/10 disabled:cursor-not-allowed disabled:opacity-50"
                                                            on:click=move |_| { device.set(Some(hh.clone())); dev_query.set(String::new()); }>
                                                            <span><b>{h.code.clone()}</b>" · "{h.name.clone()}{h.location.clone().map(|l| format!(" · {l}"))}</span>
                                                            {blocked.map(|b| view! { <span class="text-xs text-amber-300">{b}</span> })}
                                                        </button>
                                                    </li>
                                                }
                                            }).collect_view()}
                                        </ul>
                                    })}
                                </Suspense>
                            </div>
                        }.into_any(),
                    }}
                </div>

                <div class="grid gap-3 sm:grid-cols-2">
                    <div class="sm:col-span-2">
                        <label class=LABEL>{move || if device.get().is_some() { "Đối tượng cần sửa (bỏ trống = lấy tên thiết bị)" } else { "Đối tượng cần sửa * (ví dụ: Cửa, Bàn, Đèn)" }}</label>
                        <input class=FIELD maxlength="120" prop:value=move || target.get() on:input=move |ev| target.set(event_target_value(&ev)) />
                    </div>
                    <div>
                        <label class=LABEL>{move || if requires() { "Khu vực *" } else { "Khu vực" }}</label>
                        <input class=FIELD list="sc-areas" maxlength="80" placeholder="Chọn hoặc gõ khu vực" prop:value=move || area.get() on:input=move |ev| area.set(event_target_value(&ev)) />
                        <datalist id="sc-areas">{areas.into_iter().map(|a| view! { <option value=a></option> }).collect_view()}</datalist>
                    </div>
                    <div>
                        <label class=LABEL>{move || if requires() { "Vị trí cụ thể * (ví dụ: cửa thoát hiểm bên trái)" } else { "Vị trí cụ thể" }}</label>
                        <input class=FIELD maxlength="200" prop:value=move || detail.get() on:input=move |ev| detail.set(event_target_value(&ev)) />
                    </div>
                </div>
                {move || requires().then(|| view! { <p class="-mt-2 text-xs text-amber-300">"Hạng mục này bắt buộc ghi rõ khu vực và vị trí cụ thể để kỹ thuật tìm đúng chỗ."</p> })}

                <div>
                    <label class=LABEL>"Mô tả chi tiết tình trạng *"</label>
                    <textarea class=format!("{FIELD} min-h-24") maxlength="1000" placeholder="Ví dụ: Bản lề gãy, cửa không đóng được" prop:value=move || description.get() on:input=move |ev| description.set(event_target_value(&ev))></textarea>
                </div>

                <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                    <div>
                        <label class=LABEL>"Số lượng *"</label>
                        <input class=FIELD type="number" min="1" max="100000" prop:value=move || quantity.get() on:input=move |ev| quantity.set(event_target_value(&ev)) />
                    </div>
                    <div>
                        <label class=LABEL>"Đơn vị"</label>
                        <select class=FIELD on:change=move |ev| unit.set(event_target_value(&ev))>
                            {units.into_iter().map(|u| view! { <option class="bg-slate-900" value=u.clone()>{u.clone()}</option> }).collect_view()}
                        </select>
                    </div>
                    <div class="col-span-2">
                        <label class=LABEL>"Mức độ yêu cầu *"</label>
                        <div class="grid grid-cols-3 gap-1.5">
                            {logic::PRIORITIES.iter().map(|(k, l)| {
                                let k = *k;
                                view! {
                                    <button type="button"
                                        class=move || if priority.get() == k { "h-10 rounded-xl bg-cyan-400 px-1 text-xs font-semibold text-slate-950" } else { "h-10 rounded-xl border border-white/10 px-1 text-xs text-slate-200 hover:bg-white/10" }
                                        on:click=move |_| priority.set(k.to_string())>{*l}</button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>

                <PhotoPicker picks=picks max=logic::MAX_PHOTOS_PER_STAGE label="Hình ảnh tình trạng (chụp hoặc chọn ảnh)" />

                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER>
                    <span class="mr-auto text-xs text-slate-400">{move || progress.get()}</span>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=submit>{move || if busy.get() { "Đang gửi…" } else { "Gửi yêu cầu" }}</button>
                </div>
            </div>
        </Modal>
    }
}

// ================================================================ Chi tiết

#[component]
fn PhotoStrip(photos: Vec<PhotoItem>) -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-2">
            {photos.into_iter().map(|p| view! {
                <a href=format!("/sua-chua/anh/{}", p.id) target="_blank" rel="noopener" class="relative block" title=p.name.clone()>
                    <img src=format!("/sua-chua/anh/{}", p.id) alt=p.name.clone() loading="lazy" class="size-24 rounded-lg border border-white/10 object-cover" />
                    {p.pending.then(|| view! { <span class="absolute bottom-0 left-0 right-0 rounded-b-lg bg-slate-950/80 px-1 text-center text-[10px] text-amber-300">"chờ tải lên Drive"</span> })}
                </a>
            }).collect_view()}
        </div>
    }
}

/// Thêm ảnh vào yêu cầu có sẵn: chọn là gửi luôn.
#[component]
fn PhotoAdd(repair_id: String, stage: &'static str, label: &'static str, room: usize, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    view! {
        <label class=format!("{GHOST_BTN} inline-flex cursor-pointer items-center")>
            {move || if busy.get() { "Đang gửi ảnh…" } else { label }}
            <input
                type="file"
                accept="image/*"
                multiple
                class="hidden"
                disabled=move || busy.get()
                on:change={
                    let repair_id = repair_id.clone();
                    move |ev| {
                        let repair_id = repair_id.clone();
                        busy.set(true);
                        spawn_local(async move {
                            match photo::pick_from_event(ev, room).await {
                                Ok(list) if !list.is_empty() => {
                                    let (failed, first) = photo::upload_all(&repair_id, stage, &list).await;
                                    if failed == 0 {
                                        toasts.push(true, "Đã thêm ảnh");
                                    } else {
                                        toasts.push(false, first.unwrap_or_else(|| "Không gửi được ảnh.".to_string()));
                                    }
                                    on_done.run(());
                                }
                                Ok(_) => {}
                                Err(m) => toasts.push(false, m),
                            }
                            let _ = busy.try_set(false);
                        });
                    }
                }
            />
        </label>
    }
}

#[component]
fn DetailModal(id: String, on_close: Callback<()>, on_changed: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let refresh = RwSignal::new(0u32);
    let data = Resource::new({ let id = id.clone(); move || (id.clone(), refresh.get()) }, |(id, _)| suachua_detail(id));
    let busy = RwSignal::new(false);
    let note = RwSignal::new(String::new());
    let result_open = RwSignal::new(false);
    let after = Callback::new(move |_: ()| {
        note.set(String::new());
        refresh.update(|n| *n += 1);
        on_changed.run(());
    });

    view! {
        <Modal title="Chi tiết yêu cầu sửa chữa" on_close=on_close wide=true>
            <Suspense fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || data.get().map(|r| match r {
                    Err(e) => view! { <ErrorNotice message=e.to_string() /> }.into_any(),
                    Ok(None) => view! { <p class="text-sm text-slate-300">"Không tìm thấy yêu cầu (có thể bạn không có quyền xem)."</p> }.into_any(),
                    Ok(Some(d)) => {
                        let rid = d.item.id.clone();
                        let a = d.allowed;
                        let any_note_action = a.confirm || a.release || a.note || a.scrap_decide;
                        let req_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "REQUEST").cloned().collect();
                        let res_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "RESULT").cloned().collect();
                        let n_req = req_photos.len();
                        let n_res = res_photos.len();
                        let it = d.item.clone();
                        let d_for_result = d.clone();
                        let act = Callback::new(move |kind: &'static str| {
                            let rid = rid.clone();
                            let text = note.get_untracked();
                            match kind {
                                "confirm" => run_action(toasts, busy, suachua_confirm(rid, "ACCEPTED".into(), text), after),
                                "need" => run_action(toasts, busy, suachua_confirm(rid, "NEED_INFO".into(), text), after),
                                "reject" => run_action(toasts, busy, suachua_confirm(rid, "REJECTED".into(), text), after),
                                "claim" => run_action(toasts, busy, suachua_claim(rid), after),
                                "release" => run_action(toasts, busy, suachua_release(rid, text), after),
                                "note" => run_action(toasts, busy, suachua_note(rid, text), after),
                                "scrap_ok" => run_action(toasts, busy, suachua_scrap_decide(rid, true, text), after),
                                _ => run_action(toasts, busy, suachua_scrap_decide(rid, false, text), after),
                            }
                        });
                        view! {
                            <div class="space-y-4">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class=priority_pill(&it.priority)>{logic::priority_label(&it.priority)}</span>
                                    <span class="font-mono text-sm text-slate-300">{it.code.clone()}</span>
                                    <span class=status_pill(&it.status, it.confirm_status.as_deref())>{logic::status_label(&it.status, it.confirm_status.as_deref())}</span>
                                </div>
                                <h3 class="text-lg font-semibold text-white">{it.target.clone()}</h3>
                                <dl class="grid gap-x-6 gap-y-2 text-sm sm:grid-cols-2">
                                    <div><dt class="text-xs text-slate-500">"Hạng mục"</dt><dd class="text-slate-200">{dash(&it.category)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Vị trí"</dt><dd class="text-slate-200">{dash(&it.location)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Số lượng"</dt><dd class="text-slate-200">{format!("{} {}", it.quantity, it.unit)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Bộ phận · người yêu cầu"</dt><dd class="text-slate-200">{format!("{} · {}", dash(&it.department), dash(&it.requester))}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Báo lúc"</dt><dd class="text-slate-200">{it.reported_at.clone()}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Người nhận sửa"</dt><dd class="text-slate-200">{match (&it.claimer, &it.claimed_at) { (Some(c), Some(t)) => format!("{c} · {t}"), _ => "—".to_string() }}</dd></div>
                                    {it.closed_at.clone().map(|t| view! { <div><dt class="text-xs text-slate-500">"Kết thúc lúc"</dt><dd class="text-slate-200">{t}</dd></div> })}
                                </dl>
                                {d.device.clone().map(|dv| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Thiết bị trong danh sách"</p>
                                        <p class="text-slate-200"><b>{dv.code.clone()}</b>" · "{dv.name.clone()}" · "{dv.group_name.clone()}{dv.out_of_service.then(|| " · NGƯNG SỬ DỤNG")}</p>
                                        <p class="text-xs text-slate-400">"Bảo trì gần nhất: "{dash(dv.last_maintenance.as_deref().unwrap_or(""))}" · Sửa chữa gần nhất: "{dash(dv.last_repair.as_deref().unwrap_or(""))}</p>
                                        <a class="mt-1 inline-block text-xs text-cyan-300 underline" href=format!("/sua-chua?thiet-bi={}", dv.id)>"Lịch sử sửa chữa của thiết bị này"</a>
                                    </div>
                                })}
                                <div>
                                    <p class="text-xs text-slate-500">"Mô tả tình trạng"</p>
                                    <p class="whitespace-pre-wrap text-sm text-slate-200">{it.description.clone()}</p>
                                </div>
                                {(!req_photos.is_empty()).then(|| view! { <div><p class="mb-1 text-xs text-slate-500">"Hình ảnh tình trạng"</p><PhotoStrip photos=req_photos /></div> })}
                                {d.legacy_links.clone().map(|l| view! { <div><p class="text-xs text-slate-500">"Liên kết ảnh trong Sheet cũ"</p><p class="break-all text-xs text-slate-300">{l}</p></div> })}
                                {d.confirm_note.clone().map(|n| view! { <div><p class="text-xs text-slate-500">"Ghi chú của kỹ thuật khi xác nhận"</p><p class="whitespace-pre-wrap text-sm text-amber-100">{n}</p></div> })}

                                {(d.reason.is_some() || !d.parts.is_empty() || !res_photos.is_empty()).then(|| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Kết quả / phản hồi của kỹ thuật"</p>
                                        {d.reason.clone().map(|r| view! { <p class="whitespace-pre-wrap text-slate-200">{r}</p> })}
                                        {(!d.parts.is_empty()).then(|| view! {
                                            <ul class="mt-1 list-disc pl-5 text-slate-200">
                                                {d.parts.iter().map(|p| view! { <li>{format!("{} × {} ({})", p.name, p.quantity, if p.kind == "THIET_BI" { "thiết bị" } else { "vật tư" })}</li> }).collect_view()}
                                            </ul>
                                            <p class="text-xs text-slate-400">"Dự kiến có: "{dash(d.parts_eta.as_deref().unwrap_or(""))}</p>
                                        })}
                                        {(!res_photos.is_empty()).then(|| view! { <div class="mt-2"><PhotoStrip photos=res_photos /></div> })}
                                    </div>
                                })}

                                <div class="flex flex-wrap gap-2">
                                    {a.attach_request.then(|| view! { <PhotoAdd repair_id=it.id.clone() stage="REQUEST" label="+ Thêm ảnh tình trạng" room=logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_req) on_done=after /> })}
                                    {a.attach_result.then(|| view! { <PhotoAdd repair_id=it.id.clone() stage="RESULT" label="+ Thêm ảnh kết quả" room=logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_res) on_done=after /> })}
                                </div>

                                <div>
                                    <p class="mb-1 text-xs text-slate-500">"Dòng thời gian"</p>
                                    <ol class="space-y-1.5 border-l border-white/10 pl-3">
                                        {d.events.iter().map(|e| view! {
                                            <li class="text-sm">
                                                <span class="text-slate-500">{e.at.clone()}</span>" · "<b class="text-slate-200">{event_label(&e.kind)}</b>" · "<span class="text-slate-400">{e.user.clone()}</span>
                                                {e.note.clone().map(|n| view! { <p class="whitespace-pre-wrap text-slate-300">{n}</p> })}
                                            </li>
                                        }).collect_view()}
                                    </ol>
                                </div>

                                {any_note_action.then(|| view! {
                                    <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
                                        <label class=LABEL>{"Ghi chú / lý do (bắt buộc khi “Cần bổ sung”, “Từ chối”, “Từ chối hủy” và “Lưu ghi chú”)"}</label>
                                        <textarea class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || note.get() on:input=move |ev| note.set(event_target_value(&ev))></textarea>
                                        <div class="flex flex-wrap gap-2">
                                            {a.confirm.then(|| view! {
                                                <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("confirm")>"Xác nhận thông tin"</button>
                                                <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| act.run("need")>"Cần bổ sung"</button>
                                                <button type="button" class=DANGER_BTN disabled=move || busy.get() on:click=move |_| act.run("reject")>"Từ chối"</button>
                                            })}
                                            {a.scrap_decide.then(|| view! {
                                                <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("scrap_ok")>"Duyệt hủy thiết bị"</button>
                                                <button type="button" class=DANGER_BTN disabled=move || busy.get() on:click=move |_| act.run("scrap_no")>"Từ chối hủy"</button>
                                            })}
                                            {a.note.then(|| view! { <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| act.run("note")>"Lưu ghi chú"</button> })}
                                            {a.release.then(|| view! { <button type="button" class=GHOST_BTN disabled=move || busy.get() on:click=move |_| act.run("release")>"Trả lại hàng đợi"</button> })}
                                        </div>
                                    </div>
                                })}
                                <div class=FOOTER>
                                    {a.claim.then(|| view! { <button type="button" class=PRIMARY_BTN disabled=move || busy.get() on:click=move |_| act.run("claim")>"Nhận sửa"</button> })}
                                    {a.result.then(|| view! { <button type="button" class=PRIMARY_BTN on:click=move |_| result_open.set(true)>"Ghi kết quả"</button> })}
                                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Đóng"</button>
                                </div>
                            </div>
                            {move || result_open.get().then(|| view! {
                                <ResultModal detail=d_for_result.clone() on_close=Callback::new(move |_| result_open.set(false)) on_done=Callback::new(move |_| { result_open.set(false); after.run(()); }) />
                            })}
                        }.into_any()
                    }
                })}
            </Suspense>
        </Modal>
    }
}

// ================================================================ Ghi kết quả

#[component]
fn ResultModal(detail: RepairDetail, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let waiting = matches!(detail.item.status.as_str(), "WAITING_PARTS" | "WAITING_VENDOR");
    let outcome = RwSignal::new(String::new());
    let reason = RwSignal::new(detail.reason.clone().unwrap_or_default());
    let eta = RwSignal::new(String::new());
    let parts = RwSignal::new(if detail.parts.is_empty() {
        vec![PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1 }]
    } else {
        detail.parts.iter().map(|p| PartInput { kind: p.kind.clone(), name: p.name.clone(), quantity: p.quantity as i64 }).collect()
    });
    let picks: RwSignal<Vec<Picked>, LocalStorage> = RwSignal::new_local(Vec::new());
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let repair_id = detail.item.id.clone();
    let n_have = detail.photos.iter().filter(|p| p.stage == "RESULT").count();
    let room = logic::MAX_PHOTOS_PER_STAGE.saturating_sub(n_have);

    let reason_label = move || match outcome.get().as_str() {
        "NOT_DONE" => "Lý do không thực hiện * (bắt buộc)",
        "PROPOSE_SCRAP" => "Lý do đề xuất hủy * (bắt buộc: hư hỏng gì, vì sao không sửa được)",
        "WAITING_VENDOR" => "Nhà thầu / ghi chú (không bắt buộc)",
        "DONE" => "Cách xử lý (không bắt buộc)",
        _ => "Ghi chú (không bắt buộc)",
    };

    let submit = move |_| {
        error.set(String::new());
        let list: Vec<PartInput> = parts.get_untracked().into_iter().filter(|p| !p.name.trim().is_empty()).collect();
        if let Err(m) = logic::validate_result(&outcome.get_untracked(), &reason.get_untracked(), list.len()) {
            error.set(m);
            return;
        }
        let input = ResultInput { outcome: outcome.get_untracked(), reason: reason.get_untracked(), parts: list, eta: eta.get_untracked() };
        let rid = repair_id.clone();
        busy.set(true);
        spawn_local(async move {
            match suachua_result(rid.clone(), input).await {
                Ok(o) if o.ok => {
                    let list = picks.get_untracked();
                    let mut failed = 0;
                    if !list.is_empty() {
                        failed = photo::upload_all(&rid, "RESULT", &list).await.0;
                    }
                    if failed == 0 {
                        toasts.push(true, o.message);
                    } else {
                        toasts.push(false, format!("{} Nhưng {failed} ảnh chưa gửi được: bấm “Thêm ảnh kết quả” trong chi tiết.", o.message));
                    }
                    on_done.run(());
                    return;
                }
                Ok(o) => { let _ = error.try_set(o.message); }
                Err(e) => { let _ = error.try_set(fail_text(&e)); }
            }
            let _ = busy.try_set(false);
        });
    };

    view! {
        <Modal title="Kết quả sửa chữa" on_close=on_close>
            <div class="space-y-4">
                <div class="space-y-1.5">
                    {logic::OUTCOMES.iter().filter(|(k, _)| waiting || *k != "IN_PROGRESS").filter(|(k, _)| !(waiting && *k == "DONE" && false)).map(|(k, l)| {
                        let k = *k;
                        view! {
                            <button type="button"
                                class=move || if outcome.get() == k { "block w-full rounded-xl border border-cyan-400 bg-cyan-400/15 px-3.5 py-2.5 text-left text-sm font-medium text-cyan-100" } else { "block w-full rounded-xl border border-white/10 px-3.5 py-2.5 text-left text-sm text-slate-200 hover:bg-white/10" }
                                on:click=move |_| outcome.set(k.to_string())>{*l}</button>
                        }
                    }).collect_view()}
                </div>

                {move || (outcome.get() == "WAITING_PARTS").then(|| view! {
                    <div class="space-y-2 rounded-xl border border-white/10 bg-slate-950/40 p-3">
                        <p class="text-xs font-medium text-slate-400">"Vật tư / thiết bị cần mua *"</p>
                        {move || parts.get().into_iter().enumerate().map(|(i, p)| view! {
                            <div class="flex flex-wrap items-center gap-2">
                                <select class="h-10 rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" on:change=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.kind = event_target_value(&ev); } })>
                                    <option class="bg-slate-900" value="VAT_TU" selected=p.kind == "VAT_TU">"Vật tư"</option>
                                    <option class="bg-slate-900" value="THIET_BI" selected=p.kind == "THIET_BI">"Thiết bị"</option>
                                </select>
                                <input class="order-last h-10 w-full min-w-0 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white sm:order-none sm:w-auto sm:flex-1" placeholder="Tên vật tư / thiết bị" maxlength="120" value=p.name.clone()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.name = event_target_value(&ev); } }) />
                                <input class="h-10 w-20 rounded-xl border border-white/10 bg-slate-900/70 px-2 text-sm text-white" type="number" min="1" value=p.quantity.to_string()
                                    on:input=move |ev| parts.update(|v| { if let Some(x) = v.get_mut(i) { x.quantity = event_target_value(&ev).trim().parse().unwrap_or(1); } }) />
                                <button type="button" aria-label="Xóa dòng" class="size-8 rounded-full text-slate-400 hover:bg-white/10 hover:text-white" on:click=move |_| parts.update(|v| { if v.len() > 1 { v.remove(i); } })>"×"</button>
                            </div>
                        }).collect_view()}
                        <button type="button" class="text-xs text-cyan-300 underline" on:click=move |_| parts.update(|v| if v.len() < 30 { v.push(PartInput { kind: "VAT_TU".into(), name: String::new(), quantity: 1 }) })>"+ Thêm dòng"</button>
                        <div>
                            <label class=LABEL>"Dự kiến có vật tư"</label>
                            <input class=FIELD type="date" prop:value=move || eta.get() on:input=move |ev| eta.set(event_target_value(&ev)) />
                        </div>
                    </div>
                })}

                {move || (!outcome.get().is_empty()).then(|| view! {
                    <div>
                        <label class=LABEL>{reason_label}</label>
                        <textarea class=format!("{FIELD} min-h-20") maxlength="1000" prop:value=move || reason.get() on:input=move |ev| reason.set(event_target_value(&ev))></textarea>
                    </div>
                })}
                {move || (outcome.get() == "PROPOSE_SCRAP").then(|| view! { <p class="text-xs text-amber-300">"Thiết bị chưa bị xóa hay ngưng ngay: Admin xem và duyệt, duyệt xong thiết bị mới chuyển sang “Ngưng sử dụng”."</p> })}

                {(room > 0).then(|| view! { <PhotoPicker picks=picks max=room label="Hình ảnh kết quả (không bắt buộc)" /> })}

                {move || { let e = error.get(); (!e.is_empty()).then(|| view! { <p class=ERROR_CLASS role="alert">{e}</p> }) }}
                <div class=FOOTER>
                    <button type="button" class=GHOST_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=PRIMARY_BTN disabled=move || busy.get() || outcome.get().is_empty() on:click=submit>{move || if busy.get() { "Đang lưu…" } else { "Lưu kết quả" }}</button>
                </div>
            </div>
        </Modal>
    }
}

// ================================================================ Đặt trong trang chi tiết thiết bị

/// Khối "Sửa chữa" của một thiết bị: tình trạng hiện tại + đường tắt tới Báo hỏng và lịch sử sửa chữa.
#[component]
pub fn DeviceRepairLinks(equipment_id: String) -> impl IntoView {
    let badge = Resource::new({ let id = equipment_id.clone(); move || id.clone() }, |id| suachua_badges(vec![id]));
    let report = format!("/sua-chua?bao-hong={equipment_id}");
    let history = format!("/sua-chua?thiet-bi={equipment_id}");
    view! {
        <div class="mb-4 flex flex-wrap items-center gap-2 rounded-2xl border border-white/10 bg-slate-900/60 px-4 py-3 text-sm">
            <span class="font-medium text-slate-200">"Sửa chữa"</span>
            <Suspense fallback=|| ()>
                {move || badge.get().and_then(|r| r.ok()).and_then(|v| v.into_iter().next()).map(|b| view! {
                    <span class=if b.out_of_service { "inline-flex rounded-full bg-slate-400/15 px-2.5 py-0.5 text-xs text-slate-300" } else { "inline-flex rounded-full bg-rose-400/15 px-2.5 py-0.5 text-xs text-rose-300" }>{b.label.clone()}</span>
                })}
            </Suspense>
            <a href=report class="ml-auto inline-flex h-9 items-center rounded-xl bg-cyan-400 px-4 text-xs font-semibold text-slate-950 hover:bg-cyan-300">"Báo hỏng"</a>
            <a href=history class="inline-flex h-9 items-center rounded-xl border border-white/10 px-4 text-xs text-slate-200 hover:bg-white/10">"Lịch sử sửa chữa"</a>
        </div>
    }
}
