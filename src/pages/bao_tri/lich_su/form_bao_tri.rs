//! "Bảo trì thiết bị" dialog: add one maintenance entry by hand. The device must come from the list (DevicePicker),
//! the name is filled in read-only, the date is a `DateInput` (dd/mm/yyyy). Checks run in the browser first; the
//! server checks again. A plain component: the caller loads the device list and passes it in.

use leptos::prelude::*;

use crate::api::history::add_history_entry;
use crate::browser::scroll_into_view;
use crate::components::toast::Toasts;
use crate::components::ui::day::parse_iso;
use crate::components::ui::{DateInput, DeviceChoice, DevicePicker, Dialog};

const LABEL: &str = "flex flex-col gap-1 text-[13px] text-ui-ink-3";
const INPUT: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink";
const TEXTAREA: &str = "w-full resize-y rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-sm text-ui-ink";
const CANCEL: &str = "h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink-3 hover:bg-ui-chip-soft";
const SUBMIT: &str = "h-10 rounded-[10px] bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
const ERROR: &str = "m-0 rounded-lg bg-ui-late-bg px-3.5 py-2.5 text-sm text-ui-late-ink";

/// First problem of the form, in the order of AC-13; `None` = ready to send. `date` and `today` are ISO.
pub(super) fn check_form(has_device: bool, date: &str, today: Option<&str>) -> Option<String> {
    if !has_device {
        return Some("Hãy chọn thiết bị trong danh sách.".to_string());
    }
    let Some(day) = parse_iso(date) else {
        return Some("Ngày bảo trì không hợp lệ, nhập dạng ngày/tháng/năm.".to_string());
    };
    if let Some(t) = today.and_then(parse_iso) {
        if day > t {
            return Some(format!("Ngày bảo trì ({}) không được sau hôm nay ({}).", day.dmy(), t.dmy()));
        }
    }
    None
}

/// Same frame while the device list loads: the picker is disabled and so is the Add button.
#[component]
pub fn FormBaoTriDangTai(on_close: Callback<()>) -> impl IntoView {
    view! {
        <Dialog title="Bảo trì thiết bị" on_close=on_close>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4">
                <label class=LABEL>
                    <span>"Thiết bị (ID)"</span>
                    <DevicePicker devices=Vec::new() chosen=RwSignal::new(None) loading=true />
                </label>
                <div class="flex justify-end gap-2 pt-1">
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=SUBMIT disabled=true>"Thêm"</button>
                </div>
            </div>
        </Dialog>
    }
}

#[component]
pub fn FormBaoTri(
    devices: Vec<DeviceChoice>,
    /// The device list could not be loaded.
    load_failed: bool,
    /// Today (server clock), ISO yyyy-mm-dd: default date and the latest allowed date.
    today: Option<String>,
    on_close: Callback<()>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let chosen = RwSignal::new(None::<DeviceChoice>);
    let device_bad = RwSignal::new(false);
    let date = RwSignal::new(today.clone().unwrap_or_default());
    let date_bad = RwSignal::new(false);
    let form = RwSignal::new(String::new());
    let content = RwSignal::new(String::new());
    let by = RwSignal::new(String::new());
    let helper = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let error = RwSignal::new(load_failed.then(|| "Không tải được danh sách thiết bị. Đóng hộp rồi mở lại.".to_string()));

    type Input = (String, String, String, String, String, String, String);
    let action = Action::new(move |input: &Input| {
        let (code, date, form, content, by, helper, note) = input.clone();
        async move { add_history_entry(code, date, form, content, by, helper, note).await }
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
            on_saved.run(());
        }
        Some(Ok(r)) => show_error(r.message),
        Some(Err(_)) => show_error("Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        let device = chosen.get_untracked();
        if let Some(problem) = check_form(device.is_some(), &date.get_untracked(), today.as_deref()) {
            error.set(Some(problem));
            return;
        }
        if let Some(d) = device {
            action.dispatch((
                d.code,
                date.get_untracked(),
                form.get_untracked(),
                content.get_untracked(),
                by.get_untracked(),
                helper.get_untracked(),
                note.get_untracked(),
            ));
        }
    };

    view! {
        <Dialog title="Bảo trì thiết bị" on_close=on_close>
            <form class="flex flex-col gap-3 px-5 pb-5 pt-4" on:submit=on_submit novalidate=true>
                <div class=LABEL>
                    <label for="bt-thiet-bi">"Thiết bị (ID)"</label>
                    <DevicePicker devices=devices chosen=chosen invalid=device_bad id="bt-thiet-bi" />
                    <span id="bt-thiet-bi-err" class="text-xs text-ui-late-ink" class:hidden=move || !device_bad.get()>
                        "Chỉ chọn được thiết bị có trong danh sách."
                    </span>
                    <span class="text-xs text-ui-muted" class:hidden=move || device_bad.get()>
                        "Gõ để tìm, chỉ chọn được thiết bị có trong danh sách."
                    </span>
                </div>
                <label class=LABEL>
                    <span>"Tên thiết bị"</span>
                    <input
                        type="text"
                        readonly=true
                        tabindex="-1"
                        class=format!("{INPUT} !bg-ui-bg !text-ui-ink-2")
                        prop:value=move || chosen.get().map(|d| d.name).unwrap_or_default()
                    />
                </label>
                <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                    <div class=LABEL>
                        <label for="bt-ngay">"Ngày bảo trì"</label>
                        <DateInput value=date invalid=date_bad id="bt-ngay" />
                    </div>
                    <label class=LABEL>
                        <span>"Hình thức"</span>
                        <input
                            type="text"
                            maxlength="100"
                            placeholder="Định kỳ, đột xuất..."
                            class=INPUT
                            prop:value=move || form.get()
                            on:input=move |ev| form.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <label class=LABEL>
                    <span>"Nội dung bảo trì"</span>
                    <textarea
                        rows="3"
                        maxlength="1000"
                        class=TEXTAREA
                        prop:value=move || content.get()
                        on:input=move |ev| content.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                    <label class=LABEL>
                        <span>"Người thực hiện"</span>
                        <input
                            type="text"
                            maxlength="100"
                            class=INPUT
                            prop:value=move || by.get()
                            on:input=move |ev| by.set(event_target_value(&ev))
                        />
                    </label>
                    <label class=LABEL>
                        <span>"Người hỗ trợ"</span>
                        <input
                            type="text"
                            maxlength="100"
                            class=INPUT
                            prop:value=move || helper.get()
                            on:input=move |ev| helper.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <label class=LABEL>
                    <span>"Ghi chú"</span>
                    <input
                        type="text"
                        maxlength="500"
                        class=INPUT
                        prop:value=move || note.get()
                        on:input=move |ev| note.set(event_target_value(&ev))
                    />
                </label>
                <p class=ERROR class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <div class="flex justify-end gap-2 pt-1">
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Thêm" }}
                    </button>
                </div>
            </form>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_form_order_and_messages() {
        let today = Some("2026-12-16");
        assert_eq!(check_form(false, "2026-12-01", today).unwrap(), "Hãy chọn thiết bị trong danh sách.");
        for bad in ["", "abc", "2026-02-31"] {
            assert_eq!(check_form(true, bad, today).unwrap(), "Ngày bảo trì không hợp lệ, nhập dạng ngày/tháng/năm.");
        }
        assert_eq!(
            check_form(true, "2026-12-17", today).unwrap(),
            "Ngày bảo trì (17/12/2026) không được sau hôm nay (16/12/2026)."
        );
        assert!(check_form(true, "2026-12-16", today).is_none());
        assert!(check_form(true, "2020-01-01", today).is_none());
        assert!(check_form(true, "2030-01-01", None).is_none(), "no server date: the server decides");
    }
}
