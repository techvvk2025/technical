//! Date box: type `dd/mm/yyyy` or pick from the browser calendar. The form value is `yyyy-mm-dd`
//! (the same text `<input type="date">` gives), so forms and server functions need no change.
//! SSR HTML carries the initial value (RV-2-01): a plain form post before WASM loads keeps the date.

use leptos::html;
use leptos::prelude::*;

use super::day::{parse_dmy, parse_iso};

const ERROR_TEXT: &str = "Ngày không hợp lệ, nhập dạng ngày/tháng/năm (vd 05/03/2026)";

/// `value` is ISO `yyyy-mm-dd` or "" (empty or not a valid date). The component draws no label: wrap it in a `<label>`.
/// `invalid` (optional) is true while the typed text is not a valid date, so forms can block submitting.
#[component]
pub fn DateInput(
    value: RwSignal<String>,
    #[prop(optional, into)] id: String,
    #[prop(optional, into)] name: String,
    #[prop(optional)] required: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] invalid: Option<RwSignal<bool>>,
    /// Latest day the calendar lets the user pick (ISO). "" = no limit. Typed dates are still checked by the form.
    #[prop(optional, into)] max: String,
) -> impl IntoView {
    let initial_text = parse_iso(&value.get_untracked()).map(|d| d.dmy()).unwrap_or_default();
    let text = RwSignal::new(initial_text.clone());
    let bad = RwSignal::new(false);
    let text_ref = NodeRef::<html::Input>::new();
    let picker_ref = NodeRef::<html::Input>::new();
    let err_id = if id.is_empty() { String::new() } else { format!("{id}-err") };
    let described_by = err_id.clone();

    // Value changed from outside (for example a form reset): follow it unless it already matches the typed text.
    Effect::new(move |_| {
        let outside = value.get();
        let typed_iso = parse_dmy(&text.get_untracked()).map(|d| d.iso()).unwrap_or_default();
        if outside != typed_iso {
            text.set(parse_iso(&outside).map(|d| d.dmy()).unwrap_or_default());
            bad.set(false);
            if let Some(flag) = invalid {
                flag.set(false);
            }
        }
    });

    let set_bad = move |b: bool| {
        bad.set(b);
        if let Some(flag) = invalid {
            flag.set(b);
        }
    };
    // Leaving the box (or Enter): turn the typed text into a form value.
    let commit = move || {
        // Same as DevicePicker: skip when the owner is already disposed.
        let Some(raw) = text.try_get_untracked() else { return };
        if raw.trim().is_empty() {
            text.set(String::new());
            value.set(String::new());
            set_bad(false);
        } else if let Some(d) = parse_dmy(&raw) {
            text.set(d.dmy());
            value.set(d.iso());
            set_bad(false);
        } else {
            value.set(String::new());
            set_bad(true);
        }
    };
    let on_pick = move |ev: leptos::ev::Event| {
        if let Some(d) = parse_iso(&event_target_value(&ev)) {
            text.set(d.dmy());
            value.set(d.iso());
            set_bad(false);
        }
    };
    let open_calendar = move |_| {
        #[cfg(feature = "hydrate")]
        if let Some(picker) = picker_ref.get() {
            if picker.show_picker().is_err() {
                // Old browsers without showPicker(): put the cursor in the text box instead.
                if let Some(input) = text_ref.get() {
                    let _ = input.focus();
                }
            }
        }
    };
    let input_class = move || {
        let border = if bad.get() { "border-ui-danger" } else { "border-ui-line-strong" };
        format!("h-10 w-full rounded-lg border bg-ui-surface px-3 pr-10 text-sm text-ui-ink {border}")
    };

    view! {
        <div>
            <div class="relative">
                <input
                    type="text"
                    node_ref=text_ref
                    id=id
                    inputmode="numeric"
                    autocomplete="off"
                    placeholder="ngày/tháng/năm"
                    required=required
                    disabled=disabled
                    class=input_class
                    value=initial_text
                    prop:value=move || text.get()
                    aria-invalid=move || if bad.get() { "true" } else { "false" }
                    aria-describedby=move || if bad.get() { described_by.clone() } else { String::new() }
                    on:input=move |ev| text.set(event_target_value(&ev))
                    on:change=move |_| commit()
                />
                <button
                    type="button"
                    aria-label="Mở lịch"
                    disabled=disabled
                    class="absolute right-1 top-1/2 flex size-8 -translate-y-1/2 items-center justify-center text-ui-ink-3"
                    on:click=open_calendar
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                        <rect x="3" y="5" width="18" height="16" rx="2"></rect>
                        <path d="M3 10h18M8 3v4M16 3v4"></path>
                    </svg>
                </button>
                <input
                    type="date"
                    node_ref=picker_ref
                    tabindex="-1"
                    aria-hidden="true"
                    max=(!max.is_empty()).then_some(max)
                    class="pointer-events-none absolute bottom-0 right-0 h-px w-px opacity-0"
                    prop:value=move || value.get()
                    on:change=on_pick
                />
            </div>
            // Plain form posts read this hidden ISO value; the visible text box has no `name` so it never sends raw typing.
            {(!name.is_empty()).then(|| view! { <input type="hidden" name=name value=move || value.get() prop:value=move || value.get() /> })}
            <Show when=move || bad.get()>
                <p id=err_id.clone() class="mt-1 text-xs text-ui-danger">{ERROR_TEXT}</p>
            </Show>
        </div>
    }
}
