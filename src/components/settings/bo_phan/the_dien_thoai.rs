//! A department as a card (phone, replaces the table row).

use leptos::prelude::*;
use crate::api::departments::DepartmentItem;
use super::chung::SMALL_BTN;
use super::menu::MenuBoPhan;

#[component]
pub(super) fn TheBoPhanDienThoai(
    item: DepartmentItem,
    menu_open: RwSignal<Option<String>>,
    on_edit: Callback<DepartmentItem>,
    on_toggle: Callback<DepartmentItem>,
    on_delete: Callback<DepartmentItem>,
) -> impl IntoView {
    let for_edit = item.clone();
    let for_menu = item.clone();
    let dot = format!("background-color:{}", item.color);
    let name_class = if item.is_active { "text-[0.9375rem] [overflow-wrap:anywhere]" } else { "text-[0.9375rem] text-[#8a9098] [overflow-wrap:anywhere]" };
    let heads = if !item.heads.is_empty() {
        view! { <span>{item.heads.iter().map(|h| format!("★ {h}")).collect::<Vec<_>>().join(", ")}</span> }.into_any()
    } else if item.is_active {
        view! { <span class="rounded-full bg-[#fff1d6] px-2 py-0.5 text-[0.6875rem] text-ui-warn-ink">"Chưa có trưởng"</span> }.into_any()
    } else {
        view! { <span></span> }.into_any()
    };
    view! {
        <article class="the-noi flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5">
            <div class="flex items-center justify-between gap-1.5">
                <span class="flex min-w-0 items-center gap-1.5">
                    <span class="inline-block size-2.5 shrink-0 rounded-full" style=dot></span>
                    <b class=name_class>{item.name.clone()}</b>
                    <span class="shrink-0 text-xs text-ui-ink-3">{item.code.clone()}</span>
                    {(!item.is_active).then(|| view! {
                        <span class="shrink-0 rounded-full bg-ui-chip px-2 py-0.5 text-[0.6875rem] text-ui-ink-3">"Ngừng"</span>
                    })}
                </span>
                <span class="flex shrink-0 gap-1">
                    <button type="button" class=format!("{SMALL_BTN} min-h-[2.125rem]") on:click=move |_| on_edit.run(for_edit.clone())>"Sửa"</button>
                    <MenuBoPhan item=for_menu open=menu_open on_toggle=on_toggle on_delete=on_delete />
                </span>
            </div>
            <div class="flex items-center justify-between gap-2 text-[0.8125rem] text-ui-ink-2">
                {heads}
                <span class="shrink-0 text-xs text-ui-muted">{format!("{} thành viên", item.members)}</span>
            </div>
        </article>
    }
}
