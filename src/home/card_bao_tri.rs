//! Home card "Bảo trì": jobs of the current month (Đã hoàn thành · Sắp đến hạn · Trễ hạn) and a progress line.
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::api::maintenance_summary::{maintenance_summary, MaintenanceSummary};
use crate::state::{FeaturesContext, UserContext};
use crate::components::ui::{errors_visible, CardLoadError, CardFrame, CardLoading, CardProgress, CardStat, CardStats};

const TITLE: &str = "Bảo trì";

pub type Data = Resource<Result<Option<MaintenanceSummary>, ServerFnError>>;

/// Feature key that lets the user see this card (checked by `HomePage` and by the fetcher below).
pub const FEATURE: &str = "maintenance.overview";

/// Data handle of the card. Must be created in the `HomePage` body, never inside a `Suspend` (hydrate rule, TASK-157):
/// a Resource built after an `.await` takes its shared-context id at a moment that differs between SSR and hydrate.
/// The feature gate lives in the fetcher, so a card the user may not use never calls its server fn
/// (over HTTP that call would be a 403 from `FEATURE_FNS`).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => maintenance_summary().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

#[component]
pub fn MaintenanceCard(data: Data) -> impl IntoView {
    // Taken here (sync, in the component body), awaited only in an error arm: only an Admin sees card errors.
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("maintenance").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=TITLE scope="\u{a0}" href=href app="maintenance"><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): the closure form re-ran the children 3 times in SSR.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) => {
                        let plan = s.plan();
                        view! {
                            <CardFrame title=TITLE scope=s.label href=href app="maintenance">
                                <CardStats stats=vec![
                                    CardStat { label: "Đã hoàn thành".into(), value: s.done, warn: false },
                                    CardStat { label: "Sắp đến hạn".into(), value: s.upcoming, warn: false },
                                    CardStat { label: "Trễ hạn".into(), value: s.late, warn: s.late > 0 },
                                ] />
                                <CardProgress label="Tiến độ" unit="việc" done=s.done total=plan />
                            </CardFrame>
                        }
                        .into_any()
                    }
                    // Not allowed to use maintenance.overview: no card
                    Ok(None) => ().into_any(),
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=TITLE scope="\u{a0}" href=href app="maintenance"><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
