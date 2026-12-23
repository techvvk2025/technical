//! Department button ("Tất cả ▾" / "Kỹ thuật, Buồng phòng ▾" / "Khác nhau ▾") and its pop-up box.
//! The box is built only after a click, so every opening starts from the stored value. It saves nothing itself:
//! `on_save` gets `(ids, all)` and the caller makes the server call(s) (one feature, or every feature of an app).

use leptos::prelude::*;

use super::chung::{CANCEL_CLASS, CHECK_CLASS, SMALL_BUTTON_CLASS, SUBMIT_CLASS};
use crate::api::departments::DepartmentItem;

#[component]
pub(super) fn ChonBoPhan(
    /// Text on the button (without the arrow).
    #[prop(into)]
    label: String,
    departments: Vec<DepartmentItem>,
    /// Stored value the box starts from: `None` = all departments.
    initial: Option<Vec<String>>,
    busy: RwSignal<bool>,
    on_save: Callback<(Vec<String>, bool)>,
    /// Align the box to the right edge of the button from 768px (button near the right edge of the card).
    #[prop(optional)]
    align_end: bool,
) -> impl IntoView {
    if departments.is_empty() {
        return view! {
            <button type="button" class=SMALL_BUTTON_CLASS disabled=true title="Chưa có bộ phận">
                "Tất cả ▾"
            </button>
        }
        .into_any();
    }
    let open = RwSignal::new(false);
    view! {
        <span class="relative inline-block">
            <button
                type="button"
                class=SMALL_BUTTON_CLASS
                aria-haspopup="true"
                aria-expanded=move || open.get().to_string()
                disabled=move || busy.get()
                on:click=move |_| open.update(|o| *o = !*o)
            >
                {format!("{label} ▾")}
            </button>
            {move || {
                let (departments, initial) = (departments.clone(), initial.clone());
                open.get().then(move || {
                    view! {
                        <Suspense fallback=|| ()>
                            <Hop
                                departments=departments
                                initial=initial
                                on_close=Callback::new(move |_| open.set(false))
                                on_save=on_save
                                align_end=align_end
                            />
                        </Suspense>
                    }
                })
            }}
        </span>
    }
    .into_any()
}

/// The pop-up box (pure, no Resource).
/// Below 768px it is pinned to the bottom of the viewport, above the bottom nav (a fixed box with `top: auto` would
/// sit at its in-flow position, off screen for rows lower on the page).
#[component]
fn Hop(
    departments: Vec<DepartmentItem>,
    initial: Option<Vec<String>>,
    on_close: Callback<()>,
    on_save: Callback<(Vec<String>, bool)>,
    align_end: bool,
) -> impl IntoView {
    let all = RwSignal::new(initial.is_none());
    let chosen = RwSignal::new(initial.clone().unwrap_or_default());
    let error = RwSignal::new(false);
    let current = initial.unwrap_or_default();
    // Lưu chỉ sáng khi lựa chọn khác lúc mở (task-ccdc-cai-dat.md, 21/12/2026)
    let goc = (all.get_untracked(), { let mut c = chosen.get_untracked(); c.sort(); c });
    let doi = Memo::new(move |_| {
        let mut c = chosen.get();
        c.sort();
        let now = (all.get(), c);
        now.0 != goc.0 || (!now.0 && now.1 != goc.1)
    });
    let boxes = departments
        .iter()
        .filter(|d| d.is_active || current.contains(&d.id))
        .map(|d| {
            let id = d.id.clone();
            let id_checked = id.clone();
            let dot = format!("background-color:{}", d.color);
            let label = if d.is_active { d.name.clone() } else { format!("{} (ngừng)", d.name) };
            view! {
                <label class="flex min-h-8 cursor-pointer items-center gap-2 text-[0.8125rem]">
                    <input
                        type="checkbox"
                        class=CHECK_CLASS
                        prop:checked=move || !all.get() && chosen.get().contains(&id_checked)
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            error.set(false);
                            // Picking a department leaves "Tất cả bộ phận" and keeps only the picked ones
                            if all.get_untracked() {
                                all.set(false);
                                chosen.set(Vec::new());
                            }
                            chosen.update(|v| {
                                v.retain(|x| *x != id);
                                if on {
                                    v.push(id.clone());
                                }
                            });
                        }
                    />
                    <span class="inline-block size-2 rounded-full" style=dot></span>
                    {label}
                </label>
            }
        })
        .collect_view();
    let side = if align_end { "left-0 md:left-auto md:right-0" } else { "left-0" };
    view! {
        <div class="fixed inset-0 z-20" on:click=move |_| on_close.run(())></div>
        <div
            class=format!("absolute {side} top-full z-30 mt-1 w-56 max-md:fixed max-md:inset-x-3 max-md:top-auto max-md:bottom-[calc(3.5rem+env(safe-area-inset-bottom)+0.75rem)] max-md:mt-0 max-md:max-h-[calc(100dvh-3.5rem-env(safe-area-inset-bottom)-1.5rem)] max-md:overflow-y-auto max-md:w-auto rounded-xl border border-ui-line bg-ui-surface p-3 text-left text-ui-ink shadow-[0_8px_24px_rgba(0,0,0,0.15)]")
            role="dialog"
            aria-label="Chọn bộ phận"
        >
            <label class="flex min-h-8 cursor-pointer items-center gap-2 text-[0.8125rem] font-semibold">
                <input
                    type="checkbox"
                    class=CHECK_CLASS
                    prop:checked=move || all.get()
                    on:change=move |ev| {
                        error.set(false);
                        all.set(event_target_checked(&ev));
                        chosen.set(Vec::new());
                    }
                />
                "Tất cả bộ phận"
            </label>
            <div class="mt-1 flex max-h-56 flex-col overflow-y-auto">{boxes}</div>
            // QT15 reminder: only while the list is limited (the box starts from, and keeps, the stored value)
            <p class="m-0 mt-1 text-xs text-ui-muted" class:hidden=move || all.get() data-testid="dept-qt15-note">
                "Người chưa có bộ phận không dùng được tính năng giới hạn bộ phận."
            </p>
            <p class="mt-1 text-xs text-ui-late-ink" class:hidden=move || !error.get() role="alert">
                "Chọn ít nhất một bộ phận."
            </p>
            <div class="mt-2 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    disabled=move || !doi.get()
                    on:click=move |_| {
                        let is_all = all.get_untracked();
                        let ids = chosen.get_untracked();
                        if !is_all && ids.is_empty() {
                            error.set(true);
                            return;
                        }
                        on_close.run(());
                        on_save.run((ids, is_all));
                    }
                >
                    "Lưu"
                </button>
            </div>
        </div>
    }
}
