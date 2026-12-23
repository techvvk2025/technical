//! "Giao diện theo mùa" trong Tài khoản của tôi: mỗi người tự tắt cho riêng mình. Bấm là lưu ngay.

use leptos::prelude::*;

use crate::api::mua::mua_tat_rieng;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, CongTac};
use crate::state::UserContext;

#[component]
pub fn TheoMua(off: bool) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let user = expect_context::<UserContext>();
    let on = RwSignal::new(!off);
    let busy = RwSignal::new(false);
    let flip = Callback::new(move |_: ()| {
        let next = !on.get_untracked();
        busy.set(true);
        leptos::task::spawn_local(async move {
            match mua_tat_rieng(!next).await {
                Ok(()) => {
                    let _ = on.try_set(next);
                    toasts.push(true, if next { "Đã bật giao diện theo mùa." } else { "Đã tắt giao diện theo mùa." });
                    user.0.refetch();
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = busy.try_set(false);
        });
    });
    view! {
        <section class="mt-4 flex max-w-[35rem] items-center justify-between gap-3 rounded-[14px] border border-ui-line bg-ui-surface px-4 py-4 md:px-[1.125rem]">
            <div>
                <h2 class="m-0 text-[1.0625rem] font-bold">"Giao diện theo mùa"</h2>
                <p class="mb-0 mt-1 text-[0.8125rem] text-ui-muted">"Hình rơi và câu chúc dịp lễ. Chỉ đổi cho tài khoản của bạn."</p>
            </div>
            <CongTac on=on busy=busy on_click=flip label="Giao diện theo mùa" />
        </section>
    }
}
