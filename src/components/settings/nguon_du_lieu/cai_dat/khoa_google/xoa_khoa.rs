//! "Xóa khóa" confirmation (mockup `_Xoa`): email, the apps that will move to the Default key, the sharing warning.

use leptos::prelude::*;

use crate::api::google_keys::delete_google_key;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions, DialogSize};
use super::super::chung::{APP_CHIP, CANCEL_BTN, DANGER_BTN, DeleteTarget, ERROR_BOX, KeysCtx, NETWORK_ERROR, app_labels, apps_phrase};

#[component]
pub(in super::super) fn XoaKhoa(target: DeleteTarget, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let error = RwSignal::new(None::<String>);
    let DeleteTarget { item, default_key } = target;
    let labels = app_labels(&item.apps);
    let id = item.id.clone();
    let name = item.name.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_google_key(id).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, format!("Đã xóa khóa {name}"));
            ctx.keys_rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let moved = (!labels.is_empty()).then(|| {
        let default_name = default_key.as_ref().map(|k| k.name.clone()).unwrap_or_default();
        let default_email = default_key.as_ref().map(|k| k.email.clone()).unwrap_or_default();
        let phrase = apps_phrase(labels.len());
        view! {
            <div class="flex flex-col gap-1.5">
                <span class="text-[0.8125rem] font-semibold">{format!("Ứng dụng đang dùng khóa này sẽ chuyển sang khóa Mặc định ({default_name}):")}</span>
                <div class="flex flex-wrap gap-1.5">
                    {labels.iter().map(|l| view! { <span class=APP_CHIP>{*l}</span> }).collect_view()}
                </div>
            </div>
            <div class="flex items-start gap-2 rounded-[10px] bg-ui-warn-bg px-3 py-2.5 text-[0.8125rem] text-ui-warn-ink">
                <span>
                    {format!("⚠ Các Google Sheet / thư mục Drive của {phrase} phải được chia sẻ cho ")}
                    <span class="break-all font-mono text-xs">{default_email}</span>
                    ", nếu không sẽ không đọc, ghi được."
                </span>
            </div>
        }
    });
    view! {
        <Dialog title=format!("Xóa khóa \"{}\"?", item.name) on_close=on_close size=DialogSize::Medium>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-sm">
                <div>"Email: " <span class="break-all font-mono text-xs">{item.email.clone()}</span></div>
                {moved}
                <p class="m-0 text-xs text-ui-muted">
                    "Khóa bị xóa khỏi app, không lấy lại được. Khóa trên Google Cloud vẫn còn — xóa ở đó nếu không dùng nữa."
                </p>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-main=""
                        class=DANGER_BTN
                        disabled=move || pending.get()
                        on:click=move |_| {
                            error.set(None);
                            action.dispatch(());
                        }
                    >
                        {move || if pending.get() { "Đang xóa…" } else { "Xóa khóa" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
