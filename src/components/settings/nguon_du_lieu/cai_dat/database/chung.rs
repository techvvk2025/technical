//! Shared pieces of section C: the list context, status text, size cell, bar colour.

use leptos::prelude::*;

use crate::api::databases::{percent, size_text, DatabaseItem};
use super::super::chung::Loaded;

/// The database list of section C (created in `DataSourcesPanel`, next to `KeysCtx`). `rev` += 1 reloads it.
#[derive(Clone, Copy)]
pub(in crate::components::settings::nguon_du_lieu) struct DbCtx {
    pub list: Loaded<Vec<DatabaseItem>>,
    pub rev: RwSignal<u32>,
}

/// Pill class, pill text, small line under the pill.
pub(super) fn status_text(d: &DatabaseItem) -> (&'static str, &'static str, String) {
    match d.ok {
        Some(false) => {
            let since = if d.error_since.is_empty() { String::new() } else { format!("từ {}", d.error_since) };
            ("bg-ui-late-bg text-ui-late-ink", "✖ Lỗi", since)
        }
        Some(true) => ("bg-[#e5f2ea] text-[#1d5e37]", "✔ Kết nối được", d.last_ok_at.clone()),
        None => ("bg-ui-chip text-ui-muted", "Chưa kiểm tra", String::new()),
    }
}

/// Bar colour by percent used: under 80 green, 80–94 amber, 95+ red.
pub(super) fn bar_color(pct: u8) -> &'static str {
    match pct {
        0..=79 => "#2f8f57",
        80..=94 => "#c98a14",
        _ => "#b42318",
    }
}

/// Size cell: "**186 MB** / 512 MB · 36%" + bar, or "**1,2 GB**" + "Không rõ giới hạn", or "—" before the first scan.
pub(super) fn size_cell(used: Option<i64>, limit: Option<i64>) -> AnyView {
    let Some(used) = used else {
        return view! { <span class="text-ui-muted">"—"</span> }.into_any();
    };
    match (limit, percent(used, limit)) {
        (Some(limit), Some(pct)) => view! {
            <div class="flex flex-col gap-1">
                <span class="whitespace-nowrap"><b>{size_text(used)}</b>{format!(" / {} · {pct}%", size_text(limit))}</span>
                <span class="block h-1.5 w-40 max-w-full overflow-hidden rounded-full bg-ui-chip">
                    <span class="block h-full rounded-full" style=format!("width:{pct}%;background:{}", bar_color(pct))></span>
                </span>
            </div>
        }
        .into_any(),
        _ => view! {
            <div class="flex flex-col">
                <b class="whitespace-nowrap">{size_text(used)}</b>
                <span class="text-[0.6875rem] text-ui-muted">"Không rõ giới hạn"</span>
            </div>
        }
        .into_any(),
    }
}

/// Chips of the data groups; "Chưa có dữ liệu" when none.
pub(super) fn group_chips(groups: &[String]) -> AnyView {
    if groups.is_empty() {
        return view! { <span class="text-xs text-ui-muted">"Chưa có dữ liệu"</span> }.into_any();
    }
    let chips = groups.iter().map(|g| view! { <span class=super::super::chung::APP_CHIP>{g.clone()}</span> }).collect_view();
    view! { <div class="flex max-w-[16.25rem] flex-wrap gap-1">{chips}</div> }.into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_colors() {
        assert_eq!(bar_color(67), "#2f8f57");
        assert_eq!(bar_color(80), "#c98a14");
        assert_eq!(bar_color(94), "#c98a14");
        assert_eq!(bar_color(95), "#b42318");
    }
}
