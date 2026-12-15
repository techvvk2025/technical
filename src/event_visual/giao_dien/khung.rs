//! Khung đăng nhập của các trang Lịch tiệc (`Protected`, `NotFound`) và hàm đổi lỗi thành chữ.

use leptos::prelude::*;
use crate::components::app_header::AppShell;
use crate::event_visual::api::*;
use leptos_router::components::{Redirect, A};

pub(super) fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <div class="center-wrap">
            <div class="panel">
                <h1 class="glitch" data-text="404">"404"</h1>
                <p>"Tín hiệu bị mất. Trang này không tồn tại."</p>
                <A href="/events">"« Về lịch tiệc"</A>
            </div>
        </div>
    }
}

/// Trang chỉ cho người đã đăng nhập (và tùy chọn: chỉ admin).
#[component]
pub(super) fn Protected(#[prop(optional)] admin: bool, children: ChildrenFn) -> impl IntoView {
    let user = Resource::new(|| (), |_| current_user());
    // Sau `await` trong Suspend, ngữ cảnh Leptos (pool DB...) không còn; phải vào lại đúng Owner
    // trước khi dựng view con, nếu không các Resource bên trong sẽ không truy cập được ngữ cảnh.
    let owner = Owner::current().expect("Protected phải nằm trong một Owner");
    view! {
        <Suspense fallback=|| view! { <p class="loading">"ĐANG KẾT NỐI…"</p> }>
            {move || {
                let children = children.clone();
                let owner = owner.clone();
                Suspend::new(async move {
                    match user.await {
                        Ok(Some(u)) if admin && !u.is_admin => {
                            owner
                                .with(|| {
                                    view! {
                                        <AppShell>
                                            <div class="event-visual">
                                                <div class="page">
                                                    <p class="error">"Bạn không có quyền truy cập trang này."</p>
                                                </div>
                                            </div>
                                        </AppShell>
                                    }
                                        .into_any()
                                })
                        }
                        Ok(Some(u)) => {
                            owner
                                .with(|| {
                                    // Các trang con đọc quyền admin qua use_context::<UserInfo>().
                                    provide_context(u.clone());
                                    view! {
                                        <AppShell>
                                            <div class="event-visual">
                                                <div class="page">{children()}</div>
                                            </div>
                                        </AppShell>
                                    }
                                        .into_any()
                                })
                        }
                        Ok(None) => view! { <Redirect path="/login"/> }.into_any(),
                        Err(e) => {
                            view! { <p class="error">{err_text(&e)}</p> }.into_any()
                        }
                    }
                })
            }}
        </Suspense>
    }
}
