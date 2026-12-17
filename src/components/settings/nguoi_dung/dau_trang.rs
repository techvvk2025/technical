//! Đầu trang tab Người dùng: tiêu đề, ô tìm, ô Vai trò, ô Bộ phận, nút "+ Thêm tài khoản".
//! Ô Bộ phận lấy danh sách từ `accounts` nên nằm trong `<Transition>`; trong lúc tải là ô khoá cùng cỡ.

use leptos::prelude::*;
use crate::api::settings::{role_label, AccountItem, ROLES};
use super::bo_loc::{dept_options, DeptFilter};

const BOX_CLASS: &str = "h-[38px] min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink md:h-10 md:px-3";

#[component]
pub(super) fn DauTrangNguoiDung(
    accounts: Resource<Result<Vec<AccountItem>, ServerFnError>>,
    text: RwSignal<String>,
    role: RwSignal<String>,
    dept: RwSignal<DeptFilter>,
    on_create: Callback<()>,
) -> impl IntoView {
    let role_options = ROLES
        .iter()
        .map(|&code| view! { <option value=code selected=move || role.get() == code>{role_label(code)}</option> })
        .collect_view();
    view! {
        <header class="mb-2 flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
            <h1 class="m-0 text-xl font-bold md:text-[28px]">"Người dùng"</h1>
            <button
                type="button"
                class="order-2 min-h-[38px] whitespace-nowrap rounded-lg bg-ui-accent-2 px-3 text-[13px] font-semibold text-ui-surface md:order-3 md:min-h-10 md:rounded-[10px] md:px-4 md:text-sm"
                on:click=move |_| on_create.run(())
            >
                "+ Thêm tài khoản"
            </button>
            <div class="order-3 grid basis-full grid-cols-2 gap-1.5 md:order-2 md:ml-auto md:flex md:basis-auto md:items-center md:gap-2">
                <input
                    type="search"
                    placeholder="Tìm theo tên…"
                    aria-label="Tìm theo tên"
                    class=format!("{BOX_CLASS} col-span-2 w-full md:w-[170px]")
                    prop:value=move || text.get()
                    on:input=move |ev| text.set(event_target_value(&ev))
                />
                <select
                    aria-label="Vai trò"
                    class=format!("{BOX_CLASS} w-full md:w-auto")
                    prop:value=move || role.get()
                    on:change=move |ev| role.set(event_target_value(&ev))
                >
                    <option value="" selected=move || role.get().is_empty()>"Tất cả vai trò"</option>
                    {role_options}
                </select>
                <Transition fallback=|| view! {
                    <select aria-label="Bộ phận" class=format!("{BOX_CLASS} w-full md:w-auto") disabled=true>
                        <option value="">"Tất cả bộ phận"</option>
                    </select>
                }>
                    {move || {
                        accounts.get().and_then(|r| r.ok()).map(|list| {
                            let options = dept_options(&list)
                                .into_iter()
                                .map(|(id, name)| {
                                    let sel = id.clone();
                                    view! { <option value=id selected=move || dept.get() == DeptFilter::Id(sel.clone())>{name}</option> }
                                })
                                .collect_view();
                            view! {
                                <select
                                    aria-label="Bộ phận"
                                    class=format!("{BOX_CLASS} w-full md:w-auto")
                                    prop:value=move || dept.get().option_value()
                                    on:change=move |ev| dept.set(DeptFilter::from_option_value(&event_target_value(&ev)))
                                >
                                    <option value="" selected=move || dept.get() == DeptFilter::All>"Tất cả bộ phận"</option>
                                    {options}
                                    <option value="chua-phan" selected=move || dept.get() == DeptFilter::Unassigned>"Chưa phân bộ phận"</option>
                                </select>
                            }
                        })
                    }}
                </Transition>
            </div>
        </header>
    }
}
