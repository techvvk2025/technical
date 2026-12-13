//! Cài đặt → Ứng dụng: phần phân quyền theo bộ phận và ngoại lệ theo người cho từng tính năng, và "Xem thử như…".
//! Luật xét quyền nằm ở máy chủ (`server::apps::evaluate`); phần này chỉ cấu hình và hiển thị.

use leptos::prelude::*;

use super::form::TextField;
use super::modal::Modal;
use super::toast::Toasts;
use crate::api::apps::{
    preview_features_of, set_feature_departments, set_feature_override, AppAdminItem, FeatureAdminItem, OverrideItem,
};
use crate::api::departments::DepartmentItem;
use crate::api::settings::AccountItem;

const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const SELECT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

/// Dữ liệu dùng chung cho các hàng tính năng.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ScopeData {
    pub departments: Vec<DepartmentItem>,
    pub overrides: Vec<OverrideItem>,
    pub accounts: Vec<AccountItem>,
}

/// Các ô chọn bộ phận được dùng một tính năng. Không hiện gì khi chưa có bộ phận nào.
#[component]
pub fn DepartmentChecks(item: FeatureAdminItem, scope: ScopeData, on_changed: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let all_ids: Vec<String> = scope.departments.iter().map(|d| d.id.clone()).collect();
    // None = mọi bộ phận được dùng
    let current: Vec<String> = item.departments.clone().unwrap_or_else(|| all_ids.clone());
    let key = item.key.clone();
    let boxes = scope
        .departments
        .iter()
        .filter(|d| d.is_active || current.contains(&d.id))
        .map(|d| {
            let id = d.id.clone();
            let checked = current.contains(&id);
            let dot = format!("background-color:{}", d.color);
            let label = if d.is_active { d.name.clone() } else { format!("{} (ngừng)", d.name) };
            let current = current.clone();
            let key = key.clone();
            view! {
                <label class="inline-flex items-center gap-1.5 text-xs text-slate-300">
                    <input
                        type="checkbox"
                        prop:checked=checked
                        disabled=move || busy.get()
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            let mut next: Vec<String> = current.iter().filter(|x| **x != id).cloned().collect();
                            if on {
                                next.push(id.clone());
                            }
                            busy.set(true);
                            let key = key.clone();
                            leptos::task::spawn_local(async move {
                                match set_feature_departments(key, next, false).await {
                                    Ok(r) => {
                                        toasts.push(r.ok, r.message);
                                        on_changed.run(());
                                    }
                                    Err(_) => toasts.push(false, NETWORK_ERROR),
                                }
                                busy.set(false);
                            });
                        }
                    />
                    <span class="inline-block size-2 rounded-full" style=dot></span>
                    {label}
                </label>
            }
        })
        .collect_view();
    let any = !scope.departments.is_empty();
    any.then(|| {
        view! {
            <div class="mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 px-2 pb-1">
                <span class="text-xs text-slate-500">"Bộ phận được dùng:"</span>
                {boxes}
                {item.departments.is_some().then(|| view! {
                    <span class="text-xs text-amber-300">"Đang giới hạn · người chưa có bộ phận vẫn xét theo vai trò"</span>
                })}
            </div>
        }
    })
}

/// Nút "Ngoại lệ" và hộp quản lý ngoại lệ của một tính năng.
#[component]
pub fn ExceptionButton(item: FeatureAdminItem, scope: ScopeData, on_changed: Callback<()>) -> impl IntoView {
    let open = RwSignal::new(false);
    let mine: Vec<OverrideItem> = scope.overrides.iter().filter(|o| o.feature_key == item.key).cloned().collect();
    let count = mine.len();
    let label = if count == 0 { "Ngoại lệ".to_string() } else { format!("Ngoại lệ ({count})") };
    let class = if count == 0 {
        "h-8 rounded-full border border-white/10 px-3 text-xs text-slate-300 transition hover:bg-white/10"
    } else {
        "h-8 rounded-full border border-amber-300/40 bg-amber-300/10 px-3 text-xs font-semibold text-amber-200 transition hover:bg-amber-300/20"
    };
    view! {
        <button type="button" class=class on:click=move |_| open.set(true)>{label}</button>
        {move || open.get().then(|| view! {
            <ExceptionModal
                item=item.clone()
                overrides=mine.clone()
                accounts=scope.accounts.clone()
                on_close=Callback::new(move |_| open.set(false))
                on_changed=on_changed
            />
        })}
    }
}

#[component]
fn ExceptionModal(
    item: FeatureAdminItem,
    overrides: Vec<OverrideItem>,
    accounts: Vec<AccountItem>,
    on_close: Callback<()>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let person = RwSignal::new(String::new());
    let mode = RwSignal::new("SHOW".to_string());
    let reason = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let key = item.key.clone();

    let save = Action::new({
        let key = key.clone();
        move |input: &(String, String, String)| {
            let (user, mode, reason) = input.clone();
            let key = key.clone();
            async move { set_feature_override(key, user, mode, reason).await }
        }
    });
    let pending = save.pending();
    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_changed.run(());
            on_close.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let options = accounts
        .iter()
        .filter(|a| a.is_active && a.role != "ADMIN")
        .map(|a| view! { <option class="bg-slate-900" value=a.id.clone()>{format!("{} ({}) · {}", a.full_name, a.username, crate::api::settings::role_label(&a.role))}</option> })
        .collect_view();
    let rows = overrides
        .into_iter()
        .map(|o| {
            let uid = o.user_id.clone();
            let badge = if o.mode == "SHOW" {
                ("Luôn hiện", "rounded-full bg-emerald-400/15 px-2 py-0.5 text-xs text-emerald-200")
            } else {
                ("Luôn ẩn", "rounded-full bg-rose-400/15 px-2 py-0.5 text-xs text-rose-200")
            };
            view! {
                <li class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/10 px-3 py-2">
                    <div class="min-w-0">
                        <p class="text-sm text-white">{format!("{} ({})", o.full_name, o.username)} " " <span class=badge.1>{badge.0}</span></p>
                        <p class="text-xs text-slate-400">{format!("Lý do: {}", o.reason)}</p>
                    </div>
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-200 hover:bg-white/10"
                        disabled=move || pending.get()
                        on:click=move |_| { save.dispatch((uid.clone(), String::new(), String::new())); }
                    >
                        "Gỡ ngoại lệ"
                    </button>
                </li>
            }
        })
        .collect_view();

    view! {
        <Modal title=format!("Ngoại lệ: {}", item.name) on_close=on_close>
            <p class="mb-3 text-sm text-slate-300">
                "Ngoại lệ thắng vai trò và bộ phận: \"Luôn hiện\" cho người đó dùng dù vai trò hoặc bộ phận không được phép, \"Luôn ẩn\" chặn dù được phép. "
                "Công tắc Tắt và quyền tối thiểu trong code vẫn áp dụng; Admin không có ngoại lệ."
            </p>
            <ul class="mb-4 space-y-2">{rows}</ul>
            <form
                class="space-y-3 rounded-2xl border border-white/10 bg-white/[0.03] p-4"
                on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    error.set(None);
                    if person.get().is_empty() {
                        error.set(Some("Chọn người cần đặt ngoại lệ.".to_string()));
                        return;
                    }
                    save.dispatch((person.get(), mode.get(), reason.get()));
                }
            >
                <p class="text-xs font-semibold uppercase tracking-wider text-slate-500">"Thêm ngoại lệ"</p>
                <select class=SELECT_CLASS on:change=move |ev| person.set(event_target_value(&ev))>
                    <option class="bg-slate-900" value="">"— Chọn người —"</option>
                    {options}
                </select>
                <div class="flex gap-4 text-sm text-slate-200">
                    <label class="inline-flex items-center gap-2">
                        <input type="radio" name="override_mode" prop:checked=move || mode.get() == "SHOW" on:change=move |_| mode.set("SHOW".to_string()) />
                        "Luôn hiện"
                    </label>
                    <label class="inline-flex items-center gap-2">
                        <input type="radio" name="override_mode" prop:checked=move || mode.get() == "HIDE" on:change=move |_| mode.set("HIDE".to_string()) />
                        "Luôn ẩn"
                    </label>
                </div>
                <TextField label="Lý do (bắt buộc, tối đa 200 ký tự)" value=reason />
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <div class="flex justify-end gap-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Đóng"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu..." } else { "Lưu ngoại lệ" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}

/// "Xem thử như…": chọn một người và chỉ hiện bảng các chức năng người đó có (không đăng nhập thay ai).
#[component]
pub fn PreviewAs(apps: Vec<AppAdminItem>, accounts: Vec<AccountItem>) -> impl IntoView {
    let person = RwSignal::new(String::new());
    let result = Resource::new(
        move || person.get(),
        |id| async move {
            if id.is_empty() {
                Ok(None)
            } else {
                preview_features_of(id).await.map(Some)
            }
        },
    );
    let options = accounts
        .iter()
        .filter(|a| a.is_active)
        .map(|a| view! { <option class="bg-slate-900" value=a.id.clone()>{format!("{} ({}) · {}", a.full_name, a.username, crate::api::settings::role_label(&a.role))}</option> })
        .collect_view();
    view! {
        <div class="mb-4 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <div class="flex flex-wrap items-center gap-3">
                <span class="text-sm font-semibold text-white">"Xem thử như…"</span>
                <select class="h-10 min-w-56 rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none" on:change=move |ev| person.set(event_target_value(&ev))>
                    <option class="bg-slate-900" value="">"— Chọn người —"</option>
                    {options}
                </select>
                <span class="text-xs text-slate-500">"Chỉ liệt kê chức năng người đó có, theo đúng luật thật. Bạn không bị đăng nhập thay họ."</span>
            </div>
            <Transition fallback=|| ()>
                {move || result.get().map(|r| match r {
                    Ok(Some(keys)) => {
                        let groups = apps
                            .iter()
                            .filter_map(|a| {
                                let names: Vec<String> = a.features.iter().filter(|f| keys.contains(&f.key)).map(|f| f.name.clone()).collect();
                                (!names.is_empty()).then(|| view! {
                                    <div class="rounded-xl border border-white/10 p-3">
                                        <p class="mb-1 text-xs font-semibold text-cyan-200">{format!("{} {}", a.icon, a.name)}</p>
                                        <ul class="space-y-0.5 text-xs text-slate-300">
                                            {names.into_iter().map(|n| view! { <li>"✔ " {n}</li> }).collect_view()}
                                        </ul>
                                    </div>
                                })
                            })
                            .collect_view();
                        let total = keys.len();
                        view! {
                            <p class="mt-3 text-xs text-slate-400">{format!("Người này dùng được {total} chức năng:")}</p>
                            <div class="mt-2 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">{groups}</div>
                        }
                        .into_any()
                    }
                    Ok(None) => ().into_any(),
                    Err(e) => view! { <p class=format!("mt-3 {ERROR_CLASS}")>{e.to_string()}</p> }.into_any(),
                })}
            </Transition>
        </div>
    }
}
