//! "Đang chuyển dữ liệu" (mockup `…_DangChuyen`, phone `MNguonDuLieu_…_DangChuyen`: only the "Đóng" button, no ×) and
//! the error box "Chuyển dữ liệu … không thành công" (mockup `…_ChuyenLoi`). The box asks the server every 2 s;
//! closing it does not stop the move (the row of the group in section D shows the progress).

use leptos::prelude::*;

use crate::api::databases::{data_transfer_status, reopen_phrase, retry_data_transfer, DataGroupItem, TransferView};
use crate::browser::copy_text;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, MAIN_BTN, NETWORK_ERROR};
use super::super::database::DbCtx;
use super::buoc::steps;
use super::GroupsCtx;

pub(super) const POLL_MS: u64 = 2000;

/// Runs `f` every `ms` milliseconds while the calling component lives (browser only).
pub(super) fn every(ms: u64, f: impl Fn() + 'static) {
    let f = std::rc::Rc::new(f);
    Effect::new(move |_| {
        let f = f.clone();
        if let Ok(handle) = set_interval_with_handle(move || f(), std::time::Duration::from_millis(ms)) {
            on_cleanup(move || handle.clear());
        }
    });
}

fn bar(pct: u8) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1" data-testid="tien-do">
            <span class="text-[0.8125rem] font-semibold">{format!("Tiến độ · {pct}%")}</span>
            <div class="h-2 overflow-hidden rounded-full bg-ui-chip">
                <div class="h-full rounded-full bg-ui-accent-2" style=format!("width: {pct}%")></div>
            </div>
        </div>
    }
}

#[component]
pub(in super::super) fn DangChuyen(item: DataGroupItem, on_close: Callback<()>, on_failed: Callback<DataGroupItem>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let groups = expect_context::<GroupsCtx>();
    let dbs = expect_context::<DbCtx>();
    let state = RwSignal::new(item.transfer.clone().filter(|t| t.status == "running"));
    let code = item.code.clone();
    let poll = Action::new(move |_: &()| {
        let code = code.clone();
        async move { data_transfer_status(code).await }
    });
    poll.dispatch(());
    every(POLL_MS, move || {
        if !poll.pending().get_untracked() {
            poll.dispatch(());
        }
    });
    let failed_item = item.clone();
    Effect::new(move |_| {
        if let Some(Ok(Some(t))) = poll.value().get() {
            match t.status.as_str() {
                "done" => {
                    toasts.push(true, format!("Đã chuyển nhóm {} sang {}.", failed_item.name, t.to_name));
                    groups.rev.update(|n| *n += 1);
                    dbs.rev.update(|n| *n += 1);
                    on_close.run(());
                }
                "failed" => {
                    groups.rev.update(|n| *n += 1);
                    let mut it = failed_item.clone();
                    it.transfer = Some(t);
                    on_failed.run(it);
                }
                _ => state.set(Some(t)),
            }
        }
    });
    let name = item.name.clone();
    let app = item.app.clone();
    view! {
        <Dialog title=format!("Đang chuyển dữ liệu \"{}\"", item.name) on_close=on_close no_x=true>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4 text-sm" data-testid="hop-dang-chuyen">
                {move || match state.get() {
                    Some(t) => view! {
                        <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("{} → {} · bắt đầu {}", t.from_name, t.to_name, t.started_at)}</p>
                        {bar(t.percent())}
                        <div class="flex flex-col gap-1">
                            <span class="text-[0.8125rem] font-semibold">"Các bước"</span>
                            {steps(&t, &name)}
                        </div>
                    }.into_any(),
                    None => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang đọc tiến độ…"</p> }.into_any(),
                }}
                <div class="flex items-start gap-2 rounded-[10px] bg-ui-warn-bg px-3 py-2.5 text-[0.8125rem] text-ui-warn-ink">
                    <span>
                        "⚠ " {app.clone()} " " <b>"đang chỉ xem"</b>
                        " cho đến khi chuyển xong. Đóng hộp này thì việc chuyển vẫn chạy; tiến độ hiện ở dòng "
                        {item.name.clone()} " trong mục \"D. Cài đặt database cho dữ liệu\"."
                    </span>
                </div>
                <div class="flex justify-end">
                    <button type="button" data-main="" class=format!("{MAIN_BTN} w-full md:w-auto") on:click=move |_| on_close.run(())>"Đóng"</button>
                </div>
            </div>
        </Dialog>
    }
}

/// Text put on the clipboard by "Chép thông tin lỗi" (no address, only names, steps and the lookup code).
fn error_report(item: &DataGroupItem, t: &TransferView) -> String {
    format!(
        "Chuyển dữ liệu không thành công\nNhóm: {} (mã {})\n{} → {}\nBắt đầu: {} · Dừng: {}\nBước: {} · lần {}\nLỗi: {}\nMã tra cứu: {}",
        item.name, item.code, t.from_name, t.to_name, t.started_at, t.finished_at, t.step, t.attempt, t.error_text, t.error_code
    )
}

#[component]
pub(in super::super) fn ChuyenLoi(item: DataGroupItem, on_close: Callback<()>, on_retried: Callback<DataGroupItem>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let groups = expect_context::<GroupsCtx>();
    let Some(t) = item.transfer.clone() else {
        return ().into_any();
    };
    let error = RwSignal::new(None::<String>);
    let code = item.code.clone();
    let retry = Action::new(move |_: &()| {
        let code = code.clone();
        async move { retry_data_transfer(code).await }
    });
    let pending = retry.pending();
    let retried = item.clone();
    Effect::new(move |_| match retry.value().get() {
        Some(Ok(r)) if r.ok => {
            groups.rev.update(|n| *n += 1);
            let mut it = retried.clone();
            it.transfer = None;
            on_retried.run(it);
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let end = t.finished_at.rsplit(' ').next().unwrap_or_default().to_string();
    let copy_part = if !t.target_ready {
        format!("Chưa chép gì sang {}.", t.to_name)
    } else if t.cleaned {
        format!("Bản chép dở trên {} đã được xóa.", t.to_name)
    } else {
        format!("Bản chép dở trên {} chưa xóa được; bấm Thử lại thì app xóa nó trước khi chép.", t.to_name)
    };
    let report = error_report(&item, &t);
    view! {
        <Dialog title=format!("✖ Chuyển dữ liệu \"{}\" không thành công", item.name) on_close=on_close>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4 text-sm" data-testid="hop-chuyen-loi">
                <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("{} → {} · {} – {end}", t.from_name, t.to_name, t.started_at)}</p>
                <div class="flex flex-col gap-1">
                    <span class="text-[0.8125rem] font-semibold">"Các bước"</span>
                    {steps(&t, &item.name)}
                </div>
                <div class="rounded-[10px] bg-ui-chip-soft px-3 py-2.5 text-[0.8125rem] text-ui-ink-2" data-testid="ket-qua-loi">
                    <b>"Kết quả: "</b>
                    {format!("nhóm {} vẫn ở ", item.name)} <b>{t.from_name.clone()}</b>
                    {format!(
                        ", dữ liệu không đổi. {} đã mở lại: {}. {copy_part} Bấm Thử lại thì app chép lại từ đầu thêm 3 lần nữa. Mã tra cứu ",
                        item.app, reopen_phrase(&item.code)
                    )}
                    <code class="font-mono font-semibold" data-testid="ma-tra-cuu">{t.error_code.clone()}</code>
                    " — gửi cho người sửa code nếu thử lại vẫn lỗi."
                </div>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <div class="flex flex-col gap-2 md:flex-row md:items-center md:justify-between">
                    <button type="button" class="self-start text-[0.8125rem] text-ui-accent underline"
                        on:click=move |_| {
                            copy_text(&report, move |ok| {
                                if ok { toasts.push(true, "Đã chép thông tin lỗi") } else { toasts.push(false, "Không chép được. Hãy chọn chữ rồi chép bằng tay.") }
                            });
                        }>
                        "Chép thông tin lỗi"
                    </button>
                    <DialogActions>
                        <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Đóng"</button>
                        <button type="button" data-main="" class=MAIN_BTN disabled=move || pending.get()
                            on:click=move |_| { error.set(None); retry.dispatch(()); }>
                            {move || if pending.get() { "Đang bắt đầu…" } else { "Thử lại" }}
                        </button>
                    </DialogActions>
                </div>
            </div>
        </Dialog>
    }
    .into_any()
}
