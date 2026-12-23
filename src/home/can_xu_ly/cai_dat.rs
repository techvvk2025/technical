//! Trang cài đặt ô "Cần xử lý hôm nay" (`/settings/can-xu-ly`, chỉ Admin; bản vẽ `CaiDat_CanXuLy`, `MCaiDat_CanXuLy`).
//! Mở từ nút ⚙ ở Trang chủ, không có mục trên menu. Nút Lưu chỉ sáng khi có thay đổi.

use leptos::prelude::*;
use leptos_router::components::A;

use crate::api::can_xu_ly::{can_xu_ly_cai_dat, can_xu_ly_luu, TodoApp, TodoSettings, ROW_COUNT_MAX, TODO_APPS};
use crate::components::toast::Toasts;
use crate::state::UserContext;

const FIELD: &str = "min-h-11 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink md:min-h-10";
const BTN: &str = "inline-flex min-h-11 flex-1 cursor-pointer items-center justify-center rounded-[10px] px-4 text-sm font-semibold no-underline md:min-h-10 md:flex-none";

#[component]
pub fn CanXuLyCaiDatPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    // Tạo ở thân trang (quy tắc hydrate, TASK-157); máy chủ tự từ chối người không phải Admin
    let data = Resource::new(|| (), |_| can_xu_ly_cai_dat());
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-2.5">
            <A href="/" attr:class="inline-flex min-h-11 w-fit items-center text-sm text-ui-accent no-underline md:min-h-6">"‹ Về Trang chủ"</A>
            <Suspense fallback=|| view! { <p class="text-sm text-ui-muted">"Đang tải…"</p> }>
                {Suspend::new(async move {
                    let admin = matches!(user.0.await, Ok(Some(u)) if u.is_admin());
                    match data.await {
                        _ if !admin => view! { <p class="text-sm">"Trang này chỉ dành cho Admin."</p> }.into_any(),
                        Ok(s) => view! { <Form saved=s /> }.into_any(),
                        Err(e) => view! { <p class="text-sm text-ui-danger">{format!("Không tải được cài đặt. {}", crate::components::ui::err_text(&e))}</p> }.into_any(),
                    }
                })}
            </Suspense>
        </div>
    }
}

fn toggle(list: RwSignal<Vec<String>>, key: &str, on: bool) {
    list.update(|l| {
        l.retain(|k| k != key);
        if on {
            l.push(key.to_string());
        }
    });
}

fn same(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().all(|k| b.contains(k))
}

#[component]
fn Form(saved: TodoSettings) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let rows = RwSignal::new(saved.row_count.to_string());
    let by_app = RwSignal::new(saved.by_app);
    let kinds = RwSignal::new(saved.kinds.clone());
    let off = RwSignal::new(saved.apps_off.clone());
    let saved = RwSignal::new(saved);
    let busy = RwSignal::new(false);
    let row_count = move || rows.get().trim().parse::<i32>().ok().filter(|n| (1..=ROW_COUNT_MAX).contains(n));
    let changed = move || {
        saved.with(|s| rows.get().trim() != s.row_count.to_string() || by_app.get() != s.by_app || !kinds.with(|k| same(k, &s.kinds)) || !off.with(|o| same(o, &s.apps_off)))
    };
    let save = move |_| {
        let Some(n) = rows.get_untracked().trim().parse::<i32>().ok() else { return };
        let next = TodoSettings { row_count: n, by_app: by_app.get_untracked(), kinds: kinds.get_untracked(), apps_off: off.get_untracked() };
        busy.set(true);
        leptos::task::spawn_local(async move {
            match can_xu_ly_luu(next.row_count, next.by_app, next.kinds.join(","), next.apps_off.join(",")).await {
                Ok(()) => {
                    toasts.push(true, "Đã lưu");
                    let _ = saved.try_set(next);
                }
                Err(ServerFnError::ServerError(m)) => toasts.push(false, m),
                Err(e) => toasts.push(false, crate::components::ui::err_text(&e)),
            }
            let _ = busy.try_set(false);
        });
    };
    let buttons = move |class: &'static str| {
        view! {
            <div class=format!("gap-2 {class}")>
                <A href="/" attr:class=format!("{BTN} border border-ui-line-strong bg-ui-surface text-ui-ink")>"Hủy"</A>
                <button
                    type="button"
                    class=format!("{BTN} border-0 bg-ui-accent-2 text-ui-surface disabled:cursor-not-allowed disabled:bg-ui-chip disabled:text-ui-faint")
                    disabled=move || busy.get() || !changed() || row_count().is_none()
                    on:click=save
                >
                    "Lưu"
                </button>
            </div>
        }
    };
    view! {
        <header class="flex flex-wrap items-center justify-between gap-3">
            <div>
                <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Cài đặt ô \"Cần xử lý hôm nay\""</h1>
                <p class="mb-0 mt-1 text-sm text-ui-ink-3">"Chỉ Admin sửa được. Cài đặt dùng chung; mỗi người chỉ thấy việc trong ứng dụng và bộ phận được phép."</p>
            </div>
            {buttons("hidden md:flex")}
        </header>
        <section class="flex flex-col gap-2.5 rounded-xl border border-ui-line bg-ui-surface px-4 py-3.5 md:px-5">
            <h2 class="m-0 text-base font-bold">"Hiển thị"</h2>
            <div class="flex flex-wrap gap-3 md:gap-6">
                <label class="flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3">
                    "Số dòng hiển thị"
                    <input
                        type="number" min="1" max=ROW_COUNT_MAX inputmode="numeric"
                        class=format!("{FIELD} w-[7.5rem] text-right")
                        prop:value=move || rows.get()
                        value=rows.get_untracked()
                        on:input=move |ev| rows.set(event_target_value(&ev))
                    />
                    {move || row_count().is_none().then(|| view! { <span class="text-xs text-ui-danger">{format!("Từ 1 đến {ROW_COUNT_MAX}")}</span> })}
                </label>
                <label class="flex w-full min-w-0 flex-col gap-1 text-[0.8125rem] text-ui-ink-3 md:w-auto">
                    "Thứ tự"
                    <select class=format!("{FIELD} w-full md:w-[17.5rem]") on:change=move |ev| by_app.set(event_target_value(&ev) == "app")>
                        <option value="due" selected=move || !by_app.get()>"Theo hạn – trễ lâu nhất lên đầu"</option>
                        <option value="app" selected=move || by_app.get()>"Theo ứng dụng"</option>
                    </select>
                </label>
            </div>
        </section>
        // Máy tính: các dòng trong một khung; điện thoại: mỗi ứng dụng một thẻ
        <section class="flex flex-col gap-2.5 md:gap-0 md:overflow-hidden md:rounded-xl md:border md:border-ui-line md:bg-ui-surface">
            <h2 class="m-0 px-1 pt-1 text-base font-bold md:px-5 md:pb-1.5 md:pt-3.5">"Ứng dụng và loại việc được đưa vào"</h2>
            <div class="hidden grid-cols-[22%_12%_minmax(0,1fr)] border-b border-ui-line px-5 py-1.5 text-xs font-semibold text-ui-muted md:grid">
                <span>"Ứng dụng"</span><span>"Đưa vào"</span><span>"Loại việc"</span>
            </div>
            {TODO_APPS.iter().map(|a| view! { <AppRow app=a kinds=kinds off=off /> }).collect_view()}
        </section>
        {buttons("flex md:hidden")}
    }
}

#[component]
fn AppRow(app: &'static TodoApp, kinds: RwSignal<Vec<String>>, off: RwSignal<Vec<String>>) -> impl IntoView {
    let on = move || off.with(|o| !o.iter().any(|k| k == app.key));
    let boxes = app
        .kinds
        .iter()
        .map(|&(key, label, _)| {
            let ticked = move || kinds.with(|k| k.iter().any(|x| x == key));
            view! {
                <label class="inline-flex min-h-11 items-center gap-1.5 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-[0.8125rem] has-[:disabled]:opacity-50 md:min-h-8">
                    <input
                        type="checkbox"
                        class="m-0 h-4 w-4 accent-ui-accent-2"
                        checked=kinds.with_untracked(|k| k.iter().any(|x| x == key))
                        prop:checked=ticked
                        disabled=move || !on()
                        on:change=move |ev| toggle(kinds, key, event_target_checked(&ev))
                    />
                    {label}
                </label>
            }
        })
        .collect_view();
    view! {
        <div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 rounded-xl border border-ui-line bg-ui-surface px-4 py-3 md:grid-cols-[22%_12%_minmax(0,1fr)] md:gap-0 md:rounded-none md:border-0 md:border-b md:border-ui-line-soft md:px-5 md:py-2 md:last:border-b-0">
            <span class="text-sm font-semibold">{app.name}</span>
            <div class="flex items-center gap-2 text-[0.8125rem] text-ui-ink-3">
                <span class="md:hidden">"Đưa vào"</span>
                <button
                    type="button"
                    role="switch"
                    aria-label=format!("Đưa vào: {}", app.name)
                    aria-checked=move || on().to_string()
                    class=move || format!("inline-flex h-[1.375rem] w-10 shrink-0 cursor-pointer rounded-full border-0 p-0.5 {}", if on() { "justify-end bg-ui-accent-2" } else { "justify-start bg-ui-line-strong" })
                    on:click=move |_| toggle(off, app.key, on())
                >
                    <span class="h-[1.125rem] w-[1.125rem] rounded-full bg-ui-surface"></span>
                </button>
            </div>
            <div class="col-span-2 flex flex-wrap gap-1.5 md:col-span-1">{boxes}</div>
        </div>
    }
}
