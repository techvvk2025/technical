//! Trang chủ ("/", cũng mở được ở "/overview"): các khối theo tính năng người dùng được dùng
//! (thẻ số, biểu đồ tuần, sắp đến hạn, theo nhóm, lịch tiệc, sự kiện tuần, hoạt động gần đây), chân trang.
pub mod blocks;
pub mod config;

use leptos::prelude::*;

use crate::browser::hard_navigate;
use crate::components::app_header::{now_hhmm, AppShell};
use crate::components::equipment_table::TableSkeleton;
use crate::state::{AppState, FeaturesContext, UserContext};
use blocks::HomeBlocks;
use config::FOOTER_RIGHT;

#[component]
pub fn HomePage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();

    // Same safety net as Frame: session expired while the page is open.
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    let loaded_at = RwSignal::new("--:--".to_string());
    Effect::new(move |_| {
        if features.0.get().is_some() {
            loaded_at.set(now_hhmm());
        }
    });

    view! {
        <AppShell>
        <div class="theme-warm flex flex-1 flex-col overflow-x-hidden text-slate-100">
            // Lề theo bản vẽ: điện thoại 16px, máy tính 32px
            <main class="flex-1 space-y-3 p-4 sm:space-y-4 md:px-8 md:pb-10 md:pt-7">
                // Chỉ dựng các khối khi đã biết danh sách tính năng được dùng: tính năng bị tắt thì khối của nó ẩn hẳn
                <Suspense fallback=|| view! { <TableSkeleton /> }>
                    {move || features.0.get().map(|r| match r {
                        Ok(list) => view! { <HomeBlocks features=list /> }.into_any(),
                        Err(_) => ().into_any(),
                    })}
                </Suspense>
            </main>
            <HomeFooter loaded_at=loaded_at.into() />
        </div>
        </AppShell>
    }
}

#[component]
fn HomeFooter(loaded_at: Signal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    view! {
        <footer class="flex flex-wrap items-center justify-between gap-2 border-t border-white/10 px-4 py-2 text-[11px] uppercase tracking-widest text-slate-500 lg:px-6">
            <span class="flex items-center gap-2">
                <span class="size-2 rounded-full bg-emerald-400"></span>
                {move || format!("HỆ THỐNG ỔN ĐỊNH • CẬP NHẬT {} • NĂM {}", loaded_at.get(), state.year.get())}
            </span>
            <span>{FOOTER_RIGHT}</span>
        </footer>
    }
}
