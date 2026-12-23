//! Ô Bảo trì: hàng tiêu đề cột + 3 nhóm (Danh sách thiết bị · Lịch sử bảo trì · Lịch sử sửa chữa).

use leptos::prelude::*;
use crate::api::sheet_sources::SheetSourceItem;
use super::chung::{ShareInfo, ROW_GRID};
use super::form_nguon::FormTarget;
use super::nhom_nguon::NhomNguon;

const GROUPS: [&str; 3] = ["equipment", "maintenance_log", "repair_log"];

#[component]
pub(super) fn OBaoTri(
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    form_open: RwSignal<Option<FormTarget>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let groups = GROUPS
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
        <div class="overflow-x-auto" data-testid="o-bao-tri">
            <div class="min-w-[61.25rem]">
                <div class=format!("{ROW_GRID} mb-3 border-b border-white/10 pb-2 text-xs font-semibold uppercase tracking-wide text-slate-400")>
                    <span>"Nguồn"</span>
                    <span>"Trạng thái"</span>
                    <span>"Tự đồng bộ"</span>
                    <span>"Lần gần nhất"</span>
                    <span></span>
                </div>
                {groups}
            </div>
        </div>
    }
}
