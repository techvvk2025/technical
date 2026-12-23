//! Thẻ "Tài khoản của tôi" (mọi vai trò): thông tin tài khoản + đổi mật khẩu ngay trong thẻ + thứ tự thẻ.

pub mod doi_mat_khau;
mod theo_mua;
mod thu_tu_the;

use leptos::prelude::*;

use crate::api::auth::CurrentUser;
use crate::api::departments::my_department;
use crate::api::settings::role_label;
use crate::components::toast::Toasts;
use doi_mat_khau::DoiMatKhauForm;

#[component]
pub fn TaiKhoanCuaToi(user: CurrentUser) -> impl IntoView {
    let role_text = role_label(&user.role);
    let mine = Resource::new(|| (), |_| my_department());
    let me = user.clone();
    let editing = RwSignal::new(false);
    let toasts = expect_context::<Toasts>();
    let on_done = Callback::new(move |_| {
        toasts.push(true, "Đã đổi mật khẩu.");
        editing.set(false);
    });
    let on_cancel = Callback::new(move |_| editing.set(false));
    view! {
        <h1 class="m-0 mb-4 text-xl font-bold md:text-[1.75rem]">"Tài khoản của tôi"</h1>
        <div class="flex max-w-[35rem] flex-col rounded-[14px] border border-ui-line bg-ui-surface px-4 py-4 md:px-[1.125rem]">
            <div class="flex items-center gap-3 pb-3">
                <div class="flex size-[3.25rem] shrink-0 items-center justify-center rounded-full bg-ui-accent-2 text-lg font-bold text-ui-surface">
                    {user.initials()}
                </div>
                <div class="flex min-w-0 flex-col gap-0.5">
                    <b class="break-words text-[1.0625rem]">{user.full_name.clone()}</b>
                    <span class="font-mono text-[0.8125rem] text-ui-muted">{format!("@{}", user.username)}</span>
                </div>
            </div>
            <div class="flex items-center justify-between gap-3 border-t border-ui-line-soft py-2.5 text-sm">
                <span class="shrink-0 whitespace-nowrap text-ui-muted">"Vai trò"</span>
                <span class="inline-flex h-[1.375rem] items-center whitespace-nowrap rounded-full bg-ui-accent-bg px-2 text-[0.8125rem] font-semibold text-ui-accent">
                    {role_text}
                </span>
            </div>
            <div class="flex items-center justify-between gap-3 border-t border-ui-line-soft py-2.5 text-sm">
                <span class="shrink-0 whitespace-nowrap text-ui-muted">"Bộ phận"</span>
                // One Suspense for the whole line (name, head mark, link): the link does not depend on `editing`
                <span class="flex min-h-5 flex-wrap items-center justify-end gap-x-3 gap-y-1">
                    <Suspense fallback=|| view! { <span class="invisible">"."</span> }>
                        {move || match mine.get().and_then(|r| r.ok()) {
                            Some(Some(d)) => view! {
                                <b>{d.name.clone()}</b>
                                {d.is_head.then(|| view! {
                                    <span class="text-[#8a6d00]">
                                        "★ "<span class="hidden md:inline">"Trưởng bộ phận"</span><span class="md:hidden">"Trưởng"</span>
                                    </span>
                                })}
                                <a href="/my-department" class="font-semibold text-ui-accent no-underline">"Bộ phận của tôi ▸"</a>
                            }
                            .into_any(),
                            Some(None) => view! { <span class="text-ui-ink-3">"Chưa phân bộ phận"</span> }.into_any(),
                            None => view! { <span class="invisible">"."</span> }.into_any(),
                        }}
                    </Suspense>
                </span>
            </div>
            <div class="flex items-center gap-1.5 pt-2.5" class:hidden=move || editing.get()>
                <button
                    type="button"
                    class="h-10 whitespace-nowrap rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface"
                    on:click=move |_| editing.set(true)
                >
                    "Đổi mật khẩu"
                </button>
            </div>
            <div class="flex flex-col gap-2.5 border-t border-ui-line-soft pt-3" class:hidden=move || !editing.get()>
                <b class="text-[0.9375rem]">"Đổi mật khẩu"</b>
                {move || editing.get().then(|| view! { <DoiMatKhauForm on_done=on_done on_cancel=on_cancel /> })}
            </div>
        </div>
        <theo_mua::TheoMua off=me.season_off />
        <thu_tu_the::ThuTuThe user=me />
    }
}
