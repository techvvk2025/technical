//! Thẻ "Tài khoản của tôi" (mọi vai trò): thông tin tài khoản + đổi mật khẩu ngay trong thẻ.

pub mod doi_mat_khau;

use leptos::prelude::*;

use crate::api::auth::CurrentUser;
use crate::api::departments::my_department;
use crate::api::settings::{role_badge_class, role_label};
use crate::components::toast::Toasts;
use doi_mat_khau::DoiMatKhauForm;

#[component]
pub fn TaiKhoanCuaToi(user: CurrentUser) -> impl IntoView {
    let role_text = role_label(&user.role);
    let role_class = role_badge_class(&user.role);
    let mine = Resource::new(|| (), |_| my_department());
    let editing = RwSignal::new(false);
    let toasts = expect_context::<Toasts>();
    let on_done = Callback::new(move |_| {
        toasts.push(true, "Đã đổi mật khẩu.");
        editing.set(false);
    });
    let on_cancel = Callback::new(move |_| editing.set(false));
    view! {
        <h1 class="m-0 mb-4 text-xl font-bold md:text-[28px]">"Tài khoản của tôi"</h1>
        <div class="max-w-[560px] rounded-xl border border-ui-line bg-ui-surface p-4 md:p-6">
            <div class="flex items-center gap-4">
                <div class="flex size-14 shrink-0 items-center justify-center rounded-full bg-ui-accent text-lg font-semibold text-ui-surface">
                    {user.initials()}
                </div>
                <div class="min-w-0">
                    <p class="m-0 break-words text-lg font-bold">{user.full_name.clone()}</p>
                    <p class="m-0 font-mono text-xs text-ui-ink-3">{format!("@{}", user.username)}</p>
                </div>
            </div>
            <dl class="m-0 mt-4 divide-y divide-ui-line">
                <div class="flex items-center justify-between py-3">
                    <dt class="text-xs text-ui-ink-3">"Vai trò"</dt>
                    <dd class="m-0"><span class=role_class>{role_text}</span></dd>
                </div>
                <div class="flex items-center justify-between gap-3 py-3">
                    <dt class="text-xs text-ui-ink-3">"Bộ phận"</dt>
                    <dd class="m-0 min-h-5 text-right text-sm">
                        <Suspense fallback=|| view! { <span class="invisible">"."</span> }>
                            {move || match mine.get().and_then(|r| r.ok()) {
                                Some(Some(d)) => view! {
                                    <span class="font-semibold">{d.name.clone()}</span>
                                    {d.is_head.then(|| view! {
                                        <span class="text-ui-accent">
                                            " ★ "<span class="hidden md:inline">"Trưởng bộ phận"</span><span class="md:hidden">"Trưởng"</span>
                                        </span>
                                    })}
                                }
                                .into_any(),
                                Some(None) => view! { <span class="text-ui-ink-3">"Chưa phân bộ phận"</span> }.into_any(),
                                None => view! { <span class="invisible">"."</span> }.into_any(),
                            }}
                        </Suspense>
                    </dd>
                </div>
            </dl>
            <div class="mt-4 flex flex-wrap items-center gap-x-4 gap-y-2" class:hidden=move || editing.get()>
                <Suspense fallback=|| ()>
                    {move || mine.get().and_then(|r| r.ok()).flatten().map(|_| view! {
                        <a href="/my-department" class="text-sm text-ui-accent">"Bộ phận của tôi ▸"</a>
                    })}
                </Suspense>
                <button
                    type="button"
                    class="ml-auto h-10 rounded-xl border border-ui-line-strong bg-ui-surface px-5 text-sm font-semibold text-ui-ink"
                    on:click=move |_| editing.set(true)
                >
                    "Đổi mật khẩu"
                </button>
            </div>
            <div class="mt-4" class:hidden=move || !editing.get()>
                {move || editing.get().then(|| view! { <DoiMatKhauForm on_done=on_done on_cancel=on_cancel /> })}
            </div>
        </div>
    }
}
