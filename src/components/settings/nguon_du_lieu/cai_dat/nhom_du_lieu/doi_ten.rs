//! "Đổi tên nhóm dữ liệu" dialog (✎ of section D): shows the fixed group code and its tables, one name field,
//! "Về tên gốc" when renamed. A rename also changes the chips of section C, so both lists are reloaded.

use leptos::prelude::*;

use crate::api::databases::{rename_data_group, DataGroupItem, GROUP_NAME_MAX};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::super::chung::{CANCEL_BTN, ERROR_BOX, FIELD, LABEL, MAIN_BTN, NETWORK_ERROR};
use super::super::database::DbCtx;
use super::GroupsCtx;

#[component]
pub(in super::super) fn DoiTenNhom(item: DataGroupItem, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let groups = expect_context::<GroupsCtx>();
    let dbs = expect_context::<DbCtx>();
    let name = RwSignal::new(item.name.clone());
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let goc = item.name.trim().to_string();
    let doi = Memo::new(move |_| name.get().trim() != goc);
    let error = RwSignal::new(None::<String>);
    let code = item.code.clone();
    let action = Action::new(move |new_name: &String| {
        let (code, new_name) = (code.clone(), new_name.clone());
        async move { rename_data_group(code, new_name).await }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            groups.rev.update(|n| *n += 1);
            dbs.rev.update(|n| *n += 1);
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let submit = move |value: String| {
        let value = value.trim().to_string();
        if value.is_empty() {
            error.set(Some("Tên nhóm không được để trống.".to_string()));
            return;
        }
        error.set(None);
        action.dispatch(value);
    };
    let renamed = item.name != item.default_name;
    let default_name = item.default_name.clone();
    let tables = if item.tables.is_empty() { "chưa có bảng".to_string() } else { item.tables.join(", ") };
    view! {
        <Dialog title="Đổi tên nhóm dữ liệu" on_close=on_close narrow=true>
            <form novalidate class="flex flex-col gap-3.5 px-5 pb-5 pt-4"
                on:submit=move |ev| { ev.prevent_default(); if let Some(v) = name.try_get_untracked() { submit(v); } }>
                <div class="flex flex-col gap-1 rounded-[10px] bg-ui-chip-soft px-3 py-2 text-xs text-ui-ink" data-testid="nhom-ma">
                    <span>"Mã nhóm: " <code class="font-mono">{item.code.clone()}</code> " (cố định, dùng để tra trong code và read.md)"</span>
                    <span>"Bảng: " <code class="break-all font-mono">{tables}</code></span>
                    <span>"Tên gốc: " {item.default_name.clone()}</span>
                </div>
                <label class="block">
                    <span class=LABEL>"Tên nhóm"</span>
                    <input type="text" class=FIELD maxlength=GROUP_NAME_MAX.to_string() autocomplete="off"
                        prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                </label>
                <p class=ERROR_BOX class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <DialogActions>
                    <button type="button" class=CANCEL_BTN on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=MAIN_BTN disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu" }}
                    </button>
                </DialogActions>
                {renamed.then(|| view! {
                    <button type="button" class="self-start text-[0.8125rem] text-ui-accent underline disabled:opacity-60" disabled=move || pending.get()
                        on:click=move |_| submit(default_name.clone())>
                        "Về tên gốc"
                    </button>
                })}
            </form>
        </Dialog>
    }
}
