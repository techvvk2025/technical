//! Thanh "Đang xem thử": hiện ở mọi trang khi Admin đang xem app như một tài khoản khác.

use leptos::prelude::*;

use crate::api::auth::xem_thu_thoat;
use crate::browser::hard_navigate;
use crate::state::UserContext;

#[component]
pub fn ThanhXemThu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let thoat = Action::new(|_: &()| xem_thu_thoat());
    Effect::new(move |_| {
        if matches!(thoat.value().get(), Some(Ok(()))) {
            hard_navigate("/settings?tab=apps");
        }
    });
    view! {
        <Transition fallback=|| ()>
            {move || user.0.get().and_then(Result::ok).flatten().filter(|u| u.xem_thu).map(|u| {
                let vai = u.role_label();
                view! {
                    <div
                        class="fixed bottom-[calc(4.25rem+env(safe-area-inset-bottom))] left-1/2 z-[65] flex w-max max-w-[calc(100vw-1.5rem)] -translate-x-1/2 items-center gap-3 rounded-xl bg-ui-ink py-1.5 pl-4 pr-1.5 text-sm text-ui-surface shadow-lg lg:bottom-4"
                        role="status"
                    >
                        <span class="min-w-0">"Đang xem thử: " <b>{u.full_name}</b> " · " {vai}</span>
                        <button
                            type="button"
                            class="min-h-9 shrink-0 rounded-lg bg-ui-surface px-3.5 font-semibold text-ui-ink disabled:opacity-60"
                            disabled=move || thoat.pending().get()
                            on:click=move |_| { thoat.dispatch(()); }
                        >
                            "Thoát"
                        </button>
                    </div>
                }
            })}
        </Transition>
    }
}
