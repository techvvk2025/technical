//! Tab "Nguồn Google Sheet" trong Cài đặt (chỉ Admin). Dùng các hàm server trong `api::sheet_sources`.

mod chung;
mod form_nguon;
mod ket_qua_kiem_tra;
mod nhom;
mod tai_khoan_dich_vu;
mod the_nguon;
mod xoa_nguon;

use leptos::prelude::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::sheet_sync_modal::SheetSyncModal;
use crate::api::sheet_sources::{list_sheet_sources, sheet_account_info, SheetSourceItem};
use self::chung::SUBMIT_CLASS;
use self::tai_khoan_dich_vu::AccountBox;
use self::nhom::SourceGroups;
use self::form_nguon::SourceFormModal;
use self::xoa_nguon::DeleteSourceModal;

#[component]
pub fn SheetSourcesPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let list = Resource::new(move || refresh.get(), |_| list_sheet_sources());
    let account = Resource::new(|| (), |_| sheet_account_info());
    // None = không mở; Some(None) = thêm mới; Some(Some(item)) = sửa
    let form_open = RwSignal::new(None::<Option<SheetSourceItem>>);
    let delete_target = RwSignal::new(None::<SheetSourceItem>);
    // Nguồn đang mở hộp thoại đồng bộ
    let sync_target = RwSignal::new(None::<SheetSourceItem>);
    let on_changed = Callback::new(move |_: ()| refresh.update(|n| *n += 1));

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                account.get().map(|result| match result {
                    Ok(a) => view! { <AccountBox email=a.service_account_email /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không đọc được thông tin Service Account." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>

        <div class="mb-4 flex justify-end">
            <button type="button" class=SUBMIT_CLASS on:click=move |_| form_open.set(Some(None))>
                "+ Thêm nguồn"
            </button>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                list.get().map(|result| match result {
                    Ok(items) => view! {
                        <SourceGroups
                            items=items
                            form_open=form_open
                            delete_target=delete_target
                            sync_target=sync_target
                            on_changed=on_changed
                        />
                    }
                    .into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được danh sách nguồn." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>

        {move || {
            form_open.get().map(|target| view! {
                <SourceFormModal
                    item=target
                    on_close=Callback::new(move |_| form_open.set(None))
                    on_saved=Callback::new(move |_| {
                        form_open.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
        {move || {
            sync_target.get().map(|item| view! {
                <SheetSyncModal
                    source_id=item.id.clone()
                    kind=item.kind.clone()
                    label=item.label.clone()
                    on_close=Callback::new(move |_| sync_target.set(None))
                    on_done=on_changed
                />
            })
        }}
        {move || {
            delete_target.get().map(|item| view! {
                <DeleteSourceModal
                    item=item
                    on_close=Callback::new(move |_| delete_target.set(None))
                    on_done=Callback::new(move |_| {
                        delete_target.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
    }
}
