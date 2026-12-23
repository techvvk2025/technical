//! Add / edit dialog of a department: name, short code, description, colour (7 dots).

use leptos::prelude::*;
use crate::api::departments::{create_department, update_department, DepartmentItem};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::bo_loc::palette_with;
use super::chung::{BODY, CANCEL, ERROR, INPUT, LABEL, NETWORK_ERROR, NEW_COLOR, SUBMIT};

/// `item` = None adds a new department.
#[component]
pub(super) fn CuaSoBoPhan(item: Option<DepartmentItem>, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let editing_id = item.as_ref().map(|d| d.id.clone());
    let title = if item.is_some() { "Sửa bộ phận" } else { "Thêm bộ phận" };
    let name = RwSignal::new(item.as_ref().map(|d| d.name.clone()).unwrap_or_default());
    let code = RwSignal::new(item.as_ref().map(|d| d.code.clone()).unwrap_or_default());
    let description = RwSignal::new(item.as_ref().map(|d| d.description.clone()).unwrap_or_default());
    let start_color = item.as_ref().map(|d| d.color.clone()).unwrap_or_else(|| NEW_COLOR.to_string());
    let color = RwSignal::new(start_color.clone());
    let dots = palette_with(&start_color);
    let error = RwSignal::new(None::<String>);
    // Lưu chỉ sáng khi có nội dung mới / thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let is_edit = editing_id.is_some();
    let snap = move || (name.get(), code.get(), description.get(), color.get());
    let goc = untrack(snap);
    let doi = Memo::new(move |_| {
        let now = snap();
        if is_edit { now != goc } else { !now.0.trim().is_empty() }
    });

    let action = Action::new(move |input: &(String, String, String, String)| {
        let (name, code, description, color) = input.clone();
        let id = editing_id.clone();
        async move {
            match id {
                Some(id) => update_department(id, name, code, description, color).await,
                None => create_department(name, code, description, color).await,
            }
        }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let dot_buttons = dots
        .into_iter()
        .map(|c| {
            let (pick, selected, selected_aria, dot_style, label) = (c.clone(), c.clone(), c.clone(), format!("background-color:{c}"), format!("Màu {c}"));
            view! {
                <button
                    type="button"
                    aria-label=label
                    aria-pressed=move || if color.get() == selected_aria { "true" } else { "false" }
                    class=move || if color.get() == selected {
                        "size-[1.875rem] rounded-full border-[3px] border-ui-ink"
                    } else {
                        "size-[1.875rem] rounded-full border-2 border-ui-surface shadow-[0_0_0_1px_#d5d3cc]"
                    }
                    style=dot_style
                    on:click=move |_| color.set(pick.clone())
                ></button>
            }
        })
        .collect_view();

    view! {
        <Dialog title=title on_close=on_close>
            <form
                class=BODY
                on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    error.set(None);
                    action.dispatch((name.get(), code.get(), description.get(), color.get()));
                }
            >
                <label class=LABEL>
                    "Tên bộ phận"
                    <input type="text" class=INPUT prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                </label>
                <label class=LABEL>
                    "Mã ngắn"
                    <input type="text" class=INPUT prop:value=move || code.get() on:input=move |ev| code.set(event_target_value(&ev)) />
                </label>
                <label class=LABEL>
                    "Mô tả"
                    <input type="text" class=INPUT prop:value=move || description.get() on:input=move |ev| description.set(event_target_value(&ev)) />
                </label>
                <div class=LABEL>
                    "Màu"
                    <div role="group" aria-label="Màu" class="flex flex-wrap gap-2.5 py-1">{dot_buttons}</div>
                </div>
                <p class=ERROR class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
