//! Build a reactive child once on the server.
//!
//! Leptos 0.8 re-runs a closure child of `<Suspense>` 2-3 times while resolving on the server
//! (dry_resolve, re-check, resolve). Every run would build the child again, and every `Resource`
//! created in it would call its server function again. On the server there is nothing to react to,
//! so it builds once; in the browser the reactive closure is kept (it follows `?tab=`).

use leptos::prelude::*;

pub fn reactive_view<F>(f: F) -> AnyView
where
    F: Fn() -> AnyView + Send + Sync + 'static,
{
    #[cfg(feature = "ssr")]
    {
        untrack(f)
    }
    #[cfg(not(feature = "ssr"))]
    {
        (move || f()).into_any()
    }
}
