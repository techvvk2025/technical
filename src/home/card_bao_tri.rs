//! Home card "Bảo trì": jobs of the current month (Đã hoàn thành · Sắp đến hạn · Trễ hạn) and a progress line.
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::api::maintenance_summary::maintenance_summary;
use crate::components::ui::{CardError, CardFrame, CardLoading, CardProgress, CardStat, CardStats};

const TITLE: &str = "Bảo trì";

#[component]
pub fn MaintenanceCard() -> impl IntoView {
    // Resource at the component body (hydrate rule 3); only plain values are used after `.await`.
    let data = Resource::new(|| (), |_| maintenance_summary());
    let href = crate::apps::find("maintenance").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=TITLE scope="\u{a0}" href=href><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): the closure form re-ran the children 3 times in SSR.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) => {
                        let plan = s.plan();
                        view! {
                            <CardFrame title=TITLE scope=s.label href=href>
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
                    Err(_) => view! { <CardFrame title=TITLE scope="\u{a0}" href=href><CardError /></CardFrame> }.into_any(),
                }
            })}
        </Suspense>
    }
}
