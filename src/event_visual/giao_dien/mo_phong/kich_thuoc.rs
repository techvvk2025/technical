//! Đường kích thước ngang/dọc của bản vẽ sân khấu.

use leptos::prelude::*;

#[component]
pub(super) fn HDim(x1: f64, x2: f64, y: f64, label: String) -> impl IntoView {
    let mid = (x1 + x2) / 2.0;
    view! {
        <g class="dim">
            <line x1=x1 y1=y x2=x2 y2=y/>
            <line x1=x1 y1=y - 6.0 x2=x1 y2=y + 6.0/>
            <line x1=x2 y1=y - 6.0 x2=x2 y2=y + 6.0/>
            <text x=mid y=y - 9.0 text-anchor="middle">{label}</text>
        </g>
    }
}

#[component]
pub(super) fn VDim(x: f64, y1: f64, y2: f64, label: String, #[prop(optional)] right: bool) -> impl IntoView {
    let mid = (y1 + y2) / 2.0;
    let (tx, anchor) = if right { (x + 10.0, "start") } else { (x - 10.0, "end") };
    view! {
        <g class="dim">
            <line x1=x y1=y1 x2=x y2=y2/>
            <line x1=x - 6.0 y1=y1 x2=x + 6.0 y2=y1/>
            <line x1=x - 6.0 y1=y2 x2=x + 6.0 y2=y2/>
            <text x=tx y=mid + 4.0 text-anchor=anchor>{label}</text>
        </g>
    }
}
