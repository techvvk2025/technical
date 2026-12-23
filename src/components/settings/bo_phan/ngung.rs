//! Confirmation box "Ngừng bộ phận?" (and its twin "Bật lại bộ phận?").

use leptos::prelude::*;
use crate::api::departments::{set_department_active, DepartmentItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::chung::{TheBoPhan, BODY, CANCEL, DANGER, ERROR, NETWORK_ERROR, SUBMIT};

/// `active` = the department is in use now, so the box stops it; false = the box turns it back on.
#[component]
pub(super) fn CuaSoNgungBoPhan(item: DepartmentItem, active: bool, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { set_department_active(id, !active).await }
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
    let (title, text, button, button_class) = if active {
        ("Ngừng bộ phận?", "Không chọn được bộ phận này cho tài khoản mới. Thành viên hiện có vẫn giữ.", "Ngừng", DANGER)
    } else {
        ("Bật lại bộ phận?", "Chọn lại được cho tài khoản mới.", "Bật lại", SUBMIT)
    };
    view! {
        <Dialog title=title on_close=on_close narrow=true>
            <div class=BODY>
                <TheBoPhan item=item />
                <p class="m-0 text-[0.8125rem] text-ui-ink-2">{text}</p>
                <p class=ERROR class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=button_class disabled=move || pending.get() on:click=move |_| { action.dispatch(()); }>
                        {move || if pending.get() { "Đang xử lý…" } else { button }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
