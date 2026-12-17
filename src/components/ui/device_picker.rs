//! Device picker for forms: a text box with a suggestion list that only returns a device of the given list.
//! Typing filters by code or name (ignoring case and accents, `text_fold::fold`); picking sets `chosen`; leaving the box with text
//! that is not a device marks it `invalid`. It reads no Resource: the caller loads the list and passes it in.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::text_fold::fold;

/// One device the picker may return (code, name). Lives here so the forms of other apps can use the picker without
/// depending on one page's API; `api::history::history_device_options` returns it directly.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceChoice {
    pub code: String,
    pub name: String,
}

pub const MAX_SUGGESTIONS: usize = 50;

/// Suggestions for the typed text: code or name contains it (ignoring case and accents); codes that start with
/// the text first, then by code; at most `limit`. Empty text => the first `limit` devices.
pub fn match_devices<'a>(list: &'a [DeviceChoice], text: &str, limit: usize) -> Vec<&'a DeviceChoice> {
    let needle = fold(text.trim());
    if needle.is_empty() {
        return list.iter().take(limit).collect();
    }
    let mut hits: Vec<(bool, String, &DeviceChoice)> = list
        .iter()
        .filter_map(|d| {
            let code = fold(&d.code);
            if code.contains(&needle) || fold(&d.name).contains(&needle) {
                Some((!code.starts_with(&needle), code, d))
            } else {
                None
            }
        })
        .collect();
    hits.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    hits.into_iter().take(limit).map(|h| h.2).collect()
}

/// The device whose code equals the text (trimmed, case-insensitive), if exactly one.
pub fn exact_code<'a>(list: &'a [DeviceChoice], text: &str) -> Option<&'a DeviceChoice> {
    let needle = text.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    let mut found = list.iter().filter(|d| d.code.to_lowercase() == needle);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Text box + suggestion list. `chosen` is set only to a device of `devices` (or None). `invalid` turns true when the
/// user left the box with text that is not a device. `id` labels the input (the caller's `<label for>`); the caller
/// draws the hint and the error text (`{id}-err`).
#[component]
pub fn DevicePicker(
    devices: Vec<DeviceChoice>,
    chosen: RwSignal<Option<DeviceChoice>>,
    #[prop(optional)] invalid: Option<RwSignal<bool>>,
    #[prop(optional, into)] id: String,
    #[prop(optional)] loading: bool,
) -> impl IntoView {
    let id = if id.is_empty() { "device-picker".to_string() } else { id };
    let devices = StoredValue::new(devices);
    let text = RwSignal::new(chosen.get_untracked().map(|d| d.code).unwrap_or_default());
    let open = RwSignal::new(false);
    let active = RwSignal::new(None::<usize>);

    let set_invalid = move |b: bool| {
        if let Some(flag) = invalid {
            flag.set(b);
        }
    };
    let suggestions = move || -> Vec<DeviceChoice> {
        let t = text.get();
        devices.with_value(|list| match_devices(list, &t, MAX_SUGGESTIONS).into_iter().cloned().collect())
    };
    let choose = move |d: DeviceChoice| {
        text.set(d.code.clone());
        chosen.set(Some(d));
        open.set(false);
        active.set(None);
        set_invalid(false);
    };

    let on_input = move |ev: leptos::ev::Event| {
        let v = event_target_value(&ev);
        let same = devices.with_value(|list| exact_code(list, &v).cloned());
        // Editing the text drops the choice until a device is picked again.
        if chosen.get_untracked() != same {
            chosen.set(None);
        }
        text.set(v);
        open.set(true);
        active.set(None);
        set_invalid(false);
    };
    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        let list = suggestions();
        let n = list.len();
        match ev.key().as_str() {
            "ArrowDown" | "ArrowUp" if n > 0 => {
                ev.prevent_default();
                let down = ev.key() == "ArrowDown";
                open.set(true);
                active.set(Some(match (active.get_untracked(), down) {
                    (None, true) => 0,
                    (None, false) => n - 1,
                    (Some(i), true) => (i + 1) % n,
                    (Some(i), false) => (i + n - 1) % n,
                }));
            }
            "Enter" if open.get_untracked() => {
                let pick = active
                    .get_untracked()
                    .and_then(|i| list.get(i).cloned())
                    // Nothing highlighted but the text is exactly one device code: take that device.
                    .or_else(|| devices.with_value(|all| exact_code(all, &text.get_untracked()).cloned()));
                if let Some(d) = pick {
                    ev.prevent_default();
                    choose(d);
                }
            }
            "Escape" if open.get_untracked() => {
                ev.prevent_default();
                open.set(false);
                active.set(None);
            }
            _ => {}
        }
    };
    let on_blur = move |_| {
        // The dialog may already be disposed when the browser fires blur on removal.
        let Some(t) = text.try_get_untracked() else { return };
        if t.trim().is_empty() {
            chosen.set(None);
            set_invalid(false);
        } else if let Some(d) = devices.with_value(|list| exact_code(list, &t).cloned()) {
            choose(d);
        } else if chosen.get_untracked().is_some_and(|c| c.code.to_lowercase() == t.trim().to_lowercase()) {
            set_invalid(false);
        } else {
            chosen.set(None);
            set_invalid(true);
        }
        open.set(false);
        active.set(None);
    };

    let list_id = format!("{id}-list");
    let err_id = format!("{id}-err");
    let opt_prefix = id.clone();
    let active_id = id.clone();
    let list_id_attr = list_id.clone();
    let list_id_view = list_id.clone();
    let input_class = move || {
        let bad = invalid.is_some_and(|f| f.get());
        let border = if bad {
            "border-ui-danger"
        } else if open.get() {
            "border-ui-accent-2"
        } else {
            "border-ui-line-strong"
        };
        format!("h-10 w-full rounded-lg border bg-ui-surface px-3 pr-8 text-sm text-ui-ink disabled:bg-ui-chip-soft {border}")
    };

    view! {
        <div class="relative">
            <input
                type="text"
                id=id
                role="combobox"
                autocomplete="off"
                aria-autocomplete="list"
                aria-expanded=move || if open.get() && !suggestions().is_empty() { "true" } else { "false" }
                aria-controls=list_id_attr
                aria-activedescendant=move || active.get().map(|i| format!("{active_id}-opt-{i}"))
                aria-invalid=move || if invalid.is_some_and(|f| f.get()) { "true" } else { "false" }
                aria-describedby=move || invalid.is_some_and(|f| f.get()).then(|| err_id.clone())
                class=input_class
                placeholder=if loading { "Đang tải danh sách thiết bị…" } else { "Gõ mã hoặc tên thiết bị" }
                disabled=loading
                prop:value=move || text.get()
                on:input=on_input
                on:keydown=on_keydown
                on:blur=on_blur
            />
            <span class="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-xs text-ui-ink-3" aria-hidden="true">"▾"</span>
            {move || {
                // No match: no list at all (spec a73afb3, B-03).
                let items = suggestions();
                (open.get() && !items.is_empty()).then(|| {
                    let prefix = opt_prefix.clone();
                    let body = {
                        items
                            .into_iter()
                            .enumerate()
                            .map(|(i, d)| {
                                let picked = d.clone();
                                let class = move || {
                                    let bg = if active.get() == Some(i) { "bg-ui-accent-bg" } else { "" };
                                    format!("flex cursor-pointer items-baseline gap-2.5 px-3 py-2 text-sm {bg}")
                                };
                                view! {
                                    <li
                                        id=format!("{prefix}-opt-{i}")
                                        role="option"
                                        aria-selected=move || if active.get() == Some(i) { "true" } else { "false" }
                                        class=class
                                        on:mousedown=move |ev| {
                                            ev.prevent_default();
                                            choose(picked.clone());
                                        }
                                    >
                                        <span class="shrink-0 font-mono font-semibold text-ui-accent">{d.code}</span>
                                        <span class="min-w-0 truncate text-ui-ink">{d.name}</span>
                                    </li>
                                }
                            })
                            .collect_view()
                    };
                    view! {
                        <ul
                            id=list_id_view.clone()
                            role="listbox"
                            class="absolute left-0 right-0 top-[44px] z-10 m-0 max-h-64 list-none overflow-y-auto rounded-lg border border-ui-line-strong bg-ui-surface py-1 shadow-[0_8px_20px_rgba(0,0,0,0.12)]"
                            on:mousedown=|ev| ev.prevent_default()
                        >
                            {body}
                        </ul>
                    }
                })
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(code: &str, name: &str) -> DeviceChoice {
        DeviceChoice { code: code.into(), name: name.into() }
    }

    #[test]
    fn match_prefix_code_first() {
        let list = vec![dev("XA001", "Quạt"), dev("A0002", "Loa"), dev("A0001", "Mic")];
        let codes: Vec<_> = match_devices(&list, "a00", 50).iter().map(|d| d.code.as_str()).collect();
        assert_eq!(codes, ["A0001", "A0002", "XA001"]);
    }

    #[test]
    fn match_name_case_insensitive() {
        let list = vec![dev("A0004", "AMPLY 04"), dev("A0005", "Loa")];
        let found = match_devices(&list, "amply", 50);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "AMPLY 04");
    }

    #[test]
    fn match_limit() {
        let list: Vec<_> = (0..60).map(|i| dev(&format!("M{i:04}"), "Loa")).collect();
        assert_eq!(match_devices(&list, "m", 50).len(), 50);
    }

    #[test]
    fn match_empty_text() {
        let list: Vec<_> = (0..60).map(|i| dev(&format!("M{i:04}"), "Loa")).collect();
        assert_eq!(match_devices(&list, "  ", 50).len(), 50);
        assert_eq!(match_devices(&list, "", 50)[0].code, "M0000");
        assert!(match_devices(&[], "x", 50).is_empty());
    }

    #[test]
    fn exact_code_case_insensitive() {
        let list = vec![dev("A0004", "AMPLY 04"), dev("A0005", "Loa")];
        assert_eq!(exact_code(&list, "a0004 ").map(|d| d.code.as_str()), Some("A0004"));
        assert!(exact_code(&list, "A000").is_none());
        assert!(exact_code(&list, "").is_none());
    }

    #[test]
    fn accent_insensitive() {
        // D10 changed (Tuấn msg 20905): search ignores accents.
        let list = vec![dev("A0001", "ÂM THANH"), dev("A0002", "Đèn LED"), dev("A0003", "Loa")];
        assert_eq!(match_devices(&list, "am thanh", 50).len(), 1);
        assert_eq!(match_devices(&list, "âm thanh", 50).len(), 1);
        assert_eq!(match_devices(&list, "den", 50)[0].code, "A0002");
        assert_eq!(match_devices(&list, "đen", 50)[0].code, "A0002");
        assert_eq!(match_devices(&list, "A\u{0302}m", 50)[0].code, "A0001"); // NFD input
    }
}
