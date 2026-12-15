//! Thẻ một nguồn Google Sheet.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::api::sheet_sources::{set_sheet_source_active, set_sheet_source_interval, test_sheet_source, SheetCheckResult, SheetSourceItem};
use super::chung::{INTERVAL_CHOICES, NETWORK_ERROR, SMALL_BTN_CLASS, SUBMIT_CLASS, interval_label, short_id};
use super::ket_qua_kiem_tra::CheckResultView;

#[component]
pub(super) fn SourceCard(
    item: SheetSourceItem,
    on_edit: Callback<SheetSourceItem>,
    on_delete: Callback<SheetSourceItem>,
    on_sync: Callback<SheetSourceItem>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id_for_test = item.id.clone();
    let id_for_toggle = item.id.clone();
    let is_active = item.is_active;

    let test = Action::new(move |_: &()| {
        let id = id_for_test.clone();
        async move { test_sheet_source(Some(id), None).await }
    });
    let toggle = Action::new(move |_: &()| {
        let id = id_for_toggle.clone();
        async move { set_sheet_source_active(id, !is_active).await }
    });
    let id_for_interval = item.id.clone();
    let interval = Action::new(move |m: &i32| {
        let id = id_for_interval.clone();
        let m = *m;
        async move { set_sheet_source_interval(id, if m > 0 { Some(m) } else { None }).await }
    });
    let busy = Signal::derive(move || test.pending().get() || toggle.pending().get() || interval.pending().get());
    Effect::new(move |_| match interval.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_changed.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    // Kết quả vừa kiểm tra (kèm bảng xem trước) giữ tại thẻ; không làm mới danh sách để khỏi mất bảng này
    let live = RwSignal::new(None::<SheetCheckResult>);
    Effect::new(move |_| match test.value().get() {
        Some(Ok(r)) => live.set(Some(r)),
        Some(Err(_)) => live.set(Some(SheetCheckResult::failure(NETWORK_ERROR))),
        None => {}
    });
    Effect::new(move |_| match toggle.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_changed.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let stored = item.last_check_ok.map(|ok| {
        let when = if item.last_check_at.is_empty() { String::new() } else { format!(" · {}", item.last_check_at) };
        (ok, format!("{}{when}", item.last_check_message))
    });

    let item_edit = item.clone();
    let item_delete = item.clone();
    let item_sync = item.clone();
    let badge = if is_active {
        view! { <span class="rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300">"Đang bật"</span> }.into_any()
    } else {
        view! { <span class="rounded-full bg-slate-400/15 px-2.5 py-1 text-xs font-medium text-slate-300">"Đã tắt"</span> }.into_any()
    };

    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <div class="flex flex-wrap items-start justify-between gap-2">
                <div class="min-w-0">
                    <p class="truncate text-sm font-semibold text-white">{item.label.clone()}</p>
                    <p class="mt-1 text-xs text-slate-400">
                        "ID " <span class="font-mono">{short_id(&item.sheet_id)}</span>
                        " · vùng đọc " <span class="font-mono">{item.sheet_range.clone()}</span>
                        " · hàng tiêu đề " {item.header_row}
                    </p>
                </div>
                {badge}
            </div>
            <div class="mt-4 flex flex-wrap gap-2">
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    disabled=move || busy.get()
                    on:click=move |_| { live.set(None); test.dispatch(()); }
                >
                    {move || if test.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra kết nối" }}
                </button>
                <button
                    type="button"
                    class=SMALL_BTN_CLASS
                    disabled=move || busy.get() || !is_active
                    title=if is_active { "Đọc sheet, xem trước rồi lưu vào ứng dụng" } else { "Bật nguồn trước khi đồng bộ" }
                    on:click=move |_| on_sync.run(item_sync.clone())
                >
                    "Đồng bộ"
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| on_edit.run(item_edit.clone())>
                    "Sửa"
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| { toggle.dispatch(()); }>
                    {if is_active { "Tắt" } else { "Bật" }}
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| on_delete.run(item_delete.clone())>
                    "Xóa"
                </button>
            </div>
            <div class="mt-4 flex flex-wrap items-center gap-x-3 gap-y-2 text-xs text-slate-300">
                <label class="flex items-center gap-2">
                    <span>"Tự đồng bộ"</span>
                    <select
                        class="rounded-lg border border-white/10 bg-slate-950/60 px-2.5 py-1.5 text-xs text-white"
                        disabled=move || busy.get() || !is_active
                        on:change=move |ev| {
                            let m = event_target_value(&ev).parse::<i32>().unwrap_or(0);
                            interval.dispatch(m);
                        }
                    >
                        <option value="0" selected=item.sync_interval_minutes.is_none()>"Tắt (chỉ khi bấm Đồng bộ)"</option>
                        {INTERVAL_CHOICES.iter().map(|m| {
                            let m = *m;
                            view! { <option value=m.to_string() selected=item.sync_interval_minutes == Some(m)>{interval_label(m)}</option> }
                        }).collect_view()}
                    </select>
                </label>
                {(!item.next_sync_at.is_empty()).then(|| view! { <span class="text-slate-400">"Lần tới: " {item.next_sync_at.clone()}</span> })}
                {(!item.last_sync_at.is_empty()).then(|| {
                    let ok = item.last_sync_ok.unwrap_or(false);
                    let class = if ok { "text-emerald-300" } else { "text-rose-300" };
                    let who = if item.last_sync_auto { "tự động" } else { "bấm tay" };
                    view! { <span class=class>{format!("Lần gần nhất ({who}) {}: {}", item.last_sync_at, item.last_sync_message)}</span> }
                })}
            </div>
            {move || match live.get() {
                Some(r) => view! { <CheckResultView result=r /> }.into_any(),
                None => match stored.clone() {
                    Some((ok, text)) => {
                        let class = if ok { "text-emerald-300" } else { "text-rose-300" };
                        view! { <p class=format!("mt-3 text-xs {class}")>{"Lần kiểm tra trước: "}{text}</p> }.into_any()
                    }
                    None => view! { <p class="mt-3 text-xs text-slate-500">"Chưa kiểm tra lần nào."</p> }.into_any(),
                },
            }}
        </div>
    }
}
