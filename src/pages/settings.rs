use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use crate::api::auth::CurrentUser;
use crate::api::departments::my_department;
use crate::api::settings::{db_schema_warning, role_badge_class, role_label};
use crate::components::equipment_table::TableSkeleton;
use crate::components::settings::nguoi_dung::AccountsPanel;
use crate::components::settings_apps::AppsPanel;
use crate::components::settings_departments::DepartmentsPanel;
use crate::components::settings::{nhat_ky_dang_nhap::LoginLogPanel, nhat_ky_tai::ExportLogPanel, nhat_ky_thay_doi::AuditPanel};
use crate::components::nav::settings_tab_key;
use crate::components::settings_sources::DataSourcesPanel;
use crate::state::UserContext;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let user = expect_context::<UserContext>();

    view! {
        // Không có tiêu đề trang: tên trang đã nằm ở menu (QUẢN TRỊ / tab đang chọn)
        // UserContext là Resource: phải đọc trong Suspense để server và client hydrate khớp nhau
        <Suspense fallback=|| view! { <TableSkeleton /> }>
            {move || match user.0.get() {
                None => view! { <TableSkeleton /> }.into_any(),
                Some(Ok(Some(u))) => {
                    if u.is_admin() {
                        view! { <AdminSettings user=u /> }.into_any()
                    } else {
                        view! { <MyAccount user=u /> }.into_any()
                    }
                }
                _ => view! {
                    <div class="rounded-2xl border border-rose-400/30 bg-rose-400/10 p-5 text-sm text-rose-200" role="alert">
                        "Không tải được thông tin tài khoản. Hãy tải lại trang."
                    </div>
                }
                .into_any(),
            }}
        </Suspense>
    }
}

/// Thẻ thông tin tài khoản của chính người đang xem (mọi vai trò).
#[component]
fn MyAccount(user: CurrentUser) -> impl IntoView {
    let role_text = role_label(&user.role);
    let role_class = role_badge_class(&user.role);
    let mine = Resource::new(|| (), |_| my_department());
    view! {
        <div class="max-w-xl rounded-2xl border border-white/10 bg-slate-900/60 p-6">
            <div class="flex items-center gap-4">
                <div class="flex size-14 items-center justify-center rounded-full bg-cyan-400 text-lg font-semibold text-slate-950">
                    {user.initials()}
                </div>
                <div>
                    <p class="text-lg font-semibold text-white">{user.full_name.clone()}</p>
                    <p class="font-mono text-xs text-slate-400">{format!("@{}", user.username)}</p>
                </div>
            </div>
            <dl class="mt-5 divide-y divide-white/5">
                <div class="flex items-center justify-between py-3">
                    <dt class="text-xs text-slate-400">"Vai trò"</dt>
                    <dd><span class=role_class>{role_text}</span></dd>
                </div>
            </dl>
            <Suspense fallback=|| ()>
                {move || mine.get().and_then(|r| r.ok()).flatten().map(|d| view! {
                    <div class="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/10 bg-white/[0.03] px-4 py-3 text-sm">
                        <span class="text-slate-300">
                            "Bộ phận: "
                            <span class="font-semibold text-white">{d.name.clone()}</span>
                            {d.is_head.then(|| " ★ trưởng bộ phận")}
                        </span>
                        <a href="/my-department" class="text-cyan-300 hover:text-cyan-200">"Bộ phận của tôi ▸"</a>
                    </div>
                })}
            </Suspense>
            <a
                href="/change-password"
                class="mt-4 inline-flex h-10 items-center rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
            >
                "Đổi mật khẩu"
            </a>
            <p class="mt-4 text-xs text-slate-500">
                "Quên mật khẩu hoặc cần đổi vai trò? Liên hệ quản trị viên."
            </p>
        </div>
    }
}

/// Admin: các tab chọn bằng `?tab=<khóa>` trên URL. Thanh tab nằm ở hàng menu con dưới QUẢN TRỊ
/// (`SETTINGS_TABS` trong `components/nav.rs`). Mỗi tab chỉ được dựng (và chỉ gọi server) khi đang chọn.
#[component]
fn AdminSettings(user: CurrentUser) -> impl IntoView {
    let query = use_query_map();
    let warning = Resource::new(|| (), |_| db_schema_warning());
    view! {
        <Suspense fallback=|| ()>
            {move || warning.get().and_then(|r| r.ok()).flatten().map(|msg| view! {
                <div role="alert" class="mb-4 rounded-2xl border border-amber-400/30 bg-amber-400/10 p-4 text-sm text-amber-200">
                    {msg}
                </div>
            })}
        </Suspense>
        {move || {
            let tab = query.get().get("tab");
            match settings_tab_key(tab.as_deref()) {
                "account" => view! { <MyAccount user=user.clone() /> }.into_any(),
                "audit" => view! { <AuditPanel /> }.into_any(),
                "exports" => view! { <ExportLogPanel /> }.into_any(),
                "logins" => view! { <LoginLogPanel /> }.into_any(),
                "sources" => view! { <DataSourcesPanel /> }.into_any(),
                "apps" => view! { <AppsPanel /> }.into_any(),
                "departments" => view! { <DepartmentsPanel /> }.into_any(),
                _ => view! { <AccountsPanel /> }.into_any(),
            }
        }}
    }
}
