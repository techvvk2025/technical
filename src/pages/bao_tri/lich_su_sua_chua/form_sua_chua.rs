//! "Sửa chữa thiết bị" dialog: add one repair by hand (1b 2a 3a 4a; fields in the order of B8). The device must come
//! from the list (DevicePicker); its name and location are filled in read-only (4a). "Người nhập" is the logged-in user,
//! read-only (B8; the server writes its own value). Checks run in the browser first; the server checks again.
//! A plain component: the caller loads the device list and passes it in.

use leptos::prelude::*;

use crate::api::repair_history::{add_repair_entry, RepairDeviceChoice};
use crate::browser::scroll_into_view;
use crate::components::toast::Toasts;
use crate::components::ui::day::parse_iso;
use crate::components::ui::{DateInput, DeviceChoice, DevicePicker, Dialog, DialogActions, DialogSize};

const LABEL: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";
const INPUT: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink";
const READONLY: &str = "h-10 w-full rounded-lg border border-ui-line-strong px-3 text-sm !bg-ui-bg !text-ui-ink-2";
const TEXTAREA: &str = "w-full resize-y rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-sm text-ui-ink";
const CANCEL: &str = "h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink-3 hover:bg-ui-chip-soft";
const SUBMIT: &str = "h-10 rounded-[10px] bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
const ERROR: &str = "m-0 rounded-lg bg-ui-late-bg px-3.5 py-2.5 text-sm text-ui-late-ink";
const TITLE: &str = "Sửa chữa thiết bị";

/// What the form holds when it is sent (dates ISO, "" = empty; `*_bad` = the typed text is not a date).
pub(super) struct Check<'a> {
    pub has_device: bool,
    pub recorded: &'a str,
    pub started: &'a str,
    pub started_bad: bool,
    pub completed: &'a str,
    pub completed_bad: bool,
    pub status: &'a str,
}

/// First problem of the form (same rules as the server, `server::repair_history::check_dates`); `None` = ready to send.
/// `today` is ISO (None = the server decides).
pub(super) fn check_form(c: &Check, today: Option<&str>) -> Option<String> {
    if !c.has_device {
        return Some("Hãy chọn thiết bị trong danh sách.".to_string());
    }
    let Some(recorded) = parse_iso(c.recorded) else {
        return Some("Ngày ghi nhận không hợp lệ, nhập dạng ngày/tháng/năm.".to_string());
    };
    let today = today.and_then(parse_iso);
    let after_today = |label: &str, d: crate::components::ui::day::Day| {
        today.filter(|t| d > *t).map(|t| format!("{label} ({}) không được sau hôm nay ({}).", d.dmy(), t.dmy()))
    };
    if let Some(m) = after_today("Ngày ghi nhận", recorded) {
        return Some(m);
    }
    if c.status.trim().is_empty() {
        return Some("Hãy nhập Tình trạng / mã lỗi.".to_string());
    }
    if c.started_bad {
        return Some("Ngày bắt đầu không hợp lệ, nhập dạng ngày/tháng/năm.".to_string());
    }
    if c.completed_bad {
        return Some("Ngày xong không hợp lệ, nhập dạng ngày/tháng/năm.".to_string());
    }
    let started = parse_iso(c.started);
    let completed = parse_iso(c.completed);
    if let Some(s) = started {
        if let Some(m) = after_today("Ngày bắt đầu", s) {
            return Some(m);
        }
        if s < recorded {
            return Some(format!("Ngày bắt đầu ({}) không được trước Ngày ghi nhận ({}).", s.dmy(), recorded.dmy()));
        }
    }
    if let Some(d) = completed {
        if let Some(m) = after_today("Ngày xong", d) {
            return Some(m);
        }
        let (floor, label) = match started {
            Some(s) => (s, "Ngày bắt đầu"),
            None => (recorded, "Ngày ghi nhận"),
        };
        if d < floor {
            return Some(format!("Ngày xong ({}) không được trước {label} ({}).", d.dmy(), floor.dmy()));
        }
    }
    None
}

/// Same frame while the device list loads: the picker is disabled and so is the Add button.
#[component]
pub fn FormSuaChuaDangTai(on_close: Callback<()>) -> impl IntoView {
    view! {
        <Dialog title=TITLE size=DialogSize::Medium on_close=on_close>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4">
                <label class=LABEL>
                    <span>"Thiết bị (ID)"</span>
                    <DevicePicker devices=Vec::new() chosen=RwSignal::new(None) loading=true />
                </label>
                <DialogActions>
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=SUBMIT disabled=true>"Thêm"</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}

#[component]
pub fn FormSuaChua(
    devices: Vec<RepairDeviceChoice>,
    /// The device list could not be loaded.
    load_failed: bool,
    /// Today (server clock), ISO yyyy-mm-dd: default "Ngày ghi nhận" and the latest allowed date.
    today: Option<String>,
    /// Name of the logged-in user ("Người nhập", read-only).
    entered_by: String,
    on_close: Callback<()>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let choices: Vec<DeviceChoice> = devices.iter().map(|d| DeviceChoice { code: d.code.clone(), name: d.name.clone() }).collect();
    let locations = StoredValue::new(devices.into_iter().map(|d| (d.code, d.location)).collect::<Vec<_>>());
    let chosen = RwSignal::new(None::<DeviceChoice>);
    let device_bad = RwSignal::new(false);
    let max_day = today.clone().unwrap_or_default();
    let recorded = RwSignal::new(today.clone().unwrap_or_default());
    let recorded_bad = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let cause = RwSignal::new(String::new());
    let solution = RwSignal::new(String::new());
    let status_after = RwSignal::new(String::new());
    let started = RwSignal::new(String::new());
    let started_bad = RwSignal::new(false);
    let completed = RwSignal::new(String::new());
    let completed_bad = RwSignal::new(false);
    let error = RwSignal::new(load_failed.then(|| "Không tải được danh sách thiết bị. Đóng hộp rồi mở lại.".to_string()));
    let location = move || {
        chosen.get().map(|d| locations.with_value(|l| l.iter().find(|(c, _)| *c == d.code).map(|(_, v)| v.clone()).unwrap_or_default()))
    };

    type Input = (String, String, String, String, String, String, String, String);
    let action = Action::new(move |input: &Input| {
        let (code, recorded, status, cause, solution, status_after, started, completed) = input.clone();
        async move { add_repair_entry(code, recorded, status, cause, solution, status_after, started, completed).await }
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
        let (rec, st, sb, co, cb, stat) = (
            recorded.get_untracked(),
            started.get_untracked(),
            started_bad.get_untracked(),
            completed.get_untracked(),
            completed_bad.get_untracked(),
            status.get_untracked(),
        );
        let check = Check {
            has_device: device.is_some(),
            recorded: &rec,
            started: &st,
            started_bad: sb,
            completed: &co,
            completed_bad: cb,
            status: &stat,
        };
        if let Some(problem) = check_form(&check, today.as_deref()) {
            error.set(Some(problem));
            set_timeout(|| scroll_into_view(".fixed p[role=alert]:not(.hidden)"), std::time::Duration::from_millis(50));
            return;
        }
        if let Some(d) = device {
            action.dispatch((
                d.code,
                rec,
                stat,
                cause.get_untracked(),
                solution.get_untracked(),
                status_after.get_untracked(),
                st,
                co,
            ));
        }
    };

    view! {
        <Dialog title=TITLE size=DialogSize::Medium on_close=on_close>
            <form class="flex flex-col gap-3 px-5 pb-5 pt-4" on:submit=on_submit novalidate=true>
                <div class=LABEL>
                    <label for="sc-thiet-bi">"Thiết bị (ID)"</label>
                    <DevicePicker devices=choices chosen=chosen invalid=device_bad id="sc-thiet-bi" />
                    <span id="sc-thiet-bi-err" class="text-xs text-ui-late-ink" class:hidden=move || !device_bad.get()>
                        "Chỉ chọn được thiết bị có trong danh sách."
                    </span>
                </div>
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <label class=LABEL>
                        <span>"Tên thiết bị"</span>
                        <input
                            type="text"
                            readonly=true
                            tabindex="-1"
                            class=READONLY
                            prop:value=move || chosen.get().map(|d| d.name).unwrap_or_default()
                        />
                    </label>
                    <label class=LABEL>
                        <span>"Vị trí"</span>
                        <input type="text" readonly=true tabindex="-1" class=READONLY prop:value=move || location().unwrap_or_default() />
                    </label>
                </div>
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <div class=LABEL>
                        <label for="sc-ngay-ghi-nhan">"Ngày ghi nhận"</label>
                        <DateInput value=recorded invalid=recorded_bad id="sc-ngay-ghi-nhan" max=max_day.clone() />
                    </div>
                </div>
                <label class=LABEL>
                    <span>"Tình trạng / mã lỗi"</span>
                    <textarea
                        rows="2"
                        maxlength="500"
                        class=TEXTAREA
                        prop:value=move || status.get()
                        on:input=move |ev| status.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <label class=LABEL>
                    <span>"Nguyên nhân"</span>
                    <textarea
                        rows="2"
                        maxlength="1000"
                        class=TEXTAREA
                        prop:value=move || cause.get()
                        on:input=move |ev| cause.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <label class=LABEL>
                    <span>"Phương án"</span>
                    <textarea
                        rows="2"
                        maxlength="1000"
                        class=TEXTAREA
                        prop:value=move || solution.get()
                        on:input=move |ev| solution.set(event_target_value(&ev))
                    ></textarea>
                </label>
                <label class=LABEL>
                    <span>"Tình trạng sau sửa chữa"</span>
                    <input
                        type="text"
                        maxlength="500"
                        class=INPUT
                        prop:value=move || status_after.get()
                        on:input=move |ev| status_after.set(event_target_value(&ev))
                    />
                </label>
                <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
                    <div class=LABEL>
                        <label for="sc-ngay-bat-dau">"Ngày bắt đầu"</label>
                        <DateInput value=started invalid=started_bad id="sc-ngay-bat-dau" max=max_day.clone() />
                    </div>
                    <div class=LABEL>
                        <label for="sc-ngay-xong">"Ngày xong"</label>
                        <DateInput value=completed invalid=completed_bad id="sc-ngay-xong" max=max_day />
                    </div>
                </div>
                <label class=LABEL>
                    <span>"Người nhập"</span>
                    <input type="text" readonly=true tabindex="-1" class=READONLY prop:value=entered_by />
                </label>
                <p class=ERROR class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=SUBMIT disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Thêm" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c<'a>(recorded: &'a str, started: &'a str, completed: &'a str, status: &'a str) -> Check<'a> {
        Check { has_device: true, recorded, started, started_bad: false, completed, completed_bad: false, status }
    }

    #[test]
    fn check_form_order_and_messages() {
        let today = Some("2026-12-21");
        let none = Check { has_device: false, ..c("2026-12-01", "", "", "x") };
        assert_eq!(check_form(&none, today).unwrap(), "Hãy chọn thiết bị trong danh sách.");
        assert_eq!(check_form(&c("", "", "", "x"), today).unwrap(), "Ngày ghi nhận không hợp lệ, nhập dạng ngày/tháng/năm.");
        assert_eq!(
            check_form(&c("2026-12-22", "", "", "x"), today).unwrap(),
            "Ngày ghi nhận (22/12/2026) không được sau hôm nay (21/12/2026)."
        );
        assert_eq!(check_form(&c("2026-12-01", "", "", "  "), today).unwrap(), "Hãy nhập Tình trạng / mã lỗi.");
        let bad_start = Check { started_bad: true, ..c("2026-12-01", "", "", "x") };
        assert_eq!(check_form(&bad_start, today).unwrap(), "Ngày bắt đầu không hợp lệ, nhập dạng ngày/tháng/năm.");
        assert_eq!(
            check_form(&c("2026-12-05", "2026-12-04", "", "x"), today).unwrap(),
            "Ngày bắt đầu (04/12/2026) không được trước Ngày ghi nhận (05/12/2026)."
        );
        assert_eq!(
            check_form(&c("2026-12-01", "2026-12-05", "2026-12-04", "x"), today).unwrap(),
            "Ngày xong (04/12/2026) không được trước Ngày bắt đầu (05/12/2026)."
        );
        assert_eq!(
            check_form(&c("2026-12-05", "", "2026-12-04", "x"), today).unwrap(),
            "Ngày xong (04/12/2026) không được trước Ngày ghi nhận (05/12/2026)."
        );
        assert!(check_form(&c("2026-12-01", "2026-12-02", "2026-12-21", "x"), today).is_none());
        assert!(check_form(&c("2030-01-01", "", "", "x"), None).is_none(), "no server date: the server decides");
    }
}
