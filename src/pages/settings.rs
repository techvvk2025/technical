use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::api::auth::CurrentUser;
use crate::api::settings::db_schema_warning;
use crate::components::equipment_table::TableSkeleton;
use crate::components::settings::nguoi_dung::AccountsPanel;
use crate::components::settings::bo_phan::DepartmentsPanel;
use crate::components::settings::cai_dat_ung_dung::AppsPanel;
use crate::components::settings::nhat_ky_thay_doi::AuditPanel;
use crate::components::settings::tai_khoan::TaiKhoanCuaToi;
use crate::components::nav::settings_tab_key;
use crate::components::ssr_once::reactive_view;
use crate::components::settings::nguon_du_lieu::DataSourcesPanel;
use crate::state::UserContext;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let user = expect_context::<UserContext>();

    view! {
        // Không có tiêu đề trang: tên trang đã nằm ở menu (QUẢN TRỊ / tab đang chọn)
        // UserContext là Resource: phải đọc trong Suspense để server và client hydrate khớp nhau
        // Direct `Suspend` (not `move ||`): the server builds the page once, not once per resolve pass
        <Suspense fallback=|| view! { <TableSkeleton /> }>
            {Suspend::new(async move {
                match user.0.await {
                    Ok(Some(u)) => {
                        if u.is_admin() {
                            view! { <AdminSettings user=u /> }.into_any()
                        } else {
                            view! { <TaiKhoanCuaToi user=u /> }.into_any()
                        }
                    }
                    // Role unknown (cannot be an Admin): a generic sentence only, no internal detail. Same
                    // `ErrorNotice` colours, readable inside `.theme-warm`.
                    _ => view! {
                        <div class="rounded-2xl border border-rose-400/30 bg-rose-400/10 p-5 text-sm text-rose-200">
                            "Không tải được thông tin tài khoản. Hãy tải lại trang."
                        </div>
                    }
                    .into_any(),
                }
            })}
        </Suspense>
    }
}

/// Admin: các tab chọn bằng `?tab=<khóa>` trên URL. Thanh tab nằm ở hàng menu con dưới QUẢN TRỊ
/// (`SETTINGS_TABS` trong `components/nav.rs`). Mỗi tab chỉ được dựng (và chỉ gọi server) khi đang chọn.
#[component]
fn AdminSettings(user: CurrentUser) -> impl IntoView {
    let query = use_query_map();
    let warning = Resource::new(|| (), |_| db_schema_warning());
    // Chỉ đổi khi `?tab=` đổi: các tham số con (như `?o=` của Nguồn dữ liệu) không dựng lại cả tab
    let tab_key = Memo::new(move |_| settings_tab_key(query.get().get("tab").as_deref()));
    view! {
        <Suspense fallback=|| ()>
            {move || warning.get().and_then(|r| r.ok()).flatten().map(|msg| view! {
                <div role="alert" class="mb-4 rounded-2xl border border-amber-400/30 bg-amber-400/10 p-4 text-sm text-amber-200">
                    {msg}
                </div>
            })}
        </Suspense>
        {reactive_view(move || panel_for(tab_key.get(), user.clone()))}
    }
}

fn panel_for(key: &'static str, user: CurrentUser) -> AnyView {
    match key {
        "account" => view! { <TaiKhoanCuaToi user=user /> }.into_any(),
        "audit" => view! { <AuditPanel /> }.into_any(),
        "sources" => view! { <DataSourcesPanel /> }.into_any(),
        "apps" => view! { <AppsPanel /> }.into_any(),
        "departments" => view! { <DepartmentsPanel /> }.into_any(),
        _ => view! { <AccountsPanel /> }.into_any(),
    }
}
