//! Home card "Hồ sơ" (technical records): expired / soon to expire / still valid, from the Google Sheet table kept in
//! memory for 1 hour (shared with the list page). Own file, own Resource: Google trouble only affects this card.

use leptos::prelude::*;

use crate::components::ui::{errors_visible, CardLoadError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::ho_so::api::{hoso_summary, RecordsSummary};
use crate::state::{FeaturesContext, UserContext};

const TITLE: &str = "Hồ sơ";
/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Hiện tại";

pub type Data = Resource<Result<Option<RecordsSummary>, ServerFnError>>;

/// Feature key that lets the user see this card (checked by `HomePage` and by the fetcher below).
pub const FEATURE: &str = "hoso.overview";

/// Data handle of the card. Must be created in the `HomePage` body, never inside a `Suspend` (hydrate rule, TASK-157):
/// a Resource built after an `.await` takes its shared-context id at a moment that differs between SSR and hydrate.
/// The feature gate lives in the fetcher, so a card the user may not use never calls its server fn
/// (over HTTP that call would be a 403 from `FEATURE_FNS`).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => hoso_summary().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

#[component]
pub fn RecordsCard(data: Data) -> impl IntoView {
    // Taken here (sync, in the component body), awaited only in an error arm: only an Admin sees card errors.
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("hoso").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=TITLE scope=SCOPE href=href><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): see home/mod.rs.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) if !s.configured => {
                        let show = errors_visible(user).await;
                        view! {
                            <CardFrame title=TITLE scope=SCOPE href=href><CardLoadError show=show message="Chưa khai báo nguồn dữ liệu" /></CardFrame>
                        }
                        .into_any()
                    }
                    Ok(Some(s)) if s.failed => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=TITLE scope=SCOPE href=href><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                    Ok(Some(s)) => view! {
                        <CardFrame title=TITLE scope=SCOPE href=href>
                            <CardStats stats=vec![
                                CardStat { label: "Hết hạn".into(), value: s.expired as i64, warn: s.expired > 0 },
                                CardStat { label: "Sắp hết hạn".into(), value: s.soon as i64, warn: false },
                                CardStat { label: "Còn hiệu lực".into(), value: s.valid as i64, warn: false },
                            ] />
                            <CardNote>{format!("\"Sắp hết hạn\" = trong {} ngày tới", s.soon_days)}</CardNote>
                        </CardFrame>
                    }
                    .into_any(),
                    // Not allowed to use hoso.overview: no card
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
