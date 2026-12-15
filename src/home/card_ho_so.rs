//! Home card "Hồ sơ" (technical records): expired / soon to expire / still valid, from the Google Sheet table kept in
//! memory for 1 hour (shared with the list page). Own file, own Resource: Google trouble only affects this card.

use leptos::prelude::*;

use crate::components::ui::{CardError, CardFrame, CardLoading, CardNote, CardStat, CardStats};
use crate::ho_so::api::hoso_summary;

const TITLE: &str = "Hồ sơ";
/// Scope text (top right), also shown while loading and on error.
const SCOPE: &str = "Hiện tại";

#[component]
pub fn RecordsCard() -> impl IntoView {
    let data = Resource::new(|| (), |_| hoso_summary());
    let href = crate::apps::find("hoso").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=TITLE scope=SCOPE href=href><CardLoading /></CardFrame> }>
            // Direct `Suspend` (not `move || Suspend`): see home/mod.rs.
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(s)) if !s.configured => view! {
                        <CardFrame title=TITLE scope=SCOPE href=href><CardError message="Chưa khai báo nguồn dữ liệu" /></CardFrame>
                    }
                    .into_any(),
                    Ok(Some(s)) if s.failed => view! { <CardFrame title=TITLE scope=SCOPE href=href><CardError /></CardFrame> }.into_any(),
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
                    // Not allowed to use hoso.view: no card
                    Ok(None) => ().into_any(),
                    Err(_) => view! { <CardFrame title=TITLE scope=SCOPE href=href><CardError /></CardFrame> }.into_any(),
                }
            })}
        </Suspense>
    }
}
