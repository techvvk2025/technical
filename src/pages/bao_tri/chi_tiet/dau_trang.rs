//! Device page header: ID, name, Group + Type labels on the left; "Sửa" and "Ẩn thiết bị" on the right, each only when the
//! user holds its own feature key.

use leptos::prelude::*;

use super::anh::AnhThietBi;

const CHIP: &str = "whitespace-nowrap rounded-full bg-[#efeeea] px-[7px] py-px text-[0.6875rem] text-ui-ink-3 md:px-[0.5625rem] md:py-0.5 md:text-xs";

/// Plain component: it gets the loaded values. `type_label = None` shows only the Group label.
#[component]
pub fn DauTrang(
    code: String,
    name: String,
    group_name: String,
    type_label: Option<String>,
    anh: Option<String>,
    on_anh: Callback<()>,
    can_update: bool,
    can_hide: bool,
    on_edit: Callback<()>,
    on_hide: Callback<()>,
) -> impl IntoView {
    let type_chip = type_label
        .filter(|t| !t.trim().is_empty())
        .map(|t| view! { <span class=CHIP>{t}</span> });
    view! {
        <div class="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
            <div class="flex min-w-0 items-start gap-3 md:gap-4">
            <AnhThietBi code=code.clone() name=name.clone() anh can_update on_change=on_anh />
            <div class="min-w-0">
                <div class="font-mono text-sm font-semibold text-ui-accent">{code}</div>
                <h1 class="m-0 mb-1 break-words text-xl font-bold md:mb-1.5 md:mt-0.5 md:text-[1.625rem]">{name}</h1>
                <div class="flex flex-wrap gap-1.5">
                    <span class=CHIP>{group_name}</span>
                    {type_chip}
                </div>
            </div>
            </div>
            {(can_update || can_hide)
                .then(|| {
                    view! {
                        <div class="flex w-full gap-2 md:w-auto">
                            {can_update
                                .then(|| {
                                    view! {
                                        <button
                                            type="button"
                                            class="h-[2.375rem] flex-1 rounded-[10px] border border-ui-line-strong bg-ui-surface px-3.5 text-sm font-semibold text-ui-ink md:flex-none"
                                            on:click=move |_| on_edit.run(())
                                        >
                                            "Sửa"
                                        </button>
                                    }
                                })}
                            {can_hide
                                .then(|| {
                                    view! {
                                        <button
                                            type="button"
                                            class="h-[2.375rem] flex-1 rounded-[10px] border border-[#f0c9b8] bg-ui-surface px-3.5 text-sm font-semibold text-ui-late-ink md:flex-none"
                                            on:click=move |_| on_hide.run(())
                                        >
                                            "Ẩn thiết bị"
                                        </button>
                                    }
                                })}
                        </div>
                    }
                })}
        </div>
    }
}
