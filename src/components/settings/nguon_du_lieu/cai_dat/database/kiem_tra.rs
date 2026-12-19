//! "Kiểm tra" of a database: connects now (server fn `check_database`), shows a toast, reloads the list.

use leptos::prelude::*;

use crate::api::databases::check_database;
use crate::api::equipment::MutationResult;
use crate::components::toast::Toasts;
use super::super::chung::NETWORK_ERROR;
use super::chung::DbCtx;

pub(super) fn use_check(id: String) -> Action<(), Result<MutationResult, ServerFnError>> {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<DbCtx>();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { check_database(id).await }
    });
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            ctx.rev.update(|n| *n += 1);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    action
}
