//! Cửa sổ "Sửa" tài khoản.

use leptos::prelude::*;
use crate::components::form::TextField;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::settings::{update_account, AccountItem};
use crate::api::departments::{create_department, list_departments, set_account_department};
use crate::api::validate::check_full_name;
use super::chung::{CANCEL_CLASS, ERROR_CLASS, LABEL_CLASS, NETWORK_ERROR, SELECT_CLASS, SUBMIT_CLASS, role_options};

#[component]
pub(super) fn EditAccountModal(item: AccountItem, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let is_me = item.is_me;
    let user_id = item.id.clone();
    let username = item.username.clone();

    let full_name = RwSignal::new(item.full_name.clone());
    let role = RwSignal::new(item.role.clone());
    let error = RwSignal::new(None::<String>);

    // Bộ phận: "" = chưa phân, "__new__" = tạo bộ phận mới ngay trong hộp này
    let old_dept = item.department_id.clone();
    let old_head = item.is_head;
    let old_name = item.full_name.clone();
    let old_role = item.role.clone();
    let current_dept = item.department_id.clone();
    let dept = RwSignal::new(item.department_id.clone());
    let is_head = RwSignal::new(item.is_head);
    let new_dept_name = RwSignal::new(String::new());
    let new_dept_code = RwSignal::new(String::new());
    let departments = Resource::new(|| (), |_| list_departments());

    // Một lần Lưu: sửa họ tên/vai trò (nếu đổi) rồi bộ phận (nếu đổi). Dừng ở bước đầu tiên bị từ chối.
    let action = Action::new(move |input: &(String, String, String, bool, String, String)| {
        let (full_name, role, dept, head, new_name, new_code) = input.clone();
        let user_id = user_id.clone();
        let (old_dept, old_name, old_role) = (old_dept.clone(), old_name.clone(), old_role.clone());
        async move {
            let mut message = String::new();
            if full_name != old_name || role != old_role {
                let r = update_account(user_id.clone(), full_name, role).await?;
                if !r.ok {
                    return Ok(r);
                }
                message = r.message;
            }
            let mut dept_id = dept.clone();
            if dept == "__new__" {
                let r = create_department(new_name, new_code, String::new(), "#38bdf8".to_string()).await?;
                if !r.ok {
                    return Ok(r);
                }
                dept_id = r.code;
            }
            if dept_id != old_dept || head != old_head {
                let r = set_account_department(user_id, dept_id, head).await?;
                if !r.ok {
                    return Ok(r);
                }
                message = r.message;
            }
            Ok::<_, ServerFnError>(crate::api::equipment::MutationResult { ok: true, message, code: String::new() })
        }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, if r.message.is_empty() { "Không có thay đổi nào.".to_string() } else { r.message.clone() });
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        if let Err(m) = check_full_name(&full_name.get()) {
            error.set(Some(m));
            return;
        }
        if dept.get() == "__new__" && (new_dept_name.get().trim().is_empty() || new_dept_code.get().trim().is_empty()) {
            error.set(Some("Nhập tên và mã ngắn cho bộ phận mới.".to_string()));
            return;
        }
        let head = is_head.get() && !dept.get().is_empty();
        action.dispatch((full_name.get(), role.get(), dept.get(), head, new_dept_name.get(), new_dept_code.get()));
    };

    let options = role_options(role);

    view! {
        <Modal title="Sửa tài khoản" on_close=on_close>
            <form class="space-y-4" on:submit=on_submit>
                <p class="rounded-xl border border-white/10 bg-white/[0.03] px-3.5 py-2.5 text-sm text-slate-300">
                    "Tên đăng nhập: " <span class="font-mono text-white">{username}</span>
                </p>
                <TextField label="Họ tên" value=full_name />
                <label class="block">
                    <span class=LABEL_CLASS>"Vai trò"</span>
                    <select
                        class=SELECT_CLASS
                        disabled=is_me
                        on:change=move |ev| role.set(event_target_value(&ev))
                    >
                        {options}
                    </select>
                </label>
                {is_me.then(|| view! {
                    <p class="text-xs text-slate-500">"Bạn không thể tự đổi vai trò của chính mình."</p>
                })}
                <label class="block">
                    <span class=LABEL_CLASS>"Bộ phận"</span>
                    <Transition fallback=|| view! { <p class="text-xs text-slate-500">"Đang tải bộ phận…"</p> }>
                        {
                            let current_dept = current_dept.clone();
                            move || {
                                let current_dept = current_dept.clone();
                                departments.get().map(move |r| match r {
                                    Ok(list) => view! {
                                        <select
                                            class=SELECT_CLASS
                                            prop:value=move || dept.get()
                                            on:change=move |ev| dept.set(event_target_value(&ev))
                                        >
                                            {list.into_iter().filter(|d| d.is_active || d.id == current_dept).map(|d| {
                                                let id = d.id.clone();
                                                let label = if d.is_active { d.name.clone() } else { format!("{} (ngừng)", d.name) };
                                                view! { <option class="bg-slate-900" value=id.clone() selected=move || dept.get() == id>{label}</option> }
                                            }).collect_view()}
                                            <option class="bg-slate-900" value="" selected=move || dept.get().is_empty()>"— Chưa phân bộ phận —"</option>
                                            <option class="bg-slate-900" value="__new__">"+ Thêm bộ phận mới…"</option>
                                        </select>
                                    }.into_any(),
                                    Err(_) => view! { <p class="text-xs text-rose-300">"Không tải được danh sách bộ phận."</p> }.into_any(),
                                })
                            }
                        }
                    </Transition>
                </label>
                {move || (dept.get() == "__new__").then(|| view! {
                    <div class="grid gap-3 rounded-xl border border-white/10 bg-white/[0.03] p-3 sm:grid-cols-2">
                        <TextField label="Tên bộ phận mới" value=new_dept_name />
                        <TextField label="Mã ngắn (VD KT)" value=new_dept_code />
                    </div>
                })}
                {move || (!dept.get().is_empty()).then(|| {
                    let can_head = role.get() != "VIEWER";
                    view! {
                        <label class="flex items-start gap-2 text-sm text-slate-200">
                            <input
                                type="checkbox"
                                class="mt-1 size-4 accent-cyan-400"
                                disabled=!can_head
                                prop:checked=move || is_head.get() && can_head
                                on:change=move |ev| is_head.set(event_target_checked(&ev))
                            />
                            <span>
                                "Là trưởng bộ phận "
                                <span class="text-xs text-slate-400">"(chỉ hiện khi đã chọn bộ phận; Người quản trị trở lên)"</span>
                                {(!can_head).then(|| view! { <span class="block text-xs text-amber-300">"Nâng vai trò lên Người quản trị trước khi đặt làm trưởng."</span> })}
                            </span>
                        </label>
                    }
                })}
                <p class="text-xs text-slate-500">
                    "Đổi vai trò sẽ đăng xuất người này khỏi mọi thiết bị để quyền mới có hiệu lực ngay."
                </p>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <div class="flex justify-end gap-2 pt-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu..." } else { "Lưu thay đổi" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}
