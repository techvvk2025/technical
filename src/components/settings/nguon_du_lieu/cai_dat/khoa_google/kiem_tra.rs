//! "Kiểm tra" of a key: asks Google now (server fn `check_google_key`), shows a toast and reloads the key list.

use leptos::prelude::*;

use crate::api::equipment::MutationResult;
use crate::api::google_keys::check_google_key;
use crate::components::toast::Toasts;
use super::super::chung::{KeysCtx, NETWORK_ERROR};

/// Builds the check action for key `id`; the toast + reload are wired here so a row and a card behave the same.
pub(super) fn use_check(id: String, name: String) -> Action<(), Result<MutationResult, ServerFnError>> {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<KeysCtx>();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { check_google_key(id).await }
    });
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) => {
            if r.ok {
                toasts.push(true, format!("Khóa \"{name}\": kết nối được."));
            } else {
                toasts.push(false, r.message);
            }
            // The result is stored on the key: reload so the status (and the error block) show it.
            ctx.keys_rev.update(|n| *n += 1);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    action
}
