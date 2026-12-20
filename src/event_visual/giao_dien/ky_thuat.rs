//! Ô thông tin kỹ thuật trong Chi tiết tiệc.

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;

/// Mục KỸ THUẬT (nút MÔ PHỎNG SÂN KHẤU ở đây chỉ hiện trên máy tính; điện thoại nằm ở đầu trang): nguyên văn từ phiếu, kèm dòng số tấm xanh dưới dòng sân khấu và catwalk, các ghi chú đỏ về sân khấu lệch
/// và (dưới cùng) mục BIỂU NGỮ & PHÔNG MÀN nếu phiếu có.
#[component]
pub(super) fn TechnicalField(e: EventDetail) -> impl IntoView {
    let lines: Vec<&str> = e.technical.lines().collect();
    let mut chunks: Vec<AnyView> = Vec::new();
    let mut buf: Vec<&str> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        buf.push(line);
        for n in e.tech_notes.iter().filter(|n| n.line == i) {
            let text = buf.join("\n");
            chunks.push(view! { <span>{text}</span> }.into_any());
            buf.clear();
            let note = n.text.clone();
            chunks.push(view! { <div class="lt-tnote">{note}</div> }.into_any());
        }
    }
    if !buf.is_empty() {
        let text = buf.join("\n");
        chunks.push(view! { <span>{text}</span> }.into_any());
    }
    let empty = e.technical.trim().is_empty();
    let skewed = e.skew.is_some();
    let diffs = e.layout_diffs.clone();
    let banner = e.banner.clone();
    view! {
        <section class="field block">
            <div class="field-head">
                <h3>"KỸ THUẬT"</h3>
                <A href=format!("/events/{}/stage", e.id) attr:class="btn sim ev-desk">
                    "MÔ PHỎNG SÂN KHẤU ▸"
                </A>
            </div>
            <div class="val">{if empty { view! { <span>"—"</span> }.into_any() } else { chunks.into_any() }}</div>
            {skewed.then(|| view! { <p class="lt-redbox">"Sân khấu lệch, xem kỹ layout sân khấu."</p> })}
            {(!diffs.is_empty())
                .then(|| {
                    view! {
                        <div class="lt-redbox">
                            <div>"Kích thước trong BEO khác layout:"</div>
                            {diffs.into_iter().map(|d| view! { <div>{d}</div> }).collect_view()}
                        </div>
                    }
                })}
            {(!banner.trim().is_empty())
                .then(|| {
                    view! {
                        <div class="lt-banner">
                            <h4>"BIỂU NGỮ & PHÔNG MÀN"</h4>
                            <div class="val">{banner}</div>
                        </div>
                    }
                })}
        </section>
    }
}
