//! Home page ("/"): one card per app the user may use (Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ, Năng Lượng).
//! Each card lives in its own file (`card_*.rs`) and loads its own numbers; this file only assembles them.
pub use khoi_nen::home::config;

mod can_xu_ly;
mod card_bao_tri;
mod card_ho_so;
mod card_lich_tiec;
mod card_nang_luong;
mod card_sua_chua;

use leptos::prelude::*;

use crate::browser::hard_navigate;
use crate::components::app_header::AppShell;
use crate::components::mua::LoiChuc;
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
                <LoiChuc />
                // The list of cards depends on a Resource (`features`), so it is built inside Suspense. The cards only receive
                // ready-made Resource handles: no Resource may be created after the `.await` below.
                <Suspense fallback=|| view! { <div class="min-h-[10.25rem]" aria-busy="true"></div> }>
                    // Direct `Suspend` (not `move || Suspend`): the closure form re-ran the children 3 times in SSR,
                    // so every card's Resource fetched 3 times per page view.
                    {Suspend::new(async move {
                        match features.0.await {
                            Ok(list) => {
                                // Thứ tự thẻ của người này (Tài khoản của tôi › Thứ tự thẻ)
                                let order = card_order(&user.0.await.ok().flatten().map(|u| u.card_order).unwrap_or_default());
                                let has = |key: &str| list.iter().any(|f| f == key);
                                let mut cards: Vec<AnyView> = Vec::new();
                                for key in order {
                                    match key {
                                        "maintenance" if has(card_bao_tri::FEATURE) => cards.push(view! { <MaintenanceCard data=maintenance /> }.into_any()),
                                        "suachua" if has(card_sua_chua::FEATURE) => cards.push(view! { <RepairsCard data=repairs /> }.into_any()),
                                        "events" if has(card_lich_tiec::FEATURE) => cards.push(view! { <EventsCard data=events /> }.into_any()),
                                        "hoso" if has(card_ho_so::FEATURE) => cards.push(view! { <RecordsCard data=records /> }.into_any()),
                                        "nangluong" if has(card_nang_luong::FEATURE) => cards.push(view! { <EnergyCard data=energy /> }.into_any()),
                                        _ => {}
                                    }
                                }
                                card_grid(cards).into_any()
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

/// Lưới thẻ, luôn kín hàng: điện thoại 1 cột, màn hình vừa 2 cột (thẻ lẻ cuối chiếm cả hàng), màn hình rộng xếp theo số
/// thẻ được xem (5 thẻ = 3 trên, 2 dưới). Thẻ không được xem thì không để hở ô (T9).
fn card_grid(cards: Vec<AnyView>) -> Option<AnyView> {
    let n = cards.len();
    let cells = cards.into_iter().enumerate().map(|(i, c)| view! { <div class=cell_class(i, n)>{c}</div> }).collect_view();
    (n > 0).then(|| view! { <div class="grid grid-cols-1 gap-3 md:grid-cols-2 md:gap-4 xl:grid-cols-6">{cells}</div> }.into_any())
}

/// Bề ngang của thẻ thứ `i` trong `n` thẻ (lưới 6 phần ở màn hình rộng).
fn cell_class(i: usize, n: usize) -> &'static str {
    let last_odd = n % 2 == 1 && i + 1 == n;
    let third = n == 3 || (n >= 5 && i < 3);
    match (third, last_odd) {
        (true, true) => "min-w-0 md:col-span-2 xl:col-span-2",
        (true, false) => "min-w-0 xl:col-span-2",
        (false, true) if n == 1 => "min-w-0 md:col-span-2 xl:col-span-6",
        (false, true) => "min-w-0 md:col-span-2 xl:col-span-3",
        (false, false) => "min-w-0 xl:col-span-3",
    }
}

#[cfg(test)]
mod tests {
    use super::cell_class;

    #[test]
    fn hang_the_luon_kin() {
        for n in 1..=5 {
            let rong = |c: &str| c.rsplit("xl:col-span-").next().unwrap().parse::<usize>().unwrap();
            let tong: usize = (0..n).map(|i| rong(cell_class(i, n))).sum();
            assert_eq!(tong % 6, 0, "{n} thẻ phải kín hàng ở màn hình rộng");
            let vua: usize = (0..n).map(|i| if cell_class(i, n).contains("md:col-span-2") { 2 } else { 1 }).sum();
            assert_eq!(vua % 2, 0, "{n} thẻ phải kín hàng ở màn hình vừa");
        }
    }
}
