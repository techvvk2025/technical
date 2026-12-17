//! "Ẩn thiết bị này?" confirmation dialog: shows which device (ID, name, group · type · location) before hiding it.

use leptos::prelude::*;

use crate::api::equipment::hide_equipment;
use crate::components::toast::Toasts;
use crate::components::ui::dialog::{Dialog, DialogActions};

#[component]
pub fn AnThietBi(
    id: String,
    version: i64,
    code: String,
    name: String,
    group_name: String,
    type_label: Option<String>,
    location: Option<String>,
    on_close: Callback<()>,
    /// Called after the device was hidden.
    on_hidden: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { hide_equipment(id, version).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_hidden.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    // "NHÓM · LOẠI · Vị trí" without the empty parts
    let summary = [Some(group_name), type_label, location]
        .into_iter()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" · ");

    view! {
        <Dialog title="Ẩn thiết bị này?" on_close=on_close narrow=true>
            <div class="flex flex-col gap-3.5 px-5 pb-5 pt-4">
                <div class="rounded-[10px] border border-ui-line bg-ui-chip-soft px-3.5 py-3">
                    <div class="font-mono text-sm font-semibold text-ui-accent">{code}</div>
                    <div class="text-sm">{name}</div>
                    <div class="text-xs text-ui-muted">{summary}</div>
                </div>
                <p class="m-0 text-sm text-ui-ink-2">
                    "Thiết bị sẽ không còn hiện trong danh sách và các thống kê. Kế hoạch, lịch và lịch sử của thiết bị vẫn được giữ lại trong hệ thống."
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
                        {move || if pending.get() { "Đang ẩn..." } else { "Ẩn thiết bị" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
