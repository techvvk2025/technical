//! Hỏi số của bong bóng thông báo. Chỉ tải ở trình duyệt sau khi trang đã hiện, không làm chậm trang.
//! Hỏi lại khi chuyển trang và khi quay lại tab; không hỏi định kỳ (database không phải thức suốt).

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::bong_bong::bong_bong_so;
use crate::components::bong_bong::BongBongContext;

/// Đặt một lần trong Router: theo dõi trang đang mở và cập nhật số.
#[component]
pub fn TheoDoiBongBong() -> impl IntoView {
    let ctx = expect_context::<BongBongContext>();
    let toasts = expect_context::<crate::components::toast::Toasts>();
    let path = use_location().pathname;
    let nhip = RwSignal::new(0u32);
    let lan = StoredValue::new(0u32);
    Effect::new(move |_| {
        let h = window_event_listener(leptos::ev::visibilitychange, move |_| {
            if !document().hidden() {
                nhip.update(|n| *n += 1);
            }
        });
        on_cleanup(move || h.remove());
    });
    Effect::new(move |_| {
        nhip.track();
        let p = path.get();
        if p == "/login" || p == "/change-password" {
            return;
        }
        let app = crate::apps::app_for_path(&p).unwrap_or_default().to_string();
        // Mở ứng dụng nào thì bong bóng của ứng dụng đó mất ngay
        if ctx.0.with_untracked(|l| l.iter().any(|(a, _)| *a == app)) {
            ctx.0.update(|l| l.retain(|(a, _)| *a != app));
        }
        lan.update_value(|n| *n += 1);
        let nay = lan.get_value();
        leptos::task::spawn_local(async move {
            if let Ok(crate::api::bong_bong::SoMoi { so, tin }) = bong_bong_so(app).await {
                for t in tin {
                    toasts.push(true, t);
                }
                // Đã chuyển trang khác trong lúc chờ: bỏ kết quả cũ
                if lan.try_get_value() == Some(nay) {
                    ctx.0.try_set(so);
                }
            }
        });
    });
}
