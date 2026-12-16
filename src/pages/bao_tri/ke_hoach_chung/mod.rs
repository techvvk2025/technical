//! Blocks shared by the Maintenance pages whose filters live on the URL (annual plan, monthly calendar, maintenance
//! history): the Loại / Nhóm filter, the 4 status pills, the year box and the page buttons. All filters live on the URL; a block receives plain values plus a
//! Copy handle on the URL and rewrites the URL when something changes (`go_to`).

pub mod bo_loc;
pub mod chon_nam;
pub mod nut_trang_thai;
pub mod phan_trang;

use leptos::prelude::*;
use leptos_router::hooks::use_location;
use leptos_router::params::ParamsMap;
use leptos_router::NavigateOptions;

use crate::api::plan::PlanQuery;

/// Copy handle on the router's decoded query. Deliberately not a `Memo` created here: a Memo owned by a page component
/// and read later from async/Suspense code panics once the component is disposed (knowledge: hydrate, TASK-121).
/// This holds the router's long-lived signal and builds the query on every read.
#[derive(Clone, Copy)]
pub struct PlanQueryHandle {
    query: Memo<ParamsMap>,
}

impl PlanQueryHandle {
    /// Tracked read (views, Resource sources).
    pub fn get(&self) -> PlanQuery {
        self.query.with(|q| PlanQuery::from_params(|k| q.get(k)))
    }

    /// Untracked read (event handlers).
    pub fn get_untracked(&self) -> PlanQuery {
        self.query.with_untracked(|q| PlanQuery::from_params(|k| q.get(k)))
    }
}

pub fn use_plan_query() -> PlanQueryHandle {
    PlanQueryHandle { query: use_location().query }
}

/// Replaces the URL (no new history entry, no scroll): the page Resource refetches, the page does not reload.
pub fn go_to(navigate: &impl Fn(&str, NavigateOptions), path: &'static str, q: &PlanQuery) {
    let url = format!("{path}{}", q.to_search());
    navigate(&url, NavigateOptions { replace: true, scroll: false, ..Default::default() });
}
