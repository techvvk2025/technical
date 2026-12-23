//! Bong bóng thông báo: số đỏ trên thẻ Trang chủ và menu. Chỉ tải ở trình duyệt sau khi trang đã hiện, không làm chậm trang.
//! Hỏi lại khi chuyển trang và khi quay lại tab; không hỏi định kỳ (database không phải thức suốt).

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::bong_bong::{bong_bong_so, chu};

#[derive(Clone, Copy)]
pub struct BongBongContext(pub RwSignal<Vec<(String, i64)>>);

impl BongBongContext {
    pub fn new() -> Self {
        Self(RwSignal::new(Vec::new()))
    }

    fn so(self, app: &str) -> i64 {
        self.0.with(|l| l.iter().find(|(a, _)| a == app).map_or(0, |(_, n)| *n))
    }
}

/// Đặt một lần trong Router: theo dõi trang đang mở và cập nhật số.
#[component]
pub fn TheoDoiBongBong() -> impl IntoView {
    let ctx = expect_context::<BongBongContext>();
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
            if let Ok(so) = bong_bong_so(app).await {
                // Đã chuyển trang khác trong lúc chờ: bỏ kết quả cũ
                if lan.try_get_value() == Some(nay) {
                    ctx.0.try_set(so);
                }
            }
        });
    });
}

/// Số đỏ của một ứng dụng; không có gì mới thì không vẽ.
#[component]
pub fn BongBong(#[prop(into)] app: String, #[prop(optional)] class: &'static str) -> impl IntoView {
    let ctx = use_context::<BongBongContext>();
    move || {
        let n = ctx.map_or(0, |c| c.so(&app));
        (n > 0).then(|| view! {
            <span
                class=format!("inline-flex h-5 min-w-5 shrink-0 items-center justify-center rounded-full bg-ui-bar-late px-1.5 text-xs font-bold leading-none tracking-normal text-ui-surface ring-2 ring-ui-surface {class}")
                role="status"
                aria-label=format!("{n} thay đổi mới")
                data-testid=format!("bong-bong-{app}")
            >
                {chu(n)}
            </span>
        })
    }
}

/// Chấm đỏ trên nút mở menu ở điện thoại: có ứng dụng nào đó có thay đổi mới.
#[component]
pub fn ChamDo() -> impl IntoView {
    let ctx = use_context::<BongBongContext>();
    move || {
        ctx.is_some_and(|c| c.0.with(|l| !l.is_empty())).then(|| view! {
            <span class="size-2.5 shrink-0 rounded-full bg-ui-bar-late" role="status" aria-label="Có thay đổi mới" data-testid="cham-do"></span>
        })
    }
}
