//! Một hàng nguồn Google Sheet: Nguồn · Trạng thái · Tự đồng bộ · Lần gần nhất · nút thao tác.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::api::du_lieu_chung::{preview_common_sync, KIND as DU_LIEU_CHUNG};
use crate::api::sheet_sync::{preview_sheet_sync, SyncPreview};
use crate::event_visual::api::preview_banquet_sync;
use crate::nang_luong::api::preview_energy_sync;
use crate::api::sheet_sources::{set_sheet_source_active, set_sheet_source_interval, test_sheet_source, SheetCheckResult, SheetSourceItem};
use super::chi_tiet_loi::ChiTietLoi;
use super::nhan_khop_cot::NhanKhopCot;
use crate::browser::copy_text;
use super::chung::{
    CheckResults, LineMsg, OpenDetails, ShareInfo, INTERVAL_CHOICES, KEYS_TAB_HREF, KEY_ERROR_TEXT, NETWORK_ERROR, ROW_GRID,
    ROW_PRIMARY_CLASS, SMALL_BTN_CLASS, interval_label, shown_message, short_id,
};
use super::admin_goc::{LinkCaiDat, ASK_ROOT_TEXT};
use super::ket_qua_kiem_tra::CheckResultView;
use super::menu_nguon::MenuNguon;

#[component]
pub(super) fn HangNguon(
    item: SheetSourceItem,
    on_edit: Callback<SheetSourceItem>,
    on_delete: Callback<SheetSourceItem>,
    on_sync: Callback<SheetSourceItem>,
    on_changed: Callback<()>,
    /// Khóa của ứng dụng đang dùng (`None` = chưa có khóa).
    share: Option<ShareInfo>,
    /// Không đọc được danh sách khóa (khác với "chưa có khóa").
    keys_failed: bool,
    /// Dữ liệu chung: nguồn Hai chiều
    #[prop(optional)] hai_chieu: bool,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let key_error = share.as_ref().is_some_and(|s| s.key_error);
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
    // Kết quả vừa kiểm tra (kèm bảng xem trước) giữ ở ngoài hàng (theo id nguồn): làm mới danh sách do hàng khác
    // dựng lại hàng này nhưng không làm mất bảng này
    let results = expect_context::<CheckResults>();
    let id_live = item.id.clone();
    let live = Signal::derive(move || results.0.with(|m| m.get(&id_live).cloned()));
    let id_set = item.id.clone();
    let set_live = move |r: Option<SheetCheckResult>| {
        results.0.update(|m| match r {
            Some(r) => {
                m.insert(id_set.clone(), r);
            }
            None => {
                m.remove(&id_set);
            }
        })
    };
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
    // "Kiểm tra dữ liệu" (người dùng chọn 2c, 21/12/2026): đọc Sheet, chạy thử như xem trước, không ghi gì. Trước khi bấm,
    // "Đồng bộ app" mờ; sau khi bấm, sáng khi Sheet có dữ liệu mới / khác app. Nguồn Sheet chỉ có chiều Sheet → app nên
    // không có nút "Đồng bộ sheet".
    let id_for_data = item.id.clone();
    let is_banquet = item.kind == "banquet";
    let is_energy = crate::nang_luong::cot::la_nang_luong(&item.kind);
    let is_common = item.kind == DU_LIEU_CHUNG;
    let data_check = Action::new(move |_: &()| {
        let id = id_for_data.clone();
        async move { if is_banquet { preview_banquet_sync(id).await } else if is_energy { preview_energy_sync(id).await } else if is_common { preview_common_sync(id).await } else { preview_sheet_sync(id).await } }
    });
    let data_result = Signal::derive(move || {
        data_check.value().get().map(|r| r.unwrap_or_else(|_| SyncPreview::blocked(NETWORK_ERROR)))
    });
    let app_has_new = Signal::derive(move || data_result.with(|r| r.as_ref().is_some_and(|p| p.has_changes())));
    let busy = Signal::derive(move || test.pending().get() || toggle.pending().get() || interval.pending().get() || data_check.pending().get());
    let set_live_effect = set_live.clone();
    Effect::new(move |_| match test.value().get() {
        Some(Ok(r)) => set_live_effect(Some(r)),
        Some(Err(_)) => set_live_effect(Some(SheetCheckResult::failure(NETWORK_ERROR))),
        None => {}
    });
    let set_live_interval = set_live.clone();
    Effect::new(move |_| match interval.value().get() {
        Some(Ok(r)) if r.ok => {
            set_live_interval(None);
            toasts.push(true, r.message.clone());
            on_changed.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let set_live_toggle = set_live.clone();
    Effect::new(move |_| match toggle.value().get() {
        Some(Ok(r)) if r.ok => {
            set_live_toggle(None);
            toasts.push(true, r.message.clone());
            on_changed.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let (set_live_click, set_live_sync, set_live_edit) = (set_live.clone(), set_live.clone(), set_live.clone());
    let item_edit = item.clone();
    let item_delete = item.clone();
    let item_sync = item.clone();
    let item_detail = item.clone();
    let badge = if is_active {
        view! { <span class="rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300">"Đang bật"</span> }.into_any()
    } else {
        view! { <span class="rounded-full bg-slate-400/15 px-2.5 py-1 text-xs font-medium text-slate-300">"Đã tắt"</span> }.into_any()
    };

    // Dòng "Đồng bộ": thời điểm · tự động/bấm tay + ✔/✖ + câu kết quả (lỗi do khóa của ứng dụng: link sang tab Cài đặt)
    let sync_line = if item.last_sync_at.is_empty() {
        view! { <p class="text-slate-500"><span class="font-medium text-slate-300">"Đồng bộ "</span>"chưa lần nào"</p> }.into_any()
    } else {
        let ok = item.last_sync_ok.unwrap_or(false);
        let (mark, class) = if ok { ("✔", "text-ui-ok") } else { ("✖", "text-ui-danger") };
        let who = if item.last_sync_auto { "tự động" } else { "bấm tay" };
        let result = match shown_message(item.last_sync_ok, &item.last_sync_message, key_error) {
            LineMsg::KeyError => key_error_link().into_any(),
            LineMsg::Plain(text) if ok => view! { <span class=class>{mark}" "{text}</span> }.into_any(),
            LineMsg::Plain(text) => view! {
                <button type="button" class=format!("{class} text-left underline-offset-2 hover:underline") title="Xem chi tiết lỗi" on:click=move |_| on_toggle.run(())>
                    {mark}" "{text}
                </button>
            }
            .into_any(),
        };
        view! {
            <p>
                <span class="font-medium text-slate-300">"Đồng bộ "</span>
                <span class="text-slate-400">{format!("{} · {who} ", item.last_sync_at)}</span>
                {result}
                {(item.fail_streak >= 2).then(|| view! { <span class="text-ui-danger">{format!(" · lỗi {} lần liên tiếp", item.fail_streak)}</span> })}
            </p>
        }
        .into_any()
    };
    // Dòng "Kiểm tra": ✔/✖ + thời điểm, hoặc "chưa lần nào"
    let check_line = match item.last_check_ok {
        Some(ok) => {
            let (mark, class) = if ok { ("✔", "text-ui-ok") } else { ("✖", "text-ui-danger") };
            let result = if ok {
                view! { <span class=class>{mark}</span> }.into_any()
            } else if shown_message(Some(false), "", key_error) == LineMsg::KeyError {
                key_error_link().into_any()
            } else {
                view! { <button type="button" class=class title="Xem chi tiết lỗi" on:click=move |_| on_toggle.run(())>{mark}</button> }.into_any()
            };
            view! {
                <p>
                    <span class="font-medium text-slate-300">"Kiểm tra "</span>
                    {result}
                    <span class="text-slate-400">{format!(" {}", item.last_check_at)}</span>
                </p>
            }
            .into_any()
        }
        None => view! { <p class="text-slate-500"><span class="font-medium text-slate-300">"Kiểm tra "</span>"chưa lần nào"</p> }.into_any(),
    };
    let share_block = share_block_view(share, keys_failed);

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
                    {share_block}
                    <NhanKhopCot item=item.clone() open=open on_toggle=on_toggle key_error=key_error />
                </div>
                <div>
                    {badge}
                    {is_common.then(|| if hai_chieu {
                        view! { <p class="mt-1.5 text-xs text-slate-400" title="Sheet ⇄ app; sửa, xóa trong app chờ duyệt rồi mới ghi lên Sheet">"Hai chiều"</p> }
                    } else {
                        view! { <p class="mt-1.5 text-xs text-slate-400" title="Sheet → app; app không ghi lên Sheet">"Chỉ đọc"</p> }
                    })}
                </div>
                <div class="min-w-0 text-xs text-slate-300">
                    <select
                        aria-label="Tự đồng bộ"
                        class="w-full min-w-0 max-w-full truncate rounded-lg border border-white/10 bg-slate-950/60 px-2.5 py-1.5 text-xs text-white disabled:opacity-60"
                        disabled=move || busy.get() || !is_active
                        on:change=move |ev| {
                            let m = event_target_value(&ev).parse::<i32>().unwrap_or(0);
                            interval.dispatch(m);
                        }
                    >
                        <option value="0" selected=item.sync_interval_minutes.is_none()>"Tắt (chỉ khi bấm Đồng bộ app)"</option>
                        {INTERVAL_CHOICES.iter().map(|m| {
                            let m = *m;
                            view! { <option value=m.to_string() selected=item.sync_interval_minutes == Some(m)>{interval_label(m)}</option> }
                        }).collect_view()}
                    </select>
                    {(!item.next_sync_at.is_empty()).then(|| view! { <p class="mt-1 text-slate-400">"Lần tới " {item.next_sync_at.clone()}</p> })}
                </div>
                <div class="space-y-1 text-xs">
                    {sync_line}
                    {check_line}
                    {move || data_result.get().map(|p| {
                        let class = if !p.ok { "text-ui-danger" } else if p.has_changes() { "text-amber-300" } else { "text-slate-400" };
                        view! { <p class=class data-testid="ket-qua-kiem-tra-du-lieu">{p.check_line()}</p> }
                    })}
                </div>
                <div class="flex items-center gap-2 whitespace-nowrap">
                    <button
                        type="button"
                        class=ROW_PRIMARY_CLASS
                        disabled=move || busy.get()
                        on:click=move |_| { set_live_click(None); test.dispatch(()); }
                    >
                        {move || if test.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra kết nối" }}
                    </button>
                    <button
                        type="button"
                        class=SMALL_BTN_CLASS
                        data-testid="kiem-tra-du-lieu"
                        disabled=move || busy.get() || !is_active
                        title=if is_active { "Đọc Sheet và so với dữ liệu trong app (không ghi gì)" } else { "Bật nguồn trước khi kiểm tra" }
                        on:click=move |_| { data_check.dispatch(()); }
                    >
                        {move || if data_check.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra dữ liệu" }}
                    </button>
                    <button
                        type="button"
                        class=SMALL_BTN_CLASS
                        data-testid="dong-bo-app"
                        disabled=move || busy.get() || !is_active || !app_has_new.get()
                        title=move || {
                            if !is_active { "Bật nguồn trước khi đồng bộ" }
                            else if data_result.with(|r| r.is_none()) { "Bấm \"Kiểm tra dữ liệu\" trước" }
                            else if app_has_new.get() { "Lấy dữ liệu từ Google Sheet vào app: xem trước rồi lưu" }
                            else { "Sheet không có dữ liệu mới" }
                        }
                        on:click=move |_| { set_live_sync(None); on_sync.run(item_sync.clone()) }
                    >
                        "Đồng bộ app"
                    </button>
                    <MenuNguon
                        is_active=is_active
                        busy=busy
                        on_edit=Callback::new(move |_| { set_live_edit(None); on_edit.run(item_edit.clone()) })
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

/// Link đỏ thay câu lỗi của lượt khi khóa của ứng dụng đang lỗi.
fn key_error_link() -> impl IntoView {
    view! {
        <LinkCaiDat
            href=KEYS_TAB_HREF
            label=format!("✖ {KEY_ERROR_TEXT}")
            other=format!("✖ Khóa của ứng dụng bị lỗi — {ASK_ROOT_TEXT}")
            class="text-ui-late-ink underline-offset-2 hover:underline"
            testid="loi-khoa"
        />
    }
}

/// Dòng "Chia sẻ cho (<tên khóa>) ⧉" + email của khóa mà ứng dụng của ô đang dùng (đổi khóa ở tab Cài đặt thì email đổi theo).
fn share_block_view(share: Option<ShareInfo>, keys_failed: bool) -> impl IntoView {
    let inner = match share {
        Some(s) => {
            let email = s.email.clone();
            let toasts = expect_context::<Toasts>();
            view! {
                <div class="flex items-center gap-1">
                    // One text node: the flex gap must not open spaces inside the parentheses
                    <span data-testid="chia-se-khoa">{format!("Chia sẻ cho ({})", s.key_name)}</span>
                    <button
                        type="button"
                        class="min-h-6 whitespace-nowrap rounded-md border border-ui-line-strong bg-ui-surface px-1.5 text-[0.6875rem] text-ui-accent transition hover:bg-ui-chip-soft"
                        aria-label="Chép email"
                        title="Chép email"
                        on:click=move |_| {
                            copy_text(&email, move |ok| {
                                if ok {
                                    toasts.push(true, "Đã chép email");
                                } else {
                                    toasts.push(false, "Không chép được. Hãy chọn email rồi chép bằng tay.");
                                }
                            });
                        }
                    >
                        "⧉"
                    </button>
                </div>
                <div class="break-all font-mono text-[0.6875rem] text-ui-ink" data-testid="chia-se-email">{s.email.clone()}</div>
            }
            .into_any()
        }
        None if keys_failed => view! { <div data-testid="chia-se-khong-doc-duoc">"Chia sẻ cho: không đọc được danh sách khóa"</div> }.into_any(),
        None => view! {
            <div data-testid="chia-se-chua-co-khoa">
                "Chia sẻ cho: chưa có khóa — "
                <LinkCaiDat href=KEYS_TAB_HREF label="thêm ở tab Cài đặt" other="báo admin gốc thêm ở tab Cài đặt" class="text-ui-accent underline" testid="them-khoa" />
            </div>
        }
        .into_any(),
    };
    view! { <div class="mt-0.5 text-xs text-ui-muted" data-testid="chia-se">{inner}</div> }
}
