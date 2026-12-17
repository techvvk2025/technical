//! Tab "Nhật ký thay đổi" trong Cài đặt: đầu trang + bộ lọc, bảng/thẻ ở file con.

mod bang;
mod bo_loc;
mod hang;
mod the;

use leptos::prelude::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::api::settings::{list_audit_actors, list_audit_log, AuditFilter};
use self::bang::AuditTable;
use self::bo_loc::BoLocNhatKy;

/// Nhật ký thay đổi dữ liệu: ai, lúc nào, làm gì, trước và sau.
#[component]
pub fn AuditPanel() -> impl IntoView {
    let filter = RwSignal::new(AuditFilter::default());
    let actors = Resource::new(|| (), |_| list_audit_actors());
    let page = Resource::new(move || filter.get(), |f| list_audit_log(f));

    view! {
        <div class="flex flex-col gap-3">
            <BoLocNhatKy filter=filter actors=actors />
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    page.get().map(|result| match result {
                        Ok(data) => view! { <AuditTable data=data filter=filter /> }.into_any(),
                        Err(e) => view! {
                            <ErrorNotice title="Không tải được nhật ký." message=e.to_string() />
                        }
                        .into_any(),
                    })
                }}
            </Transition>
        </div>
    }
}
