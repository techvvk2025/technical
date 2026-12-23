//! "Bộ phận của tôi": bộ phận của người đang đăng nhập. Trưởng bộ phận thêm người chưa có bộ phận và gỡ thành viên của mình.
//! Không đổi vai trò, không tạo tài khoản (chỉ Admin). Quyền trưởng được máy chủ kiểm lại ở mỗi thao tác.

use leptos::prelude::*;

use crate::components::equipment_table::TableSkeleton;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::{sees_errors, LoadError};
use crate::state::UserContext;
use crate::api::departments::{head_add_member, head_candidates, head_remove_member, my_department, MemberItem, OwnDepartment};

const SMALL_BTN: &str = "rounded-full border border-white/10 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 hover:text-white";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const SELECT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";
const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

#[component]
fn AddMemberModal(on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let user = expect_context::<UserContext>();
    let candidates = Resource::new(|| (), |_| head_candidates());
    let chosen = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let action = Action::new(move |id: &String| {
        let id = id.clone();
        async move { head_add_member(id).await }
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
    view! {
        <Modal title="Thêm người vào bộ phận" on_close=on_close>
            <p class="mb-3 text-sm text-slate-300">"Chỉ hiện người chưa thuộc bộ phận nào. Muốn chuyển người từ bộ phận khác, hãy nhờ Admin."</p>
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || candidates.get().map(|r| match r {
                    Ok(list) if list.is_empty() => view! { <p class="text-sm text-slate-400">"Không còn ai chưa có bộ phận."</p> }.into_any(),
                    Ok(list) => view! {
                        <select class=SELECT_CLASS on:change=move |ev| chosen.set(event_target_value(&ev))>
                            <option class="bg-slate-900" value="">"— Chọn người —"</option>
                            {list.into_iter().map(|c| view! { <option class="bg-slate-900" value=c.id.clone()>{format!("{} ({}) · {}", c.full_name, c.username, c.role)}</option> }).collect_view()}
                        </select>
                    }.into_any(),
                    Err(e) => {
                        // Only an Admin sees a load error (TASK-161); everyone else gets an empty area
                        let show = user.0.get().map(|u| sees_errors(&u)).unwrap_or(false);
                        view! { <LoadError show=show title="Không tải được danh sách." message=crate::components::ui::err_text(&e) /> }.into_any()
                    }
                })}
            </Transition>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    disabled=move || pending.get() || chosen.get().is_empty()
                    on:click=move |_| { action.dispatch(chosen.get()); }
                >
                    {move || if pending.get() { "Đang thêm..." } else { "Thêm vào bộ phận" }}
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn Members(dept: OwnDepartment, refresh: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let adding = RwSignal::new(false);
    let remove = Action::new(move |id: &String| {
        let id = id.clone();
        async move { head_remove_member(id).await }
    });
    Effect::new(move |_| match remove.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message.clone());
            if r.ok {
                refresh.update(|n| *n += 1);
            }
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    let rows = dept
        .members
        .into_iter()
        .map(|m: MemberItem| {
            let id = m.id.clone();
            view! {
                <tr class="border-t border-white/5">
                    <td class="px-3 py-3 text-slate-100">{format!("{}{}", m.full_name, if m.is_head { " ★" } else { "" })}</td>
                    <td class="px-3 py-3 text-slate-300">{m.role.clone()}</td>
                    <td class="px-3 py-3 text-slate-300">{if m.is_active { "Hoạt động" } else { "Đã khóa" }}</td>
                    <td class="px-3 py-3 text-right">
                        {if m.is_head {
                            view! { <span class="text-xs text-slate-500">"Trưởng"</span> }.into_any()
                        } else {
                            view! { <button type="button" class=SMALL_BTN on:click=move |_| { remove.dispatch(id.clone()); }>"Gỡ khỏi bộ phận"</button> }.into_any()
                        }}
                    </td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
            <table class="w-full text-sm">
                <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                    <tr>
                        <th class="px-3 py-3 text-left font-medium">"Thành viên"</th>
                        <th class="px-3 py-3 text-left font-medium">"Vai trò"</th>
                        <th class="px-3 py-3 text-left font-medium">"Trạng thái"</th>
                        <th class="px-3 py-3"></th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
        <button
            type="button"
            class="mt-4 inline-flex h-10 items-center rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
            on:click=move |_| adding.set(true)
        >
            "+ Thêm người vào bộ phận"
        </button>
        <p class="mt-4 rounded-xl border border-sky-400/20 bg-sky-400/10 px-4 py-3 text-sm text-sky-100">
            "Trưởng bộ phận không đổi được vai trò và không tạo tài khoản mới (chỉ Admin)."
        </p>
        {move || adding.get().then(|| view! {
            <AddMemberModal
                on_close=Callback::new(move |_| adding.set(false))
                on_done=Callback::new(move |_| { adding.set(false); refresh.update(|n| *n += 1); })
            />
        })}
    }
}

#[component]
pub fn MyDepartmentPage() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let mine = Resource::new(move || refresh.get(), |_| my_department());
    view! {
        <Suspense fallback=|| view! { <TableSkeleton /> }>
            {move || mine.get().map(|r| match r {
                Ok(Some(d)) => {
                    let head = d.is_head;
                    let dot = format!("background-color:{}", d.color);
                    view! {
                        <div class="mb-4 flex flex-wrap items-center justify-between gap-2">
                            <h1 class="text-lg font-semibold text-white">
                                <span class="mr-2 inline-block size-3 rounded-full align-middle" style=dot></span>
                                {d.name.clone()}
                                {(!d.is_active).then(|| view! { <span class="ml-2 text-sm font-normal text-amber-300">"(bộ phận đang ngừng)"</span> })}
                            </h1>
                            <span class="text-sm text-slate-400">{if head { "Bạn là trưởng bộ phận ★" } else { "Bạn là thành viên của bộ phận này" }}</span>
                        </div>
                        {if head {
                            view! { <Members dept=d refresh=refresh /> }.into_any()
                        } else {
                            view! { <p class="text-sm text-slate-400">"Chỉ trưởng bộ phận xem được danh sách thành viên."</p> }.into_any()
                        }}
                    }
                    .into_any()
                }
                Ok(None) => view! { <p class="text-sm text-slate-400">"Bạn chưa thuộc bộ phận nào. Liên hệ Admin để được xếp vào bộ phận."</p> }.into_any(),
                Err(e) => view! { <p class=ERROR_CLASS role="alert">{crate::components::ui::err_text(&e)}</p> }.into_any(),
            })}
        </Suspense>
    }
}
