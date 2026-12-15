use leptos::prelude::*;

use crate::components::layout::Frame;
use crate::components::page::PageHeader;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <PageHeader title="Không tìm thấy trang" description="Đường dẫn này không tồn tại." />
        <a
            href="/"
            class="inline-flex h-9 items-center rounded-lg bg-cyan-400 px-4 text-sm font-medium text-slate-950 hover:bg-cyan-300"
        >
            "Về trang chủ"
        </a>
    }
}

/// 404 page inside the app frame. Router fallback frames are torn down as soon as the route changes, while the
/// menu inside them still re-runs and panics (`already been disposed` / `use_resolved_path outside a <Router>`),
/// freezing the page. So every in-page link here does a full page load instead of a client-side navigation.
#[component]
pub fn NotFoundFrame() -> impl IntoView {
    let wrapper = NodeRef::<leptos::html::Div>::new();
    // Plain DOM listener on the wrapper: it runs before the router's own (document/window level) click handling.
    wrapper.on_load(|el| {
        #[cfg(feature = "hydrate")]
        {
            use leptos::wasm_bindgen::{closure::Closure, JsCast};
            let cb = Closure::<dyn FnMut(web_sys::MouseEvent)>::new(intercept_link_click);
            let _ = el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = el;
    });
    // `display: contents` keeps the frame layout unchanged.
    view! {
        <div class="contents" node_ref=wrapper>
            <Frame>
                <NotFoundPage />
            </Frame>
        </div>
    }
}

#[cfg(feature = "hydrate")]
fn intercept_link_click(ev: web_sys::MouseEvent) {
    use leptos::wasm_bindgen::JsCast;
    if ev.default_prevented() || ev.button() != 0 || ev.ctrl_key() || ev.meta_key() || ev.shift_key() || ev.alt_key() {
        return;
    }
    let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
    let Ok(Some(a)) = target.closest("a[href]") else { return };
    let Some(href) = a.get_attribute("href") else { return };
    if !href.starts_with('/') || href.starts_with("//") || a.get_attribute("target").is_some() {
        return;
    }
    ev.prevent_default();
    ev.stop_propagation();
    crate::browser::hard_navigate(&href);
}
