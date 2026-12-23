//! Cửa sổ "Sửa" tài khoản.

use leptos::prelude::*;
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use crate::api::settings::{update_account, AccountItem};
use crate::api::departments::{create_department, list_departments, set_account_department};
use crate::api::validate::check_full_name;
use super::chung::{
    dept_options, role_options, BODY_CLASS, CANCEL_CLASS, ERROR_CLASS, INPUT_CLASS, INPUT_RO_CLASS, LABEL_CLASS, NETWORK_ERROR,
    NEW_DEPT, NEW_DEPT_COLOR, SUBMIT_CLASS,
};

#[component]
pub(super) fn EditAccountModal(item: AccountItem, on_close: Callback<()>, on_saved: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let is_me = item.is_me;
    let user_id = item.id.clone();
    let username = item.username.clone();

    let full_name = RwSignal::new(item.full_name.clone());
    let role = RwSignal::new(item.role.clone());
    let error = RwSignal::new(None::<String>);

    // Bộ phận: "" = chưa phân, NEW_DEPT = tạo bộ phận mới ngay trong cửa sổ này
    let old_dept = item.department_id.clone();
    let old_head = item.is_head;
    let old_name = item.full_name.clone();
    let old_role = item.role.clone();
    let current_dept = item.department_id.clone();
    let dept = RwSignal::new(item.department_id.clone());
    let is_head = RwSignal::new(item.is_head);
    let new_dept_name = RwSignal::new(String::new());
    let new_dept_code = RwSignal::new(String::new());
    // Lưu thay đổi chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let snap = move || (full_name.get(), role.get(), dept.get(), is_head.get(), new_dept_name.get(), new_dept_code.get());
    let goc = untrack(snap);
    let doi = Memo::new(move |_| snap() != goc);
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
            if dept == NEW_DEPT {
                let r = create_department(new_name, new_code, String::new(), NEW_DEPT_COLOR.to_string()).await?;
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
        if dept.get() == NEW_DEPT && (new_dept_name.get().trim().is_empty() || new_dept_code.get().trim().is_empty()) {
            error.set(Some("Nhập tên và mã ngắn cho bộ phận mới.".to_string()));
            return;
        }
        let head = is_head.get() && !dept.get().is_empty();
        action.dispatch((full_name.get(), role.get(), dept.get(), head, new_dept_name.get(), new_dept_code.get()));
    };

    let options = role_options(role);

    view! {
        <Dialog title="Sửa tài khoản" on_close=on_close>
            <form class=BODY_CLASS on:submit=on_submit>
                <label class=LABEL_CLASS>
                    "Tên đăng nhập"
                    <input type="text" class=INPUT_RO_CLASS readonly prop:value=username />
                </label>
                <label class=LABEL_CLASS>
                    "Họ tên"
                    <input
                        type="text"
                        autocomplete="off"
                        class=INPUT_CLASS
                        prop:value=move || full_name.get()
                        on:input=move |ev| full_name.set(event_target_value(&ev))
                    />
                </label>
                <label class=LABEL_CLASS>
                    "Vai trò"
                    <select class=INPUT_CLASS disabled=is_me on:change=move |ev| role.set(event_target_value(&ev))>
                        {options}
                    </select>
                </label>
                <label class=LABEL_CLASS>
                    "Bộ phận"
                    <Transition fallback=|| view! {
                        <select disabled class=INPUT_CLASS><option>"…"</option></select>
                    }>
                        {
                            let current_dept = current_dept.clone();
                            move || {
                                let current_dept = current_dept.clone();
                                departments.get().map(move |r| match r {
                                    Ok(list) => view! {
                                        <select
                                            class=INPUT_CLASS
                                            prop:value=move || dept.get()
                                            on:change=move |ev| dept.set(event_target_value(&ev))
                                        >
                                            {dept_options(list, &current_dept, dept)}
                                        </select>
                                    }.into_any(),
                                    Err(_) => view! { <span class="text-[0.8125rem] text-ui-late-ink">"Không tải được danh sách bộ phận."</span> }.into_any(),
                                })
                            }
                        }
                    </Transition>
                </label>
                {move || (dept.get() == NEW_DEPT).then(|| view! {
                    <div class="grid gap-3 sm:grid-cols-2">
                        <label class=LABEL_CLASS>
                            "Tên bộ phận mới"
                            <input
                                type="text"
                                autocomplete="off"
                                class=INPUT_CLASS
                                prop:value=move || new_dept_name.get()
                                on:input=move |ev| new_dept_name.set(event_target_value(&ev))
                            />
                        </label>
                        <label class=LABEL_CLASS>
                            "Mã ngắn"
                            <input
                                type="text"
                                autocomplete="off"
                                class=INPUT_CLASS
                                prop:value=move || new_dept_code.get()
                                on:input=move |ev| new_dept_code.set(event_target_value(&ev))
                            />
                        </label>
                    </div>
                })}
                {move || (!dept.get().is_empty()).then(|| {
                    let can_head = role.get() != "VIEWER";
                    view! {
                        <label class="flex items-center gap-2 text-sm text-ui-ink" title=(!can_head).then_some("Chỉ Người quản trị trở lên")>
                            <input
                                type="checkbox"
                                class="size-[1.125rem] accent-ui-accent-2"
                                disabled=!can_head
                                prop:checked=move || is_head.get() && can_head
                                on:change=move |ev| is_head.set(event_target_checked(&ev))
                            />
                            "Trưởng bộ phận"
                        </label>
                    }
                })}
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=SUBMIT_CLASS disabled=move || pending.get() || !doi.get()>
                        {move || if pending.get() { "Đang lưu…" } else { "Lưu thay đổi" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
