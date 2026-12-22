//! Trang Chi tiết tiệc (`/events/:id`).

use leptos::prelude::*;
use crate::event_visual::api::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_params_map, use_query_map};
use super::khung::{Protected, err_text};
use super::chung::carry_query;
use super::ky_thuat::TechnicalField;

// ---------------------------------------------------------------- Đăng nhập

// ---------------------------------------------------------------- Dùng chung

fn slot_label(slot: i32) -> &'static str {
    if slot <= 11 { "SÁNG" } else { "CHIỀU" }
}

// ---------------------------------------------------------------- Chi tiết tiệc

#[component]
pub fn EventPage() -> impl IntoView {
    let params = use_params_map();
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
                        Ok(e) => view! { <EventView e/> }.into_any(),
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

#[component]
fn Field(
    label: &'static str,
    value: String,
    #[prop(optional)] block: bool,
    /// Nút ở góc phải tiêu đề: (đường dẫn, chữ trên nút).
    #[prop(optional)]
    action: Option<(String, String)>,
) -> impl IntoView {
    let empty = value.trim().is_empty();
    view! {
        <section class=if block { "field block" } else { "field" }>
            <div class="field-head">
                <h3>{label}</h3>
                {action
                    .map(|(href, text)| {
                        view! {
                            <A href=href attr:class="btn sim">
                                {text}
                            </A>
                        }
                    })}
            </div>
            <div class="val">
                {if empty { "—".to_string() } else { value }}
            </div>
        </section>
    }
}

#[component]
fn EventView(e: EventDetail) -> impl IntoView {
    // Quay lại đúng thẻ đã bấm vào: từ Lịch Tháng về Lịch Tháng (đúng tháng, ngày), từ Lịch Tuần về Lịch Tuần (đúng tuần).
    // Không có thông tin nơi đi (mở thẳng đường dẫn) thì về Lịch Tuần của tuần chứa tiệc.
    let query = use_query_map();
    let (ey, ew) = e.week;
    let back = move || {
        let q = query.get();
        let num = |k: &str| q.get(k).and_then(|v| v.parse::<u32>().ok());
        match (q.get("from").as_deref(), num("y"), num("m"), num("d"), num("w")) {
            (Some("month"), Some(y), Some(m), d, _) => {
                let d = d.map(|d| format!("&d={d}")).unwrap_or_default();
                (format!("/events?y={y}&m={m}{d}"), "‹ Lịch tiệc tháng")
            }
            (Some("week"), Some(y), _, _, Some(w)) => (format!("/events/week?y={y}&w={w}"), "‹ Lịch tiệc tuần"),
            _ => (format!("/events/week?y={ey}&w={ew}"), "‹ Lịch tiệc tuần"),
        }
    };
    // Trang xem BEO/layout nhớ nơi người dùng đi từ đâu, để nút quay lại cuối cùng vẫn về đúng lịch.
    let carry = carry_query(&query.get_untracked());
    let title = if e.event_name.is_empty() {
        e.event_type.clone()
    } else {
        format!("{} · {}", e.event_type, e.event_name)
    };
    let when = format!("{} · {} · {}", e.weekday, e.date, slot_label(e.slot));
    let when_desk = when.clone();
    let beo_href = format!("/events/{}/xem-beo{}", e.id, carry);
    let layout_href = format!("/events/{}/xem-layout{}", e.id, carry);
    let stage_href = format!("/events/{}/stage", e.id);
    view! {
        // Điện thoại: đầu trang giữ cố định khi cuộn (tên tiệc; quay lại · thời gian; các nút mở thẻ).
        // Chỉ đổi chỗ hiển thị, cùng đường dẫn và điều kiện hiện nút như bản máy tính bên dưới.
        <div class="ev-phone-head">
            <h1>{title.clone()}</h1>
            <div class="ev-phone-row">
                <A href=move || back().0 attr:class="back">{move || back().1}</A>
                <span class="eyebrow">{when}</span>
            </div>
            <div class="head-actions">
                {e.has_pdf
                    .then(|| {
                        view! {
                            <A href=beo_href.clone() attr:class="btn sim">
                                "CHI TIẾT BEO ▸"
                            </A>
                        }
                    })}
                <A href=stage_href attr:class="btn sim">
                    "MÔ PHỎNG SÂN KHẤU ▸"
                </A>
                {e.has_layout
                    .then(|| {
                        view! {
                            <A href=layout_href.clone() attr:class="btn sim">
                                "XEM LAYOUT ▸"
                            </A>
                        }
                    })}
            </div>
            {(!e.has_pdf)
                .then(|| {
                    view! {
                        <p class="meta">
                            "Chưa có PDF cho tiệc này. Admin quét lại từ ngày cần xem (trang Quản trị) để lưu PDF."
                        </p>
                    }
                })}
        </div>
        // Máy tính: tên tiệc ở trên; nút quay lại và "thứ · ngày · buổi" dời xuống hàng dưới tên (người dùng 22/12/2026),
        // giống bản điện thoại.
        <div class="detail-head ev-desk">
            <h1>{title.clone()}</h1>
            <div class="detail-sub-row">
                <A href=move || back().0 attr:class="back">{move || back().1}</A>
                <span class="eyebrow">{when_desk}</span>
            </div>
            <div class="head-actions">
                {if e.has_pdf {
                    view! {
                        <A href=beo_href attr:class="btn sim">
                            "CHI TIẾT BEO ▸"
                        </A>
                    }
                        .into_any()
                } else {
                    view! {
                        <p class="meta">
                            "Chưa có PDF cho tiệc này. Admin quét lại từ ngày cần xem (trang Quản trị) để lưu PDF."
                        </p>
                    }
                        .into_any()
                }}
                {e.has_layout
                    .then(|| {
                        view! {
                            <A href=layout_href attr:class="btn sim">
                                "XEM LAYOUT ▸"
                            </A>
                        }
                    })}
                // Bản vẽ: ba nút cùng một hàng (Chi tiết BEO · Xem layout · Mô phỏng sân khấu), không để trong mục Kỹ thuật.
                <A href=format!("/events/{}/stage", e.id) attr:class="btn sim">
                    "MÔ PHỎNG SÂN KHẤU ▸"
                </A>
            </div>
        </div>
        <div class="grid">
            <Field label="NGÀY" value=format!("{}, {}", e.weekday, e.date)/>
            <Field label="LOẠI HÌNH SỰ KIỆN" value=e.event_type.clone()/>
            <Field label="TÊN" value=e.event_name.clone()/>
            <Field label="VỊ TRÍ" value=e.location.clone()/>
            <Field label="GIỜ SET UP" value=e.setup_time.clone()/>
            <Field label="GIỜ SỰ KIỆN" value=e.event_time.clone()/>
            <Field label="THÔNG TIN HƯỚNG DẪN" value=e.guide_info.clone() block=true/>
            <TechnicalField e=e.clone()/>
        </div>
        <p class="meta">
            {format!(
                "Hợp đồng {} · Phiếu đặt tiệc lần {} · Cập nhật {}",
                if e.contract_no.is_empty() { "—" } else { &e.contract_no },
                e.revision,
                e.updated_at,
            )}
        </p>
    }
}
