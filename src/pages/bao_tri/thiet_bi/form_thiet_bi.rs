//! Add / Edit equipment dialog (layout of the spec: two boxes per row, Edit shows "Thiết bị A0004" instead of the ID box).
//! Created only when the dialog opens, so every opening is a fresh form.

use leptos::prelude::*;

use crate::api::equipment::{create_equipment, update_equipment, EquipmentInput};
use crate::api::validate::{check_code, check_name};
use crate::components::toast::Toasts;
use crate::components::ui::dialog::{Dialog, DialogActions};

#[derive(Clone, Debug, PartialEq)]
pub enum FormMode {
    Create,
    /// `version` is the record version when the dialog opened, so the server notices a concurrent edit.
    Edit { id: String, version: i64 },
}

pub const FREQUENCIES: [&str; 4] = ["1 tháng", "3 tháng", "6 tháng", "1 năm"];

const LABEL: &str = "mb-1 block text-[0.8125rem] text-ui-ink-3";
const FIELD: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink focus:border-ui-accent-2 focus:outline-none";

/// One `<select>` option list: the chosen value is kept even when it is not in `values`.
fn select_options(values: Vec<String>, initial: &str, chosen: RwSignal<String>) -> impl IntoView {
    let mut values = values;
    if !initial.is_empty() && !values.iter().any(|v| v == initial) {
        values.push(initial.to_string());
    }
    values
        .into_iter()
        .map(|v| {
            let text = v.clone();
            let current = v.clone();
            view! { <option value=v selected=move || chosen.get() == current>{text}</option> }
        })
        .collect_view()
}

#[component]
pub fn FormThietBi(
    mode: FormMode,
    initial: EquipmentInput,
    groups: Vec<String>,
    types: Vec<String>,
    on_close: Callback<()>,
    /// Called after a successful save with the device code.
    on_saved: Callback<String>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let editing = matches!(mode, FormMode::Edit { .. });

    let code = RwSignal::new(initial.code.clone());
    let name = RwSignal::new(initial.name.clone());
    let group = RwSignal::new(initial.group.clone());
    let type_label = RwSignal::new(initial.type_label.clone());
    let location = RwSignal::new(initial.location.clone());
    let model_code = RwSignal::new(initial.model_code.clone());
    let frequency = RwSignal::new(initial.frequency_label.clone());
    let error = RwSignal::new(None::<String>);
    // Nút lưu chỉ sáng khi có nội dung mới / thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let snap = move || (code.get(), name.get(), group.get(), type_label.get(), location.get(), model_code.get(), frequency.get());
    let goc = untrack(snap);
    let doi = Memo::new(move |_| {
        let now = snap();
        if editing { now != goc } else { !now.1.trim().is_empty() }
    });

    let action = Action::new(move |input: &EquipmentInput| {
        let input = input.clone();
        let mode = mode.clone();
        async move {
            match mode {
                FormMode::Create => create_equipment(input).await,
                FormMode::Edit { id, version } => update_equipment(id, version, input).await,
            }
        }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_saved.run(r.code.clone());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);

        if !editing {
            if let Err(m) = check_code(&code.get().trim().to_uppercase()) {
                error.set(Some(m));
                return;
            }
        }
        if let Err(m) = check_name(&name.get()) {
            error.set(Some(m));
            return;
        }
        if group.get().is_empty() {
            error.set(Some("Hãy chọn nhóm thiết bị.".to_string()));
            return;
        }
        if type_label.get().trim().is_empty() {
            error.set(Some("Hãy chọn loại thiết bị.".to_string()));
            return;
        }
        action.dispatch(EquipmentInput {
            code: code.get(),
            name: name.get(),
            group: group.get(),
            type_label: type_label.get(),
            location: location.get(),
            model_code: model_code.get(),
            frequency_label: frequency.get(),
        });
    };

    let no_types = types.is_empty();
    let group_options = select_options(groups, &initial.group, group);
    let type_options = select_options(types, &initial.type_label, type_label);
    let frequency_options =
        select_options(FREQUENCIES.iter().map(|s| s.to_string()).collect(), &initial.frequency_label, frequency);

    let title = if editing { "Sửa thiết bị" } else { "Thêm thiết bị" };
    let submit_label = if editing { "Lưu thay đổi" } else { "Thêm thiết bị" };
    let fixed_code = code.get_untracked();

    view! {
        <Dialog title=title on_close=on_close>
            <form class="flex flex-col gap-3 px-5 pb-5 pt-4" on:submit=on_submit>
                {editing
                    .then(|| {
                        view! {
                            <p class="m-0 text-[0.8125rem] text-ui-muted">
                                "Thiết bị " <b class="font-mono text-ui-accent">{fixed_code}</b>
                            </p>
                        }
                    })}
                // Row 1: Add = ID | Name; Edit = Name alone
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    {(!editing)
                        .then(|| {
                            view! {
                                <label class="block">
                                    <span class=LABEL>"Mã thiết bị (ID)"</span>
                                    <input
                                        class=FIELD
                                        type="text"
                                        placeholder="Ví dụ: A0031"
                                        prop:value=move || code.get()
                                        on:input=move |ev| code.set(event_target_value(&ev))
                                    />
                                </label>
                            }
                        })}
                    <label class=if editing { "block sm:col-span-2" } else { "block" }>
                        <span class=LABEL>"Tên thiết bị"</span>
                        <input
                            class=FIELD
                            type="text"
                            prop:value=move || name.get()
                            on:input=move |ev| name.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <label class="block">
                        <span class=LABEL>"Nhóm thiết bị"</span>
                        <select class=FIELD on:change=move |ev| group.set(event_target_value(&ev))>
                            <option value="" selected=move || group.get().is_empty()>"— Chọn nhóm —"</option>
                            {group_options}
                        </select>
                    </label>
                    <label class="block">
                        <span class=LABEL>"Loại"</span>
                        <select class=FIELD on:change=move |ev| type_label.set(event_target_value(&ev))>
                            <option value="" selected=move || type_label.get().is_empty()>"— Chọn loại —"</option>
                            {type_options}
                        </select>
                        {no_types
                            .then(|| {
                                view! {
                                    <p class="m-0 mt-1 text-xs text-ui-muted">
                                        "Chưa có Loại nào — thêm Loại trên Google Sheet rồi đồng bộ."
                                    </p>
                                }
                            })}
                    </label>
                </div>
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <label class="block">
                        <span class=LABEL>"Vị trí (không bắt buộc)"</span>
                        <input
                            class=FIELD
                            type="text"
                            prop:value=move || location.get()
                            on:input=move |ev| location.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="block">
                        <span class=LABEL>"Mã tài sản (không bắt buộc)"</span>
                        <input
                            class=FIELD
                            type="text"
                            prop:value=move || model_code.get()
                            on:input=move |ev| model_code.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <label class="block">
                    <span class=LABEL>"Tần suất bảo trì"</span>
                    <select class=FIELD on:change=move |ev| frequency.set(event_target_value(&ev))>
                        {frequency_options}
                    </select>
                </label>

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
                        type="submit"
                        data-main=""
                        class="h-10 rounded-[10px] bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60"
                        disabled=move || pending.get() || !doi.get()
                    >
                        {move || if pending.get() { "Đang lưu..." } else { submit_label }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
