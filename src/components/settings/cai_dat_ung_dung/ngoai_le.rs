//! "Ngoại lệ N" button of a feature row (the dialog arrives in the next commit).

use leptos::prelude::*;

use super::chung::{ScopeData, SMALL_BUTTON_CLASS};
use crate::api::apps::FeatureAdminItem;

#[component]
pub(super) fn NgoaiLe(name: String, item: FeatureAdminItem, scope: ScopeData, on_changed: Callback<()>) -> impl IntoView {
    let _ = (name, on_changed);
    let count = scope.overrides.iter().filter(|o| o.feature_key == item.key).count();
    let label = if count == 0 { "Ngoại lệ".to_string() } else { format!("Ngoại lệ {count}") };
    view! { <button type="button" class=SMALL_BUTTON_CLASS>{label}</button> }
}
