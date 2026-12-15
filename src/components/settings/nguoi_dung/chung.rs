//! Hằng class và hàm dùng chung cho các cửa sổ của tab Người dùng.

use leptos::prelude::*;
use crate::api::settings::{role_label, ROLES};

pub(super) const SELECT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";

pub(super) const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";

pub(super) const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

pub(super) const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white";

pub(super) const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) fn role_options(selected: RwSignal<String>) -> impl IntoView {
    ROLES
        .iter()
        .map(|&code| {
            view! {
                <option class="bg-slate-900" value=code selected=move || selected.get() == code>
                    {role_label(code)}
                </option>
            }
        })
        .collect_view()
}

pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";
