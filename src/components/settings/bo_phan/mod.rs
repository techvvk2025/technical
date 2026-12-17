//! Cài đặt → Bộ phận (Admin): danh sách, thêm/sửa, ngừng/bật lại, xóa bộ phận rỗng.

use leptos::prelude::*;

use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::form::TextField;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::departments::{
    create_department, delete_department, list_departments, set_department_active, update_department, DepartmentItem,
};
use crate::api::settings::list_accounts;

const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";
const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";
const SMALL_BTN: &str = "rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 hover:text-white";

/// Hộp thêm / sửa. `item` = None là thêm mới.
#[component]
fn DepartmentModal(item: Option<DepartmentItem>, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let editing_id = item.as_ref().map(|d| d.id.clone());
    let title = if item.is_some() { "Sửa bộ phận" } else { "Thêm bộ phận" };
    let name = RwSignal::new(item.as_ref().map(|d| d.name.clone()).unwrap_or_default());
    let code = RwSignal::new(item.as_ref().map(|d| d.code.clone()).unwrap_or_default());
    let description = RwSignal::new(item.as_ref().map(|d| d.description.clone()).unwrap_or_default());
    let color = RwSignal::new(item.as_ref().map(|d| d.color.clone()).unwrap_or_else(|| "#38bdf8".to_string()));
    let error = RwSignal::new(None::<String>);

    let action = Action::new(move |input: &(String, String, String, String)| {
        let (name, code, description, color) = input.clone();
        let id = editing_id.clone();
        async move {
            match id {
                Some(id) => update_department(id, name, code, description, color).await,
                None => create_department(name, code, description, color).await,
            }
        }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Modal title=title on_close=on_close>
            <form
                class="space-y-4"
                on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    error.set(None);
                    action.dispatch((name.get(), code.get(), description.get(), color.get()));
                }
            >
                <TextField label="Tên bộ phận" value=name />
                <TextField label="Mã ngắn (chữ không dấu, số; VD KT, BEP)" value=code />
                <TextField label="Mô tả (không bắt buộc)" value=description />
                <label class="block">
                    <span class=LABEL_CLASS>"Màu"</span>
                    <input
                        type="color"
                        class="h-11 w-20 cursor-pointer rounded-xl border border-white/10 bg-slate-900/70 p-1"
                        prop:value=move || color.get()
                        on:input=move |ev| color.set(event_target_value(&ev))
                    />
                </label>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
                <div class="flex justify-end gap-2 pt-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu..." } else { "Lưu" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}

/// Hộp xác nhận ngừng / bật lại / xóa.
#[component]
fn ConfirmModal(item: DepartmentItem, kind: &'static str, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move {
            match kind {
                "delete" => delete_department(id).await,
                "stop" => set_department_active(id, false).await,
                _ => set_department_active(id, true).await,
            }
        }
    });
    let pending = action.pending();
    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    let (title, text, button) = match kind {
        "delete" => ("Xóa bộ phận?", "Chỉ xóa được bộ phận không còn thành viên. Không hoàn tác.", "Xóa bộ phận"),
        "stop" => ("Ngừng bộ phận?", "Bộ phận ngừng không nhận thêm người; thành viên hiện có giữ nguyên. Bật lại được bất cứ lúc nào.", "Ngừng"),
        _ => ("Bật lại bộ phận?", "Bộ phận sẽ nhận người trở lại.", "Bật lại"),
    };
    view! {
        <Modal title=title on_close=on_close>
            <p class="text-sm leading-relaxed text-slate-300">{text}</p>
            <p class="mt-2 text-sm font-medium text-white">{format!("{} ({})", item.name, item.code)}</p>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button type="button" class=if kind == "delete" { DANGER_CLASS } else { SUBMIT_CLASS } disabled=move || pending.get() on:click=move |_| { action.dispatch(()); }>
                    {move || if pending.get() { "Đang xử lý..." } else { button }}
                </button>
            </div>
        </Modal>
    }
}

#[component]
pub fn DepartmentsPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let departments = Resource::new(move || refresh.get(), |_| list_departments());
    // Chỉ để đếm người chưa phân bộ phận
    let accounts = Resource::new(move || refresh.get(), |_| list_accounts());
    let query = RwSignal::new(String::new());
    let filter = RwSignal::new("active"); // active | stopped | all
    let form = RwSignal::new(None::<Option<DepartmentItem>>); // Some(None) = thêm mới
    let confirm = RwSignal::new(None::<(DepartmentItem, &'static str)>);
    let bump = Callback::new(move |_: ()| refresh.update(|n| *n += 1));

    let chip = move |key: &'static str, label: &'static str| {
        view! {
            <button
                type="button"
                class=move || if filter.get() == key {
                    "rounded-full bg-cyan-400 px-4 py-1.5 text-xs font-semibold text-slate-950"
                } else {
                    "rounded-full bg-white/5 px-4 py-1.5 text-xs text-slate-300 hover:bg-white/10"
                }
                on:click=move |_| filter.set(key)
            >
                {label}
            </button>
        }
    };

    view! {
        <div class="mb-4 flex flex-wrap items-center gap-3">
            <input
                type="search"
                placeholder="Tìm bộ phận..."
                class="h-10 w-56 rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none"
                prop:value=move || query.get()
                on:input=move |ev| query.set(event_target_value(&ev))
            />
            {chip("active", "Đang dùng")}
            {chip("stopped", "Ngừng")}
            {chip("all", "Tất cả")}
            <button
                type="button"
                class="ml-auto inline-flex h-9 items-center gap-2 rounded-full bg-cyan-400 px-4 text-xs font-semibold text-slate-950 transition hover:bg-cyan-300"
                on:click=move |_| form.set(Some(None))
            >
                "+ Thêm bộ phận"
            </button>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || departments.get().map(|r| match r {
                Ok(list) => {
                    let needle = query.get().to_lowercase();
                    let f = filter.get();
                    let rows = list
                        .into_iter()
                        .filter(|d| match f { "active" => d.is_active, "stopped" => !d.is_active, _ => true })
                        .filter(|d| needle.is_empty() || d.name.to_lowercase().contains(&needle) || d.code.to_lowercase().contains(&needle))
                        .map(|d| {
                            let edit = d.clone();
                            let stop = d.clone();
                            let del = d.clone();
                            let dot = format!("background-color:{}", d.color);
                            let heads = if d.heads.is_empty() {
                                if d.is_active {
                                    view! { <span class="text-amber-300">"⚠ Chưa có trưởng"</span> }.into_any()
                                } else {
                                    view! { <span class="text-slate-500">"—"</span> }.into_any()
                                }
                            } else {
                                view! { <span>{d.heads.iter().map(|h| format!("★ {h}")).collect::<Vec<_>>().join(", ")}</span> }.into_any()
                            };
                            let name_class = if d.is_active { "text-slate-100" } else { "text-slate-500" };
                            let label = if d.is_active { d.name.clone() } else { format!("{} (ngừng dùng)", d.name) };
                            view! {
                                <tr class="border-t border-white/5 transition hover:bg-white/[0.03]">
                                    <td class="px-3 py-3">
                                        <span class="mr-2 inline-block size-2.5 rounded-full align-middle" style=dot></span>
                                        <span class=name_class>{label}</span>
                                    </td>
                                    <td class="px-3 py-3 font-mono text-xs text-slate-300">{d.code.clone()}</td>
                                    <td class="px-3 py-3 text-slate-200">{heads}</td>
                                    <td class="px-3 py-3 text-slate-200">{d.members}</td>
                                    <td class="px-3 py-3">
                                        <div class="flex flex-wrap justify-end gap-2">
                                            <button type="button" class=SMALL_BTN on:click=move |_| form.set(Some(Some(edit.clone())))>"Sửa"</button>
                                            {if d.is_active {
                                                view! { <button type="button" class=SMALL_BTN on:click=move |_| confirm.set(Some((stop.clone(), "stop")))>"Ngừng"</button> }.into_any()
                                            } else {
                                                view! { <button type="button" class=SMALL_BTN on:click=move |_| confirm.set(Some((stop.clone(), "start")))>"Bật lại"</button> }.into_any()
                                            }}
                                            {(d.members == 0).then(|| view! {
                                                <button type="button" class="rounded-full border border-rose-400/30 px-3 py-1.5 text-xs text-rose-300 transition hover:bg-rose-400/10" on:click=move |_| confirm.set(Some((del.clone(), "delete")))>"Xóa"</button>
                                            })}
                                        </div>
                                    </td>
                                </tr>
                            }
                        })
                        .collect_view();
                    view! {
                        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
                            <div class="overflow-auto">
                                <table class="w-full min-w-[40rem] text-sm">
                                    <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                                        <tr>
                                            <th class="px-3 py-3 text-left font-medium">"Bộ phận"</th>
                                            <th class="px-3 py-3 text-left font-medium">"Mã"</th>
                                            <th class="px-3 py-3 text-left font-medium">"Trưởng bộ phận"</th>
                                            <th class="px-3 py-3 text-left font-medium">"Thành viên"</th>
                                            <th class="px-3 py-3"></th>
                                        </tr>
                                    </thead>
                                    <tbody>{rows}</tbody>
                                </table>
                            </div>
                        </div>
                    }
                    .into_any()
                }
                Err(e) => view! { <ErrorNotice title="Không tải được danh sách bộ phận." message=e.to_string() /> }.into_any(),
            })}
        </Transition>

        <Transition fallback=|| ()>
            {move || accounts.get().and_then(|r| r.ok()).and_then(|list| {
                let n = list.iter().filter(|a| a.is_active && a.department_id.is_empty()).count();
                (n > 0).then(|| view! {
                    <p class="mt-4 rounded-xl border border-sky-400/20 bg-sky-400/10 px-4 py-3 text-sm text-sky-100">
                        {format!("{n} người chưa phân bộ phận — không dùng được tính năng đang giới hạn bộ phận. ")}
                        <a href="/settings?tab=users" class="font-semibold underline">"[Xem danh sách]"</a>
                    </p>
                })
            })}
        </Transition>

        {move || form.get().map(|item| view! {
            <DepartmentModal
                item=item
                on_close=Callback::new(move |_| form.set(None))
                on_saved=Callback::new(move |_| { form.set(None); bump.run(()); })
            />
        })}
        {move || confirm.get().map(|(item, kind)| view! {
            <ConfirmModal
                item=item
                kind=kind
                on_close=Callback::new(move |_| confirm.set(None))
                on_done=Callback::new(move |_| { confirm.set(None); bump.run(()); })
            />
        })}
    }
}
