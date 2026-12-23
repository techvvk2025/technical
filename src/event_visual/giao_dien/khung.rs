//! Khung đăng nhập của các trang Lịch tiệc (`Protected`) và hàm đổi lỗi thành chữ (dùng chung `components::ui`).

use leptos::prelude::*;
pub(super) use crate::components::ui::err_text;
use crate::components::app_header::AppShell;
use crate::event_visual::api::*;
use crate::state::UserContext;
use leptos_router::components::Redirect;

/// Trang chỉ cho người đã đăng nhập. Dùng thông tin tài khoản đã tải sẵn của app (`UserContext`), không hỏi lại máy chủ mỗi
/// lần mở trang; thanh menu nằm ngoài `Suspense` nên mất kết nối thì menu vẫn còn (L035).
#[component]
pub(super) fn Protected(children: ChildrenFn) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <AppShell>
            <div class="event-visual">
                <div class="page">
                    <Suspense fallback=|| ()>
                        {move || match user.0.get() {
                            None => ().into_any(),
                            Some(Ok(Some(u))) => {
                                // Các trang con đọc quyền admin qua use_context::<UserInfo>().
                                provide_context(UserInfo { is_admin: u.is_admin(), username: u.username.clone() });
                                children().into_any()
                            }
                            Some(Ok(None)) => view! { <Redirect path="/login"/> }.into_any(),
                            Some(Err(e)) => view! { <p class="error">{err_text(&e)}</p> }.into_any(),
                        }}
                    </Suspense>
                </div>
            </div>
        </AppShell>
    }
}
