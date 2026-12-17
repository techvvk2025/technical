//! Một hàng nguồn Google Sheet: Nguồn · Trạng thái · Tự đồng bộ · Lần gần nhất · nút thao tác.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::api::sheet_sources::{set_sheet_source_active, set_sheet_source_interval, test_sheet_source, SheetCheckResult, SheetSourceItem};
use super::chi_tiet_loi::ChiTietLoi;
use super::nhan_khop_cot::NhanKhopCot;
use super::chung::{OpenDetails, INTERVAL_CHOICES, NETWORK_ERROR, ROW_GRID, ROW_PRIMARY_CLASS, SMALL_BTN_CLASS, interval_label, short_id};
use super::ket_qua_kiem_tra::CheckResultView;
use super::menu_nguon::MenuNguon;

#[component]
pub(super) fn HangNguon(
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

    // "Chi tiết lỗi" mở/đóng: trạng thái nằm ở ngoài hàng để làm mới danh sách không làm khung tự đóng
    let details = expect_context::<OpenDetails>();
    let id_open = item.id.clone();
    let open = Signal::derive(move || details.0.get().contains(&id_open));
    let id_toggle = item.id.clone();
    let on_toggle = Callback::new(move |_: ()| {
        details.0.update(|v| {
            if let Some(p) = v.iter().position(|x| x == &id_toggle) {
                v.remove(p);
            } else {
                v.push(id_toggle.clone());
            }
        })
    });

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

    // Kết quả vừa kiểm tra (kèm bảng xem trước) giữ tại hàng; không làm mới danh sách để khỏi mất bảng này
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

    let item_edit = item.clone();
    let item_delete = item.clone();
    let item_sync = item.clone();
    let item_detail = item.clone();
    let badge = if is_active {
        view! { <span class="rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300">"Đang bật"</span> }.into_any()
    } else {
        view! { <span class="rounded-full bg-slate-400/15 px-2.5 py-1 text-xs font-medium text-slate-300">"Đã tắt"</span> }.into_any()
    };

    // Dòng "Đồng bộ": thời điểm · tự động/bấm tay + ✔/✖ + câu kết quả
    let sync_line = if item.last_sync_at.is_empty() {
        view! { <p class="text-slate-500"><span class="font-medium text-slate-300">"Đồng bộ "</span>"chưa lần nào"</p> }.into_any()
    } else {
        let ok = item.last_sync_ok.unwrap_or(false);
        let (mark, class) = if ok { ("✔", "text-ui-ok") } else { ("✖", "text-ui-danger") };
        let who = if item.last_sync_auto { "tự động" } else { "bấm tay" };
        view! {
            <p>
                <span class="font-medium text-slate-300">"Đồng bộ "</span>
                <span class="text-slate-400">{format!("{} · {who} ", item.last_sync_at)}</span>
                {if ok {
                    view! { <span class=class>{mark}" "{item.last_sync_message.clone()}</span> }.into_any()
                } else {
                    view! {
                        <button type="button" class=format!("{class} text-left underline-offset-2 hover:underline") title="Xem chi tiết lỗi" on:click=move |_| on_toggle.run(())>
                            {mark}" "{item.last_sync_message.clone()}
                        </button>
                    }
                    .into_any()
                }}
                {(item.fail_streak >= 2).then(|| view! { <span class="text-ui-danger">{format!(" · lỗi {} lần liên tiếp", item.fail_streak)}</span> })}
            </p>
        }
        .into_any()
    };
    // Dòng "Kiểm tra": ✔/✖ + thời điểm, hoặc "chưa lần nào"
    let check_line = match item.last_check_ok {
        Some(ok) => {
            let (mark, class) = if ok { ("✔", "text-ui-ok") } else { ("✖", "text-ui-danger") };
            view! {
                <p>
                    <span class="font-medium text-slate-300">"Kiểm tra "</span>
                    {if ok {
                        view! { <span class=class>{mark}</span> }.into_any()
                    } else {
                        view! { <button type="button" class=class title="Xem chi tiết lỗi" on:click=move |_| on_toggle.run(())>{mark}</button> }.into_any()
                    }}
                    <span class="text-slate-400">{format!(" {}", item.last_check_at)}</span>
                </p>
            }
            .into_any()
        }
        None => view! { <p class="text-slate-500"><span class="font-medium text-slate-300">"Kiểm tra "</span>"chưa lần nào"</p> }.into_any(),
    };

    view! {
        <div class="border-t border-white/10 py-4" data-testid="source-row">
            <div class=ROW_GRID>
                <div class="min-w-0">
                    <p class="truncate text-sm font-semibold text-white">{item.label.clone()}</p>
                    <p class="mt-1 text-xs text-slate-400">
                        "ID " <span class="font-mono">{short_id(&item.sheet_id)}</span>
                        " · vùng đọc " <span class="font-mono">{item.sheet_range.clone()}</span>
                        " · hàng tiêu đề " {item.header_row}
                    </p>
                    <NhanKhopCot item=item.clone() open=open on_toggle=on_toggle />
                </div>
                <div>{badge}</div>
                <div class="text-xs text-slate-300">
                    <select
                        aria-label="Tự đồng bộ"
                        class="rounded-lg border border-white/10 bg-slate-950/60 px-2.5 py-1.5 text-xs text-white disabled:opacity-60"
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
                    {(!item.next_sync_at.is_empty()).then(|| view! { <p class="mt-1 text-slate-400">"Lần tới " {item.next_sync_at.clone()}</p> })}
                </div>
                <div class="space-y-1 text-xs">{sync_line}{check_line}</div>
                <div class="flex items-center gap-2 whitespace-nowrap">
                    <button
                        type="button"
                        class=ROW_PRIMARY_CLASS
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
                    <MenuNguon
                        is_active=is_active
                        busy=busy
                        on_edit=Callback::new(move |_| on_edit.run(item_edit.clone()))
                        on_toggle=Callback::new(move |_| { toggle.dispatch(()); })
                        on_delete=Callback::new(move |_| on_delete.run(item_delete.clone()))
                    />
                </div>
            </div>
            {move || live.get().map(|r| view! { <CheckResultView result=r /> })}
            {move || open.get().then(|| view! { <ChiTietLoi item=item_detail.clone() on_changed=on_changed on_close=on_toggle /> })}
        </div>
    }
}
