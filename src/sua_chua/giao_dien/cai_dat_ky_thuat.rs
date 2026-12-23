//! Ô "Bộ phận kỹ thuật" ở Cài đặt ứng dụng › MAINTENANCE REQUIRED (Admin). Bộ phận được chọn xem mọi phiếu; Người quản trị
//! của bộ phận đó nhận sửa. Chưa chọn thì giữ cách cũ và hiện dòng nhắc.

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::components::toast::Toasts;
use super::chung::fail_text;

#[component]
pub fn TechDepartmentBox() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let version = RwSignal::new(0u32);
    let data = Resource::new(move || version.get(), |_| suachua_tech_department_get());
    let busy = RwSignal::new(false);
    let save = move |id: String| {
        busy.set(true);
        spawn_local(async move {
            match suachua_tech_department_save(id).await {
                Ok(o) => toasts.push(o.ok, o.message),
                Err(e) => toasts.push(false, fail_text(&e)),
            }
            version.update(|v| *v += 1);
            busy.set(false);
        });
    };
    view! {
        <Transition fallback=|| ()>
            {move || data.get().map(|r| match r {
                Err(e) => view! { <p class="text-[0.8125rem] text-ui-warn-ink" role="alert">{fail_text(&e)}</p> }.into_any(),
                Ok(d) => {
                    let none = d.id.is_empty();
                    let current = d.id.clone();
                    view! {
                        <div class="flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5" data-testid="bo-phan-ky-thuat">
                            <label class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-[0.8125rem]">
                                <span class="font-semibold">"Bộ phận kỹ thuật"</span>
                                <select
                                    class="h-10 min-w-48 flex-1 rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink disabled:opacity-60 md:flex-none"
                                    disabled=move || busy.try_get().unwrap_or(true)
                                    on:change=move |ev| save(event_target_value(&ev))
                                >
                                    <option value="" selected=none>"Chưa chọn"</option>
                                    {d.departments.into_iter().map(|(id, name)| { let sel = id == current; view! { <option value=id selected=sel>{name}</option> } }).collect_view()}
                                </select>
                            </label>
                            {none.then(|| view! {
                                <p class="rounded-lg bg-ui-warn-bg px-2.5 py-1.5 text-xs text-ui-warn-ink" role="status">
                                    "Chưa chọn bộ phận kỹ thuật: mọi Người quản trị đang xem và nhận sửa được tất cả phiếu."
                                </p>
                            })}
                        </div>
                    }.into_any()
                }
            })}
        </Transition>
    }
}

/// Ô "Bộ phận người hỗ trợ" ở Cài đặt ứng dụng › Bảo trì (Admin): người của bộ phận này hiện ở ô "Người hỗ trợ" của form
/// Bảo trì thiết bị. Mặc định theo Bộ phận kỹ thuật.
#[component]
pub fn SupportDepartmentBox() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let version = RwSignal::new(0u32);
    let data = Resource::new(move || version.get(), |_| suachua_support_department_get());
    let busy = RwSignal::new(false);
    let save = move |id: String| {
        busy.set(true);
        spawn_local(async move {
            match suachua_support_department_save(id).await {
                Ok(o) => toasts.push(o.ok, o.message),
                Err(e) => toasts.push(false, fail_text(&e)),
            }
            version.update(|v| *v += 1);
            busy.set(false);
        });
    };
    view! {
        <Transition fallback=|| ()>
            {move || data.get().map(|r| match r {
                Err(e) => view! { <p class="text-[0.8125rem] text-ui-warn-ink" role="alert">{fail_text(&e)}</p> }.into_any(),
                Ok(d) => {
                    let none = d.id.is_empty();
                    let thieu = none && d.default_name.is_empty();
                    let mac_dinh = if d.default_name.is_empty() { "Mặc định: bộ phận kỹ thuật".to_string() } else { format!("Mặc định: bộ phận kỹ thuật ({})", d.default_name) };
                    let current = d.id.clone();
                    view! {
                        <div class="flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5" data-testid="bo-phan-ho-tro">
                            <label class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-[0.8125rem]">
                                <span class="font-semibold">"Bộ phận người hỗ trợ (form Bảo trì thiết bị)"</span>
                                <select
                                    class="h-10 min-w-48 flex-1 rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink disabled:opacity-60 md:flex-none"
                                    disabled=move || busy.try_get().unwrap_or(true)
                                    on:change=move |ev| save(event_target_value(&ev))
                                >
                                    <option value="" selected=none>{mac_dinh}</option>
                                    {d.departments.into_iter().map(|(id, name)| { let sel = id == current; view! { <option value=id selected=sel>{name}</option> } }).collect_view()}
                                </select>
                            </label>
                            {thieu.then(|| view! {
                                <p class="rounded-lg bg-ui-warn-bg px-2.5 py-1.5 text-xs text-ui-warn-ink" role="status">
                                    "Chưa có bộ phận kỹ thuật (MAINTENANCE REQUIRED › Bộ phận kỹ thuật): chọn một bộ phận ở đây thì ô Người hỗ trợ mới có danh sách."
                                </p>
                            })}
                        </div>
                    }.into_any()
                }
            })}
        </Transition>
    }
}
