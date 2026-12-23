//! Dialog frame in the light style of the spec: white card, header with title and a close button.
//! Desktop (md+): dim backdrop over the whole screen, card centred. Phone (G2): the frame sits between the top bar and
//! the bottom nav (both stay visible), page-coloured background, white card with 12/8/12px margins.
//! Pure display: the page decides when to build it (`{move || open.get().then(|| view! { <Dialog ..> })}`), so every
//! opening is a fresh form. It reads no Resource. Esc closes the top-most open dialog (`close_on_escape`).

use leptos::prelude::*;

use crate::browser::top_bar_bottom;

/// Desktop card width. Matches the spec boxes: 440 = confirmation (Ẩn / Xóa), 520 = Bảo trì thiết bị,
/// 560 = device forms (default), 600 = Sửa chữa thiết bị, 680 = Sửa cấu hình hộp thư. Class names are written in full so Tailwind generates them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogSize {
    Narrow,
    Medium,
    #[default]
    Form,
    Wide,
    /// 680 = Sửa cấu hình hộp thư (2-column grid).
    Xl,
}

impl DialogSize {
    pub fn max_width_class(self) -> &'static str {
        match self {
            DialogSize::Narrow => "max-w-[27.5rem]",
            DialogSize::Medium => "max-w-[32.5rem]",
            DialogSize::Form => "max-w-[35rem]",
            DialogSize::Wide => "max-w-[37.5rem]",
            DialogSize::Xl => "max-w-[42.5rem]",
        }
    }
}

/// Pure stack of open dialogs (ids in opening order). Kept separate so it can be unit-tested.
#[cfg_attr(feature = "ssr", allow(dead_code))] // only the browser build uses it; tests cover it on ssr
mod escape_stack {
    pub fn push(stack: &mut Vec<u64>, id: u64) {
        stack.push(id)
    }
    pub fn remove(stack: &mut Vec<u64>, id: u64) {
        stack.retain(|x| *x != id)
    }
    pub fn is_top(stack: &[u64], id: u64) -> bool {
        stack.last() == Some(&id)
    }
}

#[cfg(not(feature = "ssr"))]
thread_local! {
    static OPEN: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Esc closes the dialog exactly like its x button, only when it is the top-most open dialog and nothing inside it
/// already used the key (e.g. an open suggestion list calls prevent_default). Removed when the dialog is disposed.
/// Call it from the body of a dialog component (browser only; a dialog is never built on the server).
pub fn close_on_escape(on_close: Callback<()>) {
    #[cfg(not(feature = "ssr"))]
    {
        let id = NEXT.with(|n| {
            let v = n.get() + 1;
            n.set(v);
            v
        });
        OPEN.with(|s| escape_stack::push(&mut s.borrow_mut(), id));
        let handle = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.key() != "Escape" || ev.default_prevented() || ev.is_composing() {
                return;
            }
            if !OPEN.with(|s| escape_stack::is_top(&s.borrow(), id)) {
                return;
            }
            ev.prevent_default();
            // The dialog may already be disposed (TASK-208 rule): try_run does not panic.
            on_close.try_run(());
        });
        on_cleanup(move || {
            handle.remove();
            OPEN.with(|s| escape_stack::remove(&mut s.borrow_mut(), id));
        });
    }
    #[cfg(feature = "ssr")]
    let _ = on_close;
}

/// Width: `size` if given, else `narrow` = 440px (confirmation boxes), else 560px (forms). The body is `children`
/// and pads itself.
#[component]
pub fn Dialog(
    #[prop(into)] title: String,
    on_close: Callback<()>,
    #[prop(optional)] narrow: bool,
    #[prop(optional)] size: Option<DialogSize>,
    /// No × in the title bar (a box whose only way out is its own button, e.g. "Đang chuyển dữ liệu").
    #[prop(optional)] no_x: bool,
    children: Children,
) -> impl IntoView {
    let width = size
        .unwrap_or(if narrow { DialogSize::Narrow } else { DialogSize::Form })
        .max_width_class();
    let aria_title = title.clone();
    close_on_escape(on_close);
    // Phone: top of the frame = bottom of the top bar as measured once when the dialog is built (0 when scrolled past).
    // Effects run only in the browser, and a dialog is only built after a click, so this never touches hydration.
    let top = RwSignal::new(0.0_f64);
    Effect::new(move |_| top.set(top_bar_bottom()));
    view! {
        <div
            class="fixed inset-x-0 top-[var(--dlg-top,0px)] bottom-[calc(3.5rem+env(safe-area-inset-bottom))] z-[60] flex items-start justify-center bg-ui-bg px-3 pb-3 pt-2 md:inset-0 md:items-center md:bg-[rgba(22,32,42,0.45)] md:p-6"
            style:--dlg-top=move || format!("{}px", top.get())
        >
            // Backdrop: click to close
            <div class="absolute inset-0" on:click=move |_| on_close.run(())></div>
            <div
                class=format!(
                    "relative max-h-full w-full {width} overflow-y-auto overscroll-contain rounded-xl border border-ui-line bg-ui-surface text-ui-ink md:max-h-[calc(100dvh-2rem)] md:rounded-[14px] md:border-0 md:shadow-[0_20px_50px_rgba(0,0,0,0.2)]"
                )
                role="dialog"
                aria-modal="true"
                aria-label=aria_title
            >
                <div class="flex items-center justify-between gap-3 border-b border-ui-line-soft px-3 py-2 md:px-5 md:py-4">
                    <h2 class="m-0 text-[1.0625rem] font-bold md:text-lg leading-snug">{title}</h2>
                    {(!no_x).then(|| view! {
                        <button
                            type="button"
                            aria-label="Đóng"
                            class="flex size-[2.375rem] shrink-0 items-center justify-center rounded-lg text-xl leading-none text-ui-ink-3 hover:bg-ui-chip-soft md:size-9"
                            on:click=move |_| on_close.run(())
                        >
                            "×"
                        </button>
                    })}
                </div>
                {children()}
            </div>
        </div>
    }
}

/// Button row of a dialog: phone = full width in a 1 : 2 grid (cancel, then the main button marked `data-main`) (G2);
/// desktop = right-aligned flex row. Expects exactly two buttons: secondary first, main last.
#[component]
pub fn DialogActions(children: Children) -> impl IntoView {
    view! {
        <div class="grid grid-cols-[minmax(0,1fr)_minmax(0,2fr)] gap-2 pt-1 md:flex md:justify-end">
            {children()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{escape_stack as st, DialogSize};

    #[test]
    fn escape_stack_top_only() {
        let mut s = Vec::new();
        st::push(&mut s, 1);
        st::push(&mut s, 2);
        assert!(st::is_top(&s, 2) && !st::is_top(&s, 1));
        st::remove(&mut s, 2);
        assert!(st::is_top(&s, 1));
        st::remove(&mut s, 99);
        assert_eq!(s, vec![1]);
        st::push(&mut s, 2);
        st::push(&mut s, 3);
        st::remove(&mut s, 2);
        assert!(st::is_top(&s, 3));
        st::remove(&mut s, 3);
        assert!(st::is_top(&s, 1));
        st::remove(&mut s, 1);
        assert!(!st::is_top(&s, 1));
    }

    #[test]
    fn width_classes() {
        assert_eq!(DialogSize::Narrow.max_width_class(), "max-w-[27.5rem]");
        assert_eq!(DialogSize::Medium.max_width_class(), "max-w-[32.5rem]");
        assert_eq!(DialogSize::Form.max_width_class(), "max-w-[35rem]");
        assert_eq!(DialogSize::Wide.max_width_class(), "max-w-[37.5rem]");
        assert_eq!(DialogSize::Xl.max_width_class(), "max-w-[42.5rem]");
        assert_eq!(DialogSize::default().max_width_class(), "max-w-[35rem]");
    }
}
