//! Home card "MAINTENANCE REQUIRED" (repairs): open tickets by group and the number closed this month.
//! The numbers cover only the tickets the user may see (decided on the server, same rule as the list).
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::components::format::fmt_int;
use crate::components::ui::{errors_visible, CardLoadError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::sua_chua::api::{suachua_summary, RepairSummary};
use crate::state::{FeaturesContext, UserContext};

/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Đang mở";

pub type Data = Resource<Result<Option<RepairSummary>, ServerFnError>>;

/// Feature key that lets the user see this card (checked by `HomePage` and by the fetcher below).
pub const FEATURE: &str = "suachua.overview";

/// Data handle of the card. Must be created in the `HomePage` body, never inside a `Suspend` (hydrate rule, TASK-157):
/// a Resource built after an `.await` takes its shared-context id at a moment that differs between SSR and hydrate.
/// The feature gate lives in the fetcher, so a card the user may not use never calls its server fn
/// (over HTTP that call would be a 403 from `FEATURE_FNS`).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => suachua_summary().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

#[component]
pub fn RepairsCard(data: Data) -> impl IntoView {
    // Taken here (sync, in the component body), awaited only in an error arm: only an Admin sees card errors.
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("suachua").map(|a| a.href).unwrap_or("/");
    let title = crate::apps::SUACHUA_NAME;
    view! {
        <Suspense fallback=move || view! { <CardFrame title=title scope=SCOPE href=href app="suachua"><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): see home/mod.rs.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) => view! {
                        <CardFrame title=title scope=SCOPE href=href app="suachua">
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
                    // Not allowed to use suachua.overview: no card
                    Ok(None) => ().into_any(),
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=title scope=SCOPE href=href app="suachua"><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
