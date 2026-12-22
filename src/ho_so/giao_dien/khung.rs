//! Khung đăng nhập của các trang Hồ sơ kỹ thuật (`Protected`) và hàm đổi lỗi thành chữ.

use leptos::prelude::*;
use leptos_router::components::Redirect;
use crate::components::app_header::AppShell;
use crate::state::UserContext;

pub(in crate::ho_so) fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// Khung chung: thanh menu của app + nền giấy; chỉ cho người đã đăng nhập.
#[component]
pub(in crate::ho_so) fn Protected(children: ChildrenFn) -> impl IntoView {
    let user = expect_context::<UserContext>();
    view! {
        <AppShell>
            <div class="ho-so">
                <div class="hs-page">
                    <Suspense fallback=|| view! { <p class="hs-loading">"Đang tải…"</p> }>
                        {move || match user.0.get() {
                            None => ().into_any(),
                            Some(Ok(Some(_))) => children().into_any(),
                            Some(Ok(None)) => view! { <Redirect path="/login" /> }.into_any(),
                            Some(Err(_)) => view! { <p class="hs-note err">"Không tải được thông tin tài khoản. Hãy tải lại trang."</p> }.into_any(),
                        }}
                    </Suspense>
                </div>
            </div>
        </AppShell>
    }
}

// ================================================================ Danh sách
