//! "Thêm database" dialog (mockup `NguonDuLieu_CaiDatKhoa_ThemDatabase`): name, connection address (password masked
//! while the field is not being typed in), box "Kết quả kiểm tra" (tried when the field loses focus), "Lưu và kiểm tra".
//! The address lives only in the `raw` signal of this dialog: browser → server (try, save), never shown again.

use leptos::prelude::*;

use crate::api::databases::{add_database, mask_url, percent, preview_database, size_text, DatabasePreview};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions, DialogSize};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, LABEL, MAIN_BTN, NETWORK_ERROR};
use super::chung::DbCtx;

#[derive(Clone, Debug, PartialEq)]
enum Try {
    Idle,
    Checking,
    Ok(DatabasePreview),
    Failed(String),
}

fn size_line(p: &DatabasePreview) -> String {
    match (p.limit_bytes, percent(p.used_bytes, p.limit_bytes)) {
        (Some(l), Some(pct)) => format!("{} / {} · {pct}%", size_text(p.used_bytes), size_text(l)),
        _ => format!("{} · Không rõ giới hạn", size_text(p.used_bytes)),
    }
}

#[component]
pub(in super::super) fn ThemDb(on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<DbCtx>();
    let name = RwSignal::new(String::new());
    let raw = RwSignal::new(String::new());
    let focused = RwSignal::new(false);
    let tried = RwSignal::new(Try::Idle);
    let last_tried = RwSignal::new(String::new());
    let save_error = RwSignal::new(None::<String>);

    // Late answers are dropped when the address changed meanwhile or the dialog is gone.
    let try_now = move || {
        let Some(text) = raw.try_get_untracked() else { return };
        if text.trim().is_empty() {
            last_tried.try_set(String::new());
            tried.try_set(Try::Idle);
            return;
        }
        if last_tried.try_get_untracked().as_deref() == Some(text.as_str()) {
            return;
        }
        last_tried.try_set(text.clone());
        tried.try_set(Try::Checking);
        leptos::task::spawn_local(async move {
            let result = preview_database(text.clone()).await;
            if raw.try_get_untracked().as_deref() != Some(text.as_str()) {
                return;
            }
            tried.try_set(match result {
                Ok(Ok(p)) => Try::Ok(p),
                Ok(Err(reason)) => Try::Failed(reason),
                Err(_) => Try::Failed(NETWORK_ERROR.to_string()),
            });
        });
    };

    let save = Action::new(move |(n, r): &(String, String)| {
        let (n, r) = (n.clone(), r.clone());
        async move { add_database(n, r).await }
    });
    let pending = save.pending();
    Effect::new(move |_| match save.value().get() {
        Some(Ok(res)) if res.ok => {
            toasts.push(true, res.message);
            raw.set(String::new());
            ctx.rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(res)) => save_error.set(Some(res.message)),
        Some(Err(_)) => save_error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let submit = move || {
        let n = name.get_untracked().trim().to_string();
        let r = raw.get_untracked().trim().to_string();
        if n.is_empty() {
            save_error.set(Some("Nhập tên database.".to_string()));
            return;
        }
        if r.is_empty() {
            save_error.set(Some("Dán địa chỉ kết nối (URL).".to_string()));
            return;
        }
        save_error.set(None);
        save.dispatch((n, r));
    };

    let result_box = move || {
        let row = |k: &'static str, v: String| view! {
            <div class="flex justify-between gap-3"><span class="text-ui-muted">{k}</span><span class="text-right">{v}</span></div>
        };
        match tried.get() {
            Try::Idle => None,
            Try::Checking => Some(view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang kiểm tra kết nối…"</p> }.into_any()),
            Try::Failed(reason) => Some(view! {
                <p class=ERROR_BOX role="alert">{reason}</p>
            }.into_any()),
            Try::Ok(p) => Some(view! {
                <div class="flex flex-col gap-1 rounded-[10px] border border-ui-line bg-ui-chip-soft px-3 py-2.5 text-[0.8125rem]" data-testid="ket-qua-kiem-tra">
                    <b class="mb-0.5">"Kết quả kiểm tra"</b>
                    <div class="flex justify-between gap-3"><span class="text-ui-muted">"Kết nối"</span><span class="font-semibold text-[#1d5e37]">"✔ Kết nối được"</span></div>
                    {row("Máy chủ", p.host.clone())}
                    {row("Nhà cung cấp", p.provider.clone())}
                    {row("Dung lượng", size_line(&p))}
                </div>
            }.into_any()),
        }
    };

    view! {
        <Dialog title="Thêm database" on_close=on_close size=DialogSize::Wide>
            <form class="flex flex-col gap-3.5 px-5 pb-5 pt-4" on:submit=move |ev| { ev.prevent_default(); submit(); }>
                <label class="block">
                    <span class=LABEL>"Tên database " <span class="font-normal text-ui-muted">"(tự đặt, đổi được sau)"</span></span>
                    <input type="text" class=FIELD maxlength="80" autocomplete="off"
                        prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                </label>
                <label class="block">
                    <span class=LABEL>"Địa chỉ kết nối (URL)"</span>
                    <input type="text" class=format!("{FIELD} font-mono !text-xs") autocomplete="off" spellcheck="false"
                        placeholder="postgresql://…"
                        prop:value=move || if focused.get() { raw.get() } else { mask_url(&raw.get()) }
                        on:focus=move |_| focused.set(true)
                        on:blur=move |_| { focused.set(false); try_now(); }
                        on:input=move |ev| { raw.set(event_target_value(&ev)); save_error.set(None); } />
                    <span class="mt-1 block text-xs text-ui-muted">
                        "Dán chuỗi kết nối (connection string) lấy trong trang quản lý của nhà cung cấp database, dạng postgresql://… . Mật khẩu được che khi hiện."
                    </span>
                </label>
                {result_box}
                <div class="flex items-start gap-2 rounded-[10px] bg-ui-accent-bg-soft px-3 py-2.5 text-[0.8125rem] text-ui-accent">
                    <span>
                        "🔒 Sau khi lưu, địa chỉ kết nối (gồm mật khẩu) được cất trong database chính và không hiển thị lại. Database mới chưa có nhóm dữ liệu nào; đưa nhóm sang bằng nút \"Chuyển dữ liệu\"."
                    </span>
                </div>
                <p class=ERROR_BOX class:hidden=move || save_error.get().is_none() role="alert">{move || save_error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=MAIN_BTN disabled=move || pending.get() || name.with(|n| n.trim().is_empty()) || raw.with(|r| r.trim().is_empty())>
                        {move || if pending.get() { "Đang kiểm tra…" } else { "Lưu và kiểm tra" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
