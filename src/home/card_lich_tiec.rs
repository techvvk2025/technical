//! Home card "Lịch tiệc": parties today / next 7 days / this month, plus the stage-check note.
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::components::format::fmt_int;
use crate::components::ui::{errors_visible, CardLoadError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::event_visual::api::{events_summary, EventsSummary};
use crate::state::{FeaturesContext, UserContext};

const TITLE: &str = "Lịch tiệc";
/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Tính từ hôm nay";

pub type Data = Resource<Result<Option<EventsSummary>, ServerFnError>>;

/// Feature key that lets the user see this card (checked by `HomePage` and by the fetcher below).
pub const FEATURE: &str = "events.week";

/// Data handle of the card. Must be created in the `HomePage` body, never inside a `Suspend` (hydrate rule, TASK-157):
/// a Resource built after an `.await` takes its shared-context id at a moment that differs between SSR and hydrate.
/// The feature gate lives in the fetcher, so a card the user may not use never calls its server fn
/// (over HTTP that call would be a 403 from `FEATURE_FNS`).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => events_summary().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

#[component]
pub fn EventsCard(data: Data) -> impl IntoView {
    // Taken here (sync, in the component body), awaited only in an error arm: only an Admin sees card errors.
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("events").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=TITLE scope=SCOPE href=href><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): the closure form re-ran the children 3 times in SSR.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) => {
                        let stage_check = s.stage_check;
                        view! {
                            <CardFrame title=TITLE scope=SCOPE href=href>
                                <CardStats stats=vec![
                                    CardStat { label: "Hôm nay".into(), value: s.today, warn: false },
                                    CardStat { label: "7 ngày tới".into(), value: s.next_7_days, warn: false },
                                    CardStat { label: format!("Tháng {}", s.month), value: s.rest_of_month, warn: false },
                                ] />
                                {if stage_check > 0 {
                                    view! { <CardNote warn=true>{format!("{} tiệc cần kiểm tra sân khấu", fmt_int(stage_check))}</CardNote> }
                                        .into_any()
                                } else {
                                    view! { <CardNote>"Không có tiệc cần kiểm tra sân khấu"</CardNote> }.into_any()
                                }}
                            </CardFrame>
                        }
                        .into_any()
                    }
                    // Not allowed to use events.week: no card
                    Ok(None) => ().into_any(),
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=TITLE scope=SCOPE href=href><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
