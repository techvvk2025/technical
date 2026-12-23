//! Home page ("/"): one card per app the user may use (Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ, Năng Lượng).
//! Each card lives in its own file (`card_*.rs`) and loads its own numbers; this file only assembles them.
pub mod config;

mod can_xu_ly;
mod card_bao_tri;
mod card_ho_so;
mod card_lich_tiec;
mod card_nang_luong;
mod card_sua_chua;

use leptos::prelude::*;

use crate::browser::hard_navigate;
use crate::components::app_header::AppShell;
use crate::components::ui::errors_visible;
use crate::state::{FeaturesContext, UserContext};
pub use can_xu_ly::CanXuLyCaiDatPage;
use card_bao_tri::MaintenanceCard;
use card_ho_so::RecordsCard;
use card_lich_tiec::EventsCard;
use card_nang_luong::EnergyCard;
use card_sua_chua::RepairsCard;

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

    // The card Resources are created here, at the page body and before any `.await` (hydrate rule, TASK-157):
    // a Resource built inside the `Suspend` below would take its id when the data arrives, which can differ between SSR and hydrate.
    let maintenance = card_bao_tri::resource(features);
    let repairs = card_sua_chua::resource(features);
    let events = card_lich_tiec::resource(features);
    let records = card_ho_so::resource(features);
    let energy = card_nang_luong::resource(features);
    let todo = can_xu_ly::resource();

    view! {
        <AppShell>
            // Spacing per Main.dc.html (desktop 28/32/40) and Mobile.dc.html (16)
            <main class="flex flex-1 flex-col gap-6 p-4 md:px-8 md:pb-10 md:pt-7">
                // The list of cards depends on a Resource (`features`), so it is built inside Suspense. The cards only receive
                // ready-made Resource handles: no Resource may be created after the `.await` below.
                <Suspense fallback=|| view! { <div class="min-h-[164px]" aria-busy="true"></div> }>
                    // Direct `Suspend` (not `move || Suspend`): the closure form re-ran the children 3 times in SSR,
                    // so every card's Resource fetched 3 times per page view.
                    {Suspend::new(async move {
                        match features.0.await {
                            Ok(list) => {
                                let has = |key: &str| list.iter().any(|f| f == key);
                                view! {
                                    // auto-fit: a hidden card leaves no gap (T9); a phone (< 440px) gets one column
                                    <div class="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3 md:gap-4">
                                        {has(card_bao_tri::FEATURE).then(|| view! { <MaintenanceCard data=maintenance /> })}
                                        {has(card_sua_chua::FEATURE).then(|| view! { <RepairsCard data=repairs /> })}
                                        {has(card_lich_tiec::FEATURE).then(|| view! { <EventsCard data=events /> })}
                                        {has(card_ho_so::FEATURE).then(|| view! { <RecordsCard data=records /> })}
                                        // Hàng riêng, rộng hết bề ngang
                                        {has(card_nang_luong::FEATURE).then(|| view! { <div class="col-span-full"><EnergyCard data=energy /></div> })}
                                    </div>
                                }
                                .into_any()
                            }
                            Err(_) => {
                                let show = errors_visible(user).await;
                                show.then(|| view! { <p class="text-sm text-ui-muted">"Không tải được"</p> }).into_any()
                            }
                        }
                    })}
                </Suspense>
                <can_xu_ly::CanXuLy data=todo />
            </main>
        </AppShell>
    }
}
