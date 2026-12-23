//! "▲ 3,8%" / "▼ 1,9%": tăng màu cam đậm, giảm màu xanh lá (bản vẽ NangLuong).

use leptos::prelude::*;

/// Phần trăm so với kỳ khác; `None` = kỳ kia chưa có số để so.
#[component]
pub fn SoSanhText(phan_tram: Option<f64>) -> impl IntoView {
    let (class, text) = match phan_tram {
        None => ("text-ui-muted", "chưa có số để so".to_string()),
        Some(0.0) => ("text-ui-ink-3", "không đổi".to_string()),
        Some(p) => {
            let so = format!("{:.1}%", p.abs()).replace('.', ",");
            if p > 0.0 { ("text-ui-danger", format!("▲ {so}")) } else { ("text-ui-ok", format!("▼ {so}")) }
        }
    };
    view! { <span class=format!("whitespace-nowrap {class}")>{text}</span> }
}
