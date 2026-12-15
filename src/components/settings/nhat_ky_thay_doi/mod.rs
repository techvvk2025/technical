//! Tab "Nhật ký thay đổi" trong Cài đặt: bộ lọc + bảng; bảng và dòng ở file con.

mod bang;
mod hang;

use leptos::prelude::*;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::icons::{Icon, IconKind};
use crate::api::settings::{action_label, entity_label, list_audit_actors, list_audit_log, AuditFilter, AUDIT_ACTIONS, AUDIT_ENTITIES};
use self::bang::AuditTable;

const SELECT_CLASS: &str = "h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-slate-100 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

const LABEL_CLASS: &str = "mb-1 block text-[11px] font-medium uppercase tracking-wide text-slate-400";

/// Nhật ký thay đổi dữ liệu: ai, lúc nào, làm gì, trước và sau.
#[component]
pub fn AuditPanel() -> impl IntoView {
    let filter = RwSignal::new(AuditFilter::default());
    let actors = Resource::new(|| (), |_| list_audit_actors());
    let page = Resource::new(move || filter.get(), |f| list_audit_log(f));
    let draft = RwSignal::new(String::new());

    let on_search = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = draft.get();
        filter.update(|f| {
            f.search = text;
            f.page = 1;
        });
    };

    let entity_options = AUDIT_ENTITIES
        .iter()
        .map(|&e| {
            view! {
                <option class="bg-slate-900" value=e selected=move || filter.with(|f| f.entity == e)>
                    {entity_label(e)}
                </option>
            }
        })
        .collect_view();
    let action_options = AUDIT_ACTIONS
        .iter()
        .map(|&a| {
            view! {
                <option class="bg-slate-900" value=a selected=move || filter.with(|f| f.action == a)>
                    {action_label(a)}
                </option>
            }
        })
        .collect_view();

    view! {
        <div class="space-y-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <form class="flex gap-2" on:submit=on_search>
                <div class="relative flex-1">
                    <span class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400">
                        <Icon kind=IconKind::Search class="size-4" />
                    </span>
                    <input
                        type="search"
                        placeholder="Tìm trong nội dung (ví dụ mã thiết bị, tên đăng nhập)..."
                        class="h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 pl-10 pr-3 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                </div>
                <button
                    type="submit"
                    class="h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
                >
                    "Tìm"
                </button>
            </form>
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
                <label class="block">
                    <span class=LABEL_CLASS>"Người thực hiện"</span>
                    // The whole Resource-dependent <select> must live inside Suspense/Transition so SSR and
                    // hydrate agree; reading `actors` outside hung the server under concurrent SSR (TASK-110 QA-1-01).
                    <Transition fallback=|| view! {
                        <select class=SELECT_CLASS disabled=true>
                            <option class="bg-slate-900" value="">"Tất cả"</option>
                        </select>
                    }>
                        {move || actors.get().map(|r| {
                            // Load error: keep only "Tất cả" + "Hệ thống" as before.
                            let list = r.unwrap_or_default();
                            let options = list
                                .into_iter()
                                .map(|a| {
                                    let value = a.id.clone();
                                    let current = a.id.clone();
                                    view! {
                                        <option class="bg-slate-900" value=value selected=move || filter.with(|f| f.user_id == current)>
                                            {a.label}
                                        </option>
                                    }
                                })
                                .collect_view();
                            view! {
                                <select
                                    class=SELECT_CLASS
                                    on:change=move |ev| filter.update(|f| {
                                        f.user_id = event_target_value(&ev);
                                        f.page = 1;
                                    })
                                >
                                    <option class="bg-slate-900" value="">"Tất cả"</option>
                                    <option class="bg-slate-900" value="SYSTEM" selected=move || filter.with(|f| f.user_id == "SYSTEM")>
                                        "Hệ thống / dòng lệnh"
                                    </option>
                                    {options}
                                </select>
                            }
                        })}
                    </Transition>
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Đối tượng"</span>
                    <select
                        class=SELECT_CLASS
                        on:change=move |ev| filter.update(|f| {
                            f.entity = event_target_value(&ev);
                            f.page = 1;
                        })
                    >
                        <option class="bg-slate-900" value="">"Tất cả"</option>
                        {entity_options}
                    </select>
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Hành động"</span>
                    <select
                        class=SELECT_CLASS
                        on:change=move |ev| filter.update(|f| {
                            f.action = event_target_value(&ev);
                            f.page = 1;
                        })
                    >
                        <option class="bg-slate-900" value="">"Tất cả"</option>
                        {action_options}
                    </select>
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Từ ngày"</span>
                    <input
                        type="date"
                        class=SELECT_CLASS
                        prop:value=move || filter.with(|f| f.from.clone())
                        on:change=move |ev| filter.update(|f| {
                            f.from = event_target_value(&ev);
                            f.page = 1;
                        })
                    />
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Đến ngày"</span>
                    <input
                        type="date"
                        class=SELECT_CLASS
                        prop:value=move || filter.with(|f| f.to.clone())
                        on:change=move |ev| filter.update(|f| {
                            f.to = event_target_value(&ev);
                            f.page = 1;
                        })
                    />
                </label>
                <div class="flex items-end">
                    <button
                        type="button"
                        class="h-10 w-full rounded-xl border border-white/10 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white"
                        on:click=move |_| {
                            draft.set(String::new());
                            filter.set(AuditFilter::default());
                        }
                    >
                        "Xóa bộ lọc"
                    </button>
                </div>
            </div>
        </div>

        <div class="mt-4">
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    page.get().map(|result| match result {
                        Ok(data) => view! { <AuditTable data=data filter=filter /> }.into_any(),
                        Err(e) => view! {
                            <ErrorNotice title="Không tải được nhật ký." message=e.to_string() />
                        }
                        .into_any(),
                    })
                }}
            </Transition>
        </div>
    }
}
