//! Confirmation box "Xóa bộ phận?" (only offered for a department with no members; the server checks again).

use leptos::prelude::*;
use crate::api::departments::{delete_department, DepartmentItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::chung::{TheBoPhan, BODY, CANCEL, DANGER, ERROR, NETWORK_ERROR};

#[component]
pub(super) fn CuaSoXoaBoPhan(item: DepartmentItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_department(id).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    view! {
        <Dialog title="Xóa bộ phận?" on_close=on_close narrow=true>
            <div class=BODY>
                <TheBoPhan item=item />
                <p class="m-0 text-[0.8125rem] text-ui-ink-2">"Không hoàn tác."</p>
                <p class=ERROR class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=DANGER disabled=move || pending.get() on:click=move |_| { action.dispatch(()); }>
                        {move || if pending.get() { "Đang xóa…" } else { "Xóa" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
