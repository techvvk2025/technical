//! Home card "MAINTENANCE REQUIRED" (repairs): open tickets by group and the number closed this month.
//! The numbers cover only the tickets the user may see (decided on the server, same rule as the list).
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::components::format::fmt_int;
use crate::components::ui::{CardError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::sua_chua::api::suachua_summary;

/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Đang mở";

#[component]
pub fn RepairsCard() -> impl IntoView {
    let data = Resource::new(|| (), |_| suachua_summary());
    let href = crate::apps::find("suachua").map(|a| a.href).unwrap_or("/");
    let title = crate::apps::SUACHUA_NAME;
    view! {
        <Suspense fallback=move || view! { <CardFrame title=title scope=SCOPE href=href><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): see home/mod.rs.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) => view! {
                        <CardFrame title=title scope=SCOPE href=href>
                            <CardStats stats=vec![
                                CardStat { label: "Chờ xử lý".into(), value: s.waiting, warn: false },
                                CardStat { label: "Đang sửa".into(), value: s.in_progress, warn: false },
                                // The current tab "Đang chờ" group, named as in the spec until the approval flow (154) changes it
                                CardStat { label: "Đang chờ duyệt".into(), value: s.pending_approval, warn: false },
                            ] />
                            <CardNote>{format!("Đã đóng trong tháng {}: {} phiếu", s.month, fmt_int(s.closed_this_month))}</CardNote>
                        </CardFrame>
                    }
                    .into_any(),
                    // Not allowed to use suachua.view: no card
                    Ok(None) => ().into_any(),
                    Err(_) => view! { <CardFrame title=title scope=SCOPE href=href><CardError /></CardFrame> }.into_any(),
                }
            })}
        </Suspense>
    }
}
