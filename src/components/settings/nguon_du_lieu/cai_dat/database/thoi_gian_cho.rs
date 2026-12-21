//! "Sửa thời gian chờ" dialog (narrow, one number): how long "Kiểm tra" and the size scan wait for this database.

use leptos::prelude::*;

use crate::api::databases::{set_database_timeout, DatabaseItem, MAX_TIMEOUT_SECS, MIN_TIMEOUT_SECS};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, LABEL, MAIN_BTN, NETWORK_ERROR};
use super::chung::DbCtx;

/// Typed text → seconds in range, or the sentence to show (same rule as the server).
fn parse(text: &str) -> Result<i32, String> {
    match text.trim().parse::<i32>() {
        Ok(n) if (MIN_TIMEOUT_SECS..=MAX_TIMEOUT_SECS).contains(&n) => Ok(n),
        _ => Err(format!("Nhập số giây từ {MIN_TIMEOUT_SECS} đến {MAX_TIMEOUT_SECS}.")),
    }
}

#[component]
pub(in super::super) fn ThoiGianCho(item: DatabaseItem, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<DbCtx>();
    let value = RwSignal::new(item.timeout_secs.to_string());
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let goc = item.timeout_secs.to_string();
    let doi = Memo::new(move |_| value.get().trim() != goc);
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |secs: &i32| {
        let (id, secs) = (id.clone(), *secs);
        async move { set_database_timeout(id, secs).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            ctx.rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let submit = move || {
        let Some(text) = value.try_get_untracked() else { return };
        match parse(&text) {
            Ok(n) => {
                error.set(None);
                action.dispatch(n);
            }
            Err(e) => error.set(Some(e)),
        }
    };
    view! {
        <Dialog title=format!("Thời gian chờ: {}", item.name) on_close=on_close narrow=true>
            <form novalidate class="flex flex-col gap-3.5 px-5 pb-5 pt-4" on:submit=move |ev| { ev.prevent_default(); submit(); }>
                <label class="block">
                    <span class=LABEL>"Thời gian chờ kết nối (giây)"</span>
                    <input type="number" inputmode="numeric" class=FIELD
                        min=MIN_TIMEOUT_SECS max=MAX_TIMEOUT_SECS step="1"
                        prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) />
                    <span class="mt-1 block text-xs text-ui-muted">
                        {format!("Từ {MIN_TIMEOUT_SECS} đến {MAX_TIMEOUT_SECS} giây, mặc định 15. Dùng cho nút \"Kiểm tra\" và lúc quét dung lượng. Database ngủ (như Neon gói miễn phí) cần vài giây để thức dậy; hay báo \"không trả lời\" thì tăng số này.")}
                    </span>
                </label>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=MAIN_BTN disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn typed_seconds() {
        assert_eq!(parse(" 30 "), Ok(30));
        assert!(parse("4").is_err() && parse("121").is_err() && parse("abc").is_err() && parse("").is_err());
    }
}
