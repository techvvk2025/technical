//! Period select boxes (month 1-12 / quarter 1-4, and year). The chosen period lives on the URL (`?ky=q4&nam=2026`),
//! so F5 and shared links keep it.

use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;

use super::period::{with_period, year_options, Ky, Period, PeriodQuery};
use crate::api::period::{period_years, PeriodYears};

/// Raw period from the URL (no defaults). Pages send `ky`/`nam` as they are to their server functions,
/// which fill the gaps with `PeriodQuery::resolve`.
///
/// Deliberately not a `Memo`: a Memo created inside a component is owned by that component and is disposed with it, and
/// a later read from async/Suspense code panics ("you tried to access a reactive value which was defined at ...")
/// and wedges SSR under load. This handle only holds the router's long-lived `search` signal and parses on every read.
pub fn use_period_query() -> PeriodQueryHandle {
    PeriodQueryHandle { search: use_location().search }
}

/// Copy handle that reads the period from the URL query (see `use_period_query`).
#[derive(Clone, Copy)]
pub struct PeriodQueryHandle {
    search: Memo<String>,
}

impl PeriodQueryHandle {
    /// Tracked read (use inside views / closures).
    pub fn get(&self) -> PeriodQuery {
        PeriodQuery::from_search(&self.search.get())
    }
}

/// Year list of one app, shared by everything on a page that needs it (period boxes, labels, cards).
#[derive(Clone, Copy)]
pub struct PeriodYearsSource {
    app: &'static str,
    resource: Resource<Result<PeriodYears, ServerFnError>>,
}

/// Creates the year-list Resource for `app` and shares it with the components below (call it at component level,
/// outside any `Suspense`/`Suspend`). `PeriodSelect` for the same app then reuses it instead of fetching again.
/// Read the returned Resource only inside `<Suspense>`/`<Transition>`.
pub fn provide_period_years(app: &'static str) -> Resource<Result<PeriodYears, ServerFnError>> {
    let resource = Resource::new(move || app, |a| period_years(a.to_string()));
    provide_context(PeriodYearsSource { app, resource });
    resource
}

/// The shared year list when a parent provided one for `app`, otherwise a new Resource.
fn use_period_years(app: &'static str) -> Resource<Result<PeriodYears, ServerFnError>> {
    match use_context::<PeriodYearsSource>() {
        Some(shared) if shared.app == app => shared.resource,
        _ => Resource::new(move || app, |a| period_years(a.to_string())),
    }
}

const BOX_BASE: &str = "w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink md:w-auto";

fn box_class(compact: bool, min_width: &str) -> String {
    let height = if compact { "h-[2.375rem]" } else { "h-11" };
    format!("{height} {BOX_BASE} {min_width}")
}

/// Same size as the real boxes so the page does not jump when the year list arrives.
#[component]
fn PeriodPlaceholder(compact: bool) -> impl IntoView {
    view! {
        <select class=box_class(compact, "md:min-w-[7.5rem]") aria-label="Tháng hoặc quý" disabled=true>
            <option>"…"</option>
        </select>
        <span class="hidden text-[0.8125rem] text-ui-ink-3 md:inline">"Năm"</span>
        <select class=box_class(compact, "md:min-w-[6rem]") aria-label="Năm" disabled=true>
            <option>"…"</option>
        </select>
    }
}

/// Period boxes. `app` picks the year list: "maintenance" | "suachua" | "events" | "hoso" | "nangluong".
/// `compact` = 38px high (function pages, spec T15); default 44px (overview pages).
#[component]
pub fn PeriodSelect(app: &'static str, #[prop(optional)] compact: bool) -> impl IntoView {
    let query = use_period_query();
    let data = use_period_years(app);
    view! {
        <div class="grid grid-cols-[minmax(0,3fr)_minmax(0,2fr)] gap-2 md:flex md:items-center">
            <Suspense fallback=move || view! { <PeriodPlaceholder compact=compact /> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(py) => view! { <PeriodBoxes py=py query=query compact=compact /> }.into_any(),
                        Err(_) => view! { <PeriodBoxesFailed query=query compact=compact /> }.into_any(),
                    }
                })}
            </Suspense>
        </div>
    }
}

/// The two boxes once the year list is known. The chosen values follow the URL after client-side navigation.
#[component]
fn PeriodBoxes(py: PeriodYears, query: PeriodQueryHandle, compact: bool) -> impl IntoView {
    let location = use_location();
    let navigate = use_navigate();
    let go = move |p: Period| {
        let url = format!("{}{}", location.pathname.get_untracked(), with_period(&location.search.get_untracked(), p));
        navigate(&url, NavigateOptions { replace: true, scroll: false, ..Default::default() });
    };
    let today = py.today;
    let years = py.years;
    move || {
        let p = query.get().resolve(today);
        let options = year_options(&years, p.year);
        let go_ky = go.clone();
        let go_year = go.clone();
        let month_options = (1..=12)
            .map(|m| {
                let ky = Ky::Month(m);
                view! { <option value=ky.param() selected=(p.ky == ky)>{ky.label()}</option> }
            })
            .collect_view();
        let quarter_options = (1..=4)
            .map(|q| {
                let ky = Ky::Quarter(q);
                view! { <option value=ky.param() selected=(p.ky == ky)>{ky.label()}</option> }
            })
            .collect_view();
        let year_views = options
            .into_iter()
            .map(|y| view! { <option value=y.to_string() selected=(p.year == y)>{y.to_string()}</option> })
            .collect_view();
        view! {
            <select
                class=box_class(compact, "md:min-w-[7.5rem]")
                aria-label="Tháng hoặc quý"
                prop:value=p.ky.param()
                on:change=move |ev| {
                    if let Some(ky) = Ky::parse(&event_target_value(&ev)) {
                        go_ky(Period { ky, year: p.year });
                    }
                }
            >
                <optgroup label="Tháng">{month_options}</optgroup>
                <optgroup label="Quý">{quarter_options}</optgroup>
            </select>
            <span class="hidden text-[0.8125rem] text-ui-ink-3 md:inline">"Năm"</span>
            <select
                class=box_class(compact, "md:min-w-[6rem]")
                aria-label="Năm"
                prop:value=p.year.to_string()
                on:change=move |ev| {
                    if let Ok(year) = event_target_value(&ev).parse::<i32>() {
                        go_year(Period { ky: p.ky, year });
                    }
                }
            >
                {year_views}
            </select>
        }
    }
}

/// The year list could not be loaded: keep the month/quarter box usable, disable the year box.
#[component]
fn PeriodBoxesFailed(query: PeriodQueryHandle, compact: bool) -> impl IntoView {
    view! {
        <select class=box_class(compact, "md:min-w-[7.5rem]") aria-label="Tháng hoặc quý" disabled=true>
            <option>{move || query.get().ky.map_or("…".to_string(), |k| k.label())}</option>
        </select>
        <span class="hidden text-[0.8125rem] text-ui-ink-3 md:inline">"Năm"</span>
        <select class=box_class(compact, "md:min-w-[6rem]") aria-label="Năm" disabled=true title="Không tải được danh sách năm">
            <option>{move || query.get().nam.map_or("…".to_string(), |y| y.to_string())}</option>
        </select>
    }
}
