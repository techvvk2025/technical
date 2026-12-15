//! Home card "Lịch tiệc": parties today / next 7 days / this month, plus the stage-check note.
//! Own file, own Resource: a slow or failing card never blocks the others.

use leptos::prelude::*;

use crate::components::format::fmt_int;
use crate::components::ui::{CardError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::event_visual::api::events_summary;

const TITLE: &str = "Lịch tiệc";
/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Tính từ hôm nay";

#[component]
pub fn EventsCard() -> impl IntoView {
    let data = Resource::new(|| (), |_| events_summary());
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
                    Err(_) => view! { <CardFrame title=TITLE scope=SCOPE href=href><CardError /></CardFrame> }.into_any(),
                }
            })}
        </Suspense>
    }
}
