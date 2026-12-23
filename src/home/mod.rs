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
use crate::components::nav::card_order;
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
                                // Thứ tự thẻ của người này (Tài khoản của tôi › Thứ tự thẻ)
                                let order = card_order(&user.0.await.ok().flatten().map(|u| u.card_order).unwrap_or_default());
                                let has = |key: &str| list.iter().any(|f| f == key);
                                // Thẻ Năng Lượng rộng hết bề ngang: các thẻ nhỏ trước và sau nó là hai lưới riêng, không để hở ô
                                let mut rows: Vec<AnyView> = Vec::new();
                                let mut small: Vec<AnyView> = Vec::new();
                                for key in order {
                                    match key {
                                        "maintenance" if has(card_bao_tri::FEATURE) => small.push(view! { <MaintenanceCard data=maintenance /> }.into_any()),
                                        "suachua" if has(card_sua_chua::FEATURE) => small.push(view! { <RepairsCard data=repairs /> }.into_any()),
                                        "events" if has(card_lich_tiec::FEATURE) => small.push(view! { <EventsCard data=events /> }.into_any()),
                                        "hoso" if has(card_ho_so::FEATURE) => small.push(view! { <RecordsCard data=records /> }.into_any()),
                                        "nangluong" if has(card_nang_luong::FEATURE) => {
                                            rows.extend(card_grid(std::mem::take(&mut small)));
                                            rows.push(view! { <EnergyCard data=energy /> }.into_any());
                                        }
                                        _ => {}
                                    }
                                }
                                rows.extend(card_grid(small));
                                view! { <div class="flex flex-col gap-3 md:gap-4">{rows}</div> }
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

/// Lưới các thẻ nhỏ. auto-fit: a hidden card leaves no gap (T9); a phone (< 440px) gets one column.
fn card_grid(cards: Vec<AnyView>) -> Option<AnyView> {
    (!cards.is_empty()).then(|| view! { <div class="grid grid-cols-[repeat(auto-fit,minmax(220px,1fr))] gap-3 md:gap-4">{cards}</div> }.into_any())
}
