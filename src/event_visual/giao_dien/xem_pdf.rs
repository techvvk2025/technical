//! Xem file BEO / layout (PDF) ngay trong app.

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_params_map, use_query_map};
use super::khung::{Protected, err_text};
use super::chung::carry_query;
use crate::components::trinh_xem::TrinhXem;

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

/// Trang xem PDF bằng trình xem riêng của app (pdf.js), TOÀN MÀN HÌNH: thanh trên có "✕ Đóng" (về chi tiết tiệc),
/// tên file và nút "Tải file ⬇" (chỉ người có quyền Tải phiếu BEO / layout); phóng to/thu nhỏ bằng chụm 2 ngón hoặc nút − / Vừa khung / +. Nút quay lại của điện thoại cũng về chi tiết tiệc.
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
            <Suspense fallback=|| view! { <p class="loading">"Đang tải…"</p> }>
                {move || Suspend::new(async move {
                    match ev.await {
                        Ok(e) => {
                            let carry = carry_query(&query.get_untracked());
                            let (src, label, available) = match kind {
                                PdfKindView::Beo => (format!("/events/{}/pdf", e.id), "Phiếu BEO", e.has_pdf),
                                PdfKindView::Layout => (format!("/events/{}/layout-pdf", e.id), "Layout sân khấu", e.has_layout),
                            };
                            let title = if e.event_name.is_empty() {
                                e.event_type.clone()
                            } else {
                                format!("{} · {}", e.event_type, e.event_name)
                            };
                            let back = format!("/events/{}{}", e.id, carry);
                            if available && !e.file_qua_cu {
                                view! { <TrinhXem loai="pdf" url=src.clone() ten=format!("{label} · {title} · {}", e.date) dong=back nut_tai=format!("{src}?dl=1") quyen_tai="events.beo_download"/> }.into_any()
                            } else {
                                view! {
                                    <p class="error">{if e.file_qua_cu { FILE_QUA_CU } else { "Chưa có file này cho tiệc này." }}</p>
                                    <A href=back>"‹ Chi tiết tiệc"</A>
                                }
                                    .into_any()
                            }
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
