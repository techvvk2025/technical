//! "Xóa lần sửa chữa" confirmation dialog (3a): shows which row (ID, name, date) before deleting it. Only rows added by
//! hand reach it (the table shows no Delete button for Sheet rows and tickets; the server refuses them too). A plain component.

use leptos::prelude::*;

use crate::api::repair_history::{delete_repair_entry, RepairHistoryItem};
use crate::browser::scroll_into_view;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};

#[component]
pub fn XoaLanSuaChua(item: RepairHistoryItem, on_close: Callback<()>, on_deleted: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_repair_entry(id).await }
    });
    let pending = action.pending();
    let show_error = move |message: String| {
        toasts.push(false, message.clone());
        error.set(Some(message));
        set_timeout(|| scroll_into_view(".fixed p[role=alert]:not(.hidden)"), std::time::Duration::from_millis(50));
    };
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_deleted.run(());
        }
        Some(Ok(r)) => show_error(r.message),
        Some(Err(_)) => show_error("Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
        None => {}
    });

    view! {
        <Dialog title="Xóa lần sửa chữa" on_close=on_close narrow=true>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4">
                <div class="rounded-[10px] border border-ui-line bg-ui-chip-soft px-3.5 py-3">
                    <div class="font-mono text-sm font-semibold text-ui-accent">{item.code.clone()}</div>
                    <div class="mt-0.5 text-sm">{item.name.clone()}</div>
                    <div class="mt-1 text-xs text-ui-muted">{format!("Ngày ghi nhận {}", item.recorded_on)}</div>
                </div>
                <p class="m-0 text-sm text-ui-ink-2">
                    "Xóa dòng này khỏi Lịch sử sửa chữa? Không hoàn tác được."
                </p>
                <p
                    class="m-0 rounded-lg bg-ui-late-bg px-3.5 py-2.5 text-sm text-ui-late-ink"
                    class:hidden=move || error.get().is_none()
                    role="alert"
                >
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button
                        type="button"
                        class="h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink-3 hover:bg-ui-chip-soft"
                        on:click=move |_| on_close.run(())
                    >
                        "Hủy"
                    </button>
                    <button
                        type="button"
                        data-main=""
                        class="h-10 rounded-[10px] bg-ui-danger px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60"
                        disabled=move || pending.get()
                        on:click=move |_| {
                            error.set(None);
                            action.dispatch(());
                        }
                    >
                        {move || if pending.get() { "Đang xóa..." } else { "Xóa" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
