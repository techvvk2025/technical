//! Ô Năng Lượng: hàng tiêu đề cột + 4 nhóm nguồn + Chỉ số điện tòa nhà (chưa chốt tên cột: chờ bổ sung, G5).

use leptos::prelude::*;
use crate::api::sheet_sources::SheetSourceItem;
use crate::nang_luong::cot::KINDS;
use super::chung::{ShareInfo, ROW_GRID};
use super::form_nguon::FormTarget;
use super::nhom_nguon::NhomNguon;

#[component]
pub(super) fn ONangLuong(
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    form_open: RwSignal<Option<FormTarget>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let groups = KINDS
        .iter()
        .map(|kind| {
            view! {
                <NhomNguon
                    kind=*kind
                    items=items.clone()
                    share=share.clone()
                    keys_failed=keys_failed
                    form_open=form_open
                    delete_target=delete_target
                    sync_target=sync_target
                    on_changed=on_changed
                />
            }
        })
        .collect_view();
    view! {
        <div class="overflow-x-auto" data-testid="o-nang-luong">
            <div class="min-w-[61.25rem]">
                <div class=format!("{ROW_GRID} mb-3 border-b border-white/10 pb-2 text-xs font-semibold uppercase tracking-wide text-slate-400")>
                    <span>"Nguồn"</span>
                    <span>"Trạng thái"</span>
                    <span>"Tự đồng bộ"</span>
                    <span>"Lần gần nhất"</span>
                    <span></span>
                </div>
                {groups}
                <section class="mb-6" data-testid="nhom-nguon" data-kind="toa-nha">
                    <div class="mb-2 flex items-center gap-3">
                        <h3 class="text-sm font-semibold text-white">"Chỉ số điện tòa nhà"</h3>
                        <span class="text-xs text-slate-400">"0 nguồn"</span>
                    </div>
                    <p class="border-t border-white/10 py-4 text-sm text-slate-500">"Chờ bổ sung"</p>
                </section>
            </div>
        </div>
    }
}
