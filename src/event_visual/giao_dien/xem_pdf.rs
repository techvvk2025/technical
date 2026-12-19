//! Xem file BEO / layout (PDF) ngay trong app.

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_params_map, use_query_map};
use super::khung::{Protected, err_text};
use super::chung::carry_query;

// ---------------------------------------------------------------- Xem file BEO / layout trong app

#[derive(Clone, Copy, PartialEq)]
enum PdfKindView {
    Beo,
    Layout,
}

#[component]
pub fn BeoViewerPage() -> impl IntoView {
    view! { <PdfViewer kind=PdfKindView::Beo/> }
}

#[component]
pub fn LayoutViewerPage() -> impl IntoView {
    view! { <PdfViewer kind=PdfKindView::Layout/> }
}

/// Trang xem PDF NGAY TRONG app (có menu và thanh quay lại luôn hiện), thay cho việc mở PDF trần không có nút thoát.
/// Đường dẫn PDF cũ `/events/{id}/pdf` vẫn dùng được (nút MỞ TOÀN MÀN HÌNH).
#[component]
fn PdfViewer(kind: PdfKindView) -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let ev = Resource::new(
        move || params.read().get("id").and_then(|s| s.parse::<i64>().ok()),
        |id| async move {
            match id {
                Some(id) => get_event(id).await,
                None => Err(ServerFnError::new("Mã tiệc không hợp lệ.")),
            }
        },
    );
    view! {
        <Protected>
            <Suspense fallback=|| view! { <p class="loading">"ĐANG TẢI…"</p> }>
                {move || Suspend::new(async move {
                    match ev.await {
                        Ok(e) => {
                            let carry = carry_query(&query.get_untracked());
                            let (src, label, available) = match kind {
                                PdfKindView::Beo => (format!("/events/{}/pdf", e.id), "PHIẾU BEO", e.has_pdf),
                                PdfKindView::Layout => (format!("/events/{}/layout-pdf", e.id), "LAYOUT SÂN KHẤU", e.has_layout),
                            };
                            let title = if e.event_name.is_empty() {
                                e.event_type.clone()
                            } else {
                                format!("{} · {}", e.event_type, e.event_name)
                            };
                            let back = format!("/events/{}{}", e.id, carry);
                            view! {
                                <div class="pdf-bar">
                                    <A href=back.clone() attr:class="btn sim">"« QUAY LẠI CHI TIẾT TIỆC"</A>
                                    {available
                                        .then(|| {
                                            view! {
                                                // Điện thoại: tạm ẩn (L005, một số máy mở PDF toàn màn hình không có nút thoát)
                                                <a class="btn max-md:hidden!" href=src.clone() target="_blank" rel="noopener">
                                                    "MỞ TOÀN MÀN HÌNH ↗"
                                                </a>
                                                <a class="btn" href=src.clone() download="">
                                                    "TẢI PDF ⬇"
                                                </a>
                                            }
                                        })}
                                    <span class="pdf-title">{format!("{label} · {title} · {}", e.date)}</span>
                                </div>
                                {if available {
                                    view! {
                                        <iframe class="pdf-frame" src=src title=label></iframe>
                                        <p class="meta">
                                            "Nếu khung trên trống (một số điện thoại không hiện PDF trong trang), bấm MỞ TOÀN MÀN HÌNH hoặc TẢI PDF. "
                                            "Thanh phía trên luôn có nút quay lại."
                                        </p>
                                    }
                                        .into_any()
                                } else {
                                    view! { <p class="error">"Chưa có file này cho tiệc này."</p> }.into_any()
                                }}
                            }
                                .into_any()
                        }
                        Err(e) => {
                            view! {
                                <p class="error">{err_text(&e)}</p>
                                <A href="/events">"« Về lịch tiệc"</A>
                            }
                                .into_any()
                        }
                    }
                })}
            </Suspense>
        </Protected>
    }
}
