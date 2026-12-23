//! "Xuất Excel CSV" group in the style of the spec. Hidden when the user's export feature is off
//! (`maintenance.export`, or `feature` for another app).

use leptos::prelude::*;

use crate::api::export::{export_href, export_path};
use crate::state::{feature_visible, FeaturesContext};

/// `query` follows the page's filter. Download links are plain `<a download rel="external">` so the router does not
/// intercept them. The feature check reads a Resource, so it sits inside its own Suspense (hydrate rule).
#[component]
pub fn ExportButtons(
    /// Last part of `/export/<dataset>`; ignored when `path` is given.
    #[prop(default = "")] dataset: &'static str,
    #[prop(into)] query: Signal<String>,
    #[prop(default = "maintenance.export")] feature: &'static str,
    /// Download path of another app, e.g. `/sua-chua/xuat`.
    #[prop(optional)] path: Option<&'static str>,
) -> impl IntoView {
    let href = move |format: &str| {
        let q = query.get();
        match path {
            Some(p) => export_path(p, format, &q),
            None => export_href(dataset, format, &q),
        }
    };
    let features = expect_context::<FeaturesContext>();
    let link = "inline-flex h-8 items-center rounded-md bg-ui-accent-bg-soft px-2.5 font-semibold text-ui-accent max-md:px-2";
    view! {
        <Suspense fallback=|| ()>
            {move || {
                feature_visible(features, Some(feature))
                    .then(|| {
                        view! {
                            <div
                                class="inline-flex items-center gap-1 rounded-[10px] border border-ui-line-strong bg-ui-surface py-1 pl-3 pr-1 text-[0.8125rem] max-md:rounded-lg max-md:py-0.5 max-md:pl-2 max-md:pr-0.5 max-md:text-xs"
                                role="group"
                                aria-label="Tải xuống"
                            >
                                <span class="text-ui-ink-3">"Xuất"</span>
                                <a href=move || href("xlsx") download="" rel="external" class=link>
                                    "Excel"
                                </a>
                                <a href=move || href("csv") download="" rel="external" class=link>
                                    "CSV"
                                </a>
                            </div>
                        }
                    })
            }}
        </Suspense>
    }
}
