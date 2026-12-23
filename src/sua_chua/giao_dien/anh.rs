//! Ảnh của phiếu sửa chữa: gửi ảnh, dải ảnh, nút thêm ảnh. Phần chọn/nén/phóng to dùng khung chung `components::anh`.

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::components::anh::{self, AnhMuc, DaiAnh, HangGuiAnh, Picked};
use crate::components::toast::Toasts;
use super::chung::GHOST_BTN;

fn dia_chi(repair_id: &str, stage: &str) -> String {
    format!("/sua-chua/anh?repair={}&stage={stage}", anh::nen::tham_so(repair_id))
}

/// Form vừa lưu xong: ảnh gửi tiếp phía sau, form đóng ngay (`stage` = REQUEST | RESULT | UPDATE).
pub(super) fn gui_anh_ngam(hang: HangGuiAnh, toasts: Toasts, repair_id: &str, stage: &str, picks: Vec<Picked>, ten: &str) {
    hang.gui(dia_chi(repair_id, stage), picks, ten.to_string(), toasts);
}

/// Gửi ảnh của phiếu `repair_id` (`stage` = REQUEST | RESULT) lên `POST /sua-chua/anh`.
/// Trả về số ảnh gửi thất bại và lời nhắn của ảnh lỗi đầu tiên.
pub(super) async fn gui_anh(repair_id: &str, stage: &str, picks: &[Picked]) -> (usize, Option<String>) {
    anh::nen::gui_het(&dia_chi(repair_id, stage), picks).await
}

/// Dải ảnh của phiếu (ảnh chưa lên Drive có nhãn "chờ tải lên Drive").
#[component]
pub(super) fn PhotoStrip(photos: Vec<PhotoItem>) -> impl IntoView {
    let ds: Vec<AnhMuc> = photos
        .into_iter()
        .map(|p| AnhMuc { url: format!("/sua-chua/anh/{}", p.id), ten: p.name, nhan: p.pending.then(|| "chờ tải lên Drive".to_string()) })
        .collect();
    view! { <DaiAnh anh=ds /> }
}

/// Thêm ảnh vào yêu cầu có sẵn: chọn là gửi luôn.
#[component]
pub(super) fn PhotoAdd(repair_id: String, stage: &'static str, label: &'static str, room: usize, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    view! {
        <label class=format!("{GHOST_BTN} inline-flex cursor-pointer items-center")>
            {move || if busy.try_get().unwrap_or(false) { "Đang gửi ảnh…" } else { label }}
            <input
                type="file"
                accept="image/*"
                multiple
                class="hidden"
                disabled=move || busy.try_get().unwrap_or(true)
                on:change={
                    let repair_id = repair_id.clone();
                    move |ev| {
                        let repair_id = repair_id.clone();
                        busy.set(true);
                        spawn_local(async move {
                            match anh::nen::pick_from_event(ev, room).await {
                                Ok(list) if !list.is_empty() => {
                                    let (failed, first) = gui_anh(&repair_id, stage, &list).await;
                                    if failed == 0 {
                                        toasts.push(true, "Đã thêm ảnh");
                                    } else {
                                        toasts.push(false, first.unwrap_or_else(|| "Không gửi được ảnh.".to_string()));
                                    }
                                    on_done.run(());
                                }
                                Ok(_) => {}
                                Err(m) => toasts.push(false, m),
                            }
                            let _ = busy.try_set(false);
                        });
                    }
                }
            />
        </label>
    }
}
