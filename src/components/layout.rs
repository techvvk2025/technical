use leptos::prelude::*;
use leptos_router::components::Outlet;

use super::app_header::AppShell;
use crate::browser::hard_navigate;
use crate::state::UserContext;
use super::toast::ToastHost;
/// Khung giao diện chung: nền, thanh tiêu đề chung và vùng nội dung.
#[component]
pub fn Frame(children: Children) -> impl IntoView {
    let user = expect_context::<UserContext>();

    // Lớp bảo vệ chính nằm ở server. Đây chỉ là lớp phụ cho trường hợp phiên hết hạn
    // trong lúc trình duyệt đang mở sẵn.
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    view! {
        <AppShell>
            // Khung sáng: bảng màu đảo `.theme-warm` (style/tailwind.css); text-slate-100 ở đây = chữ đậm
            <div class="theme-warm relative overflow-x-hidden text-slate-100">
                <ToastHost />

                // KHÔNG thêm `backdrop-blur`/`transform`/`filter` vào khung này: chúng làm `position: fixed`
                // bên trong (hộp thoại, thanh nổi, vòng tải) tính theo khung thay vì theo màn hình.
                <main class="relative px-3 pb-3 pt-2 md:px-8 md:pb-10 md:pt-2.5">
                    <div class="mx-auto max-w-7xl animate-fade-up">
                        {children()}
                    </div>
                </main>
            </div>
        </AppShell>
    }
}

/// Khung dùng cho các trang có route; nội dung từng trang chèn vào Outlet.
#[component]
pub fn AppLayout() -> impl IntoView {
    view! {
        <Frame>
            <Outlet />
        </Frame>
    }
}