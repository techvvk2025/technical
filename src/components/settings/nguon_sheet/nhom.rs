//! Nhóm các nguồn theo loại.

use leptos::prelude::*;
use crate::api::sheet_sources::{SheetSourceItem, KINDS};
use super::chung::kind_label;
use super::the_nguon::SourceCard;

#[component]
pub(super) fn SourceGroups(
    items: Vec<SheetSourceItem>,
    form_open: RwSignal<Option<Option<SheetSourceItem>>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let on_sync = Callback::new(move |i: SheetSourceItem| sync_target.set(Some(i)));
    let on_edit = Callback::new(move |i: SheetSourceItem| form_open.set(Some(Some(i))));
    let on_delete = Callback::new(move |i: SheetSourceItem| delete_target.set(Some(i)));

    let groups = KINDS
        .iter()
        .map(|kind| {
            let in_group: Vec<SheetSourceItem> = items.iter().filter(|i| i.kind == *kind).cloned().collect();
            let body = if in_group.is_empty() {
                view! { <p class="rounded-2xl border border-dashed border-white/10 p-4 text-sm text-slate-500">"Chưa có nguồn nào."</p> }
                    .into_any()
            } else {
                let cards = in_group
                    .into_iter()
                    .map(|item| {
                        view! { <SourceCard item=item on_edit=on_edit on_delete=on_delete on_sync=on_sync on_changed=on_changed /> }
                    })
                    .collect_view();
                view! { <div class="space-y-3">{cards}</div> }.into_any()
            };
            view! {
                <section class="mb-6">
                    <h3 class="mb-2 text-sm font-semibold text-white">{kind_label(kind)}</h3>
                    {body}
                </section>
            }
        })
        .collect_view();

    view! { {groups} }
}
