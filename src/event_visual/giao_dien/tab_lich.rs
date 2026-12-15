//! Hai tab "Lịch tháng" / "Lịch tuần" đầu trang Lịch tiệc.

use leptos::prelude::*;
use leptos_router::components::A;

/// Hai thẻ ở đầu trang: Lịch Tháng (mặc định) và Lịch Tuần.
#[component]
pub(super) fn CalTabs(week: bool) -> impl IntoView {
    view! {
        <div class="lt-tabs">
            <A href="/events" attr:class=if week { "lt-tab" } else { "lt-tab on" }>"LỊCH THÁNG"</A>
            <A href="/events/week" attr:class=if week { "lt-tab on" } else { "lt-tab" }>"LỊCH TUẦN"</A>
        </div>
    }
}
