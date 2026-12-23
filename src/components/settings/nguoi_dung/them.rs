//! Cửa sổ "Thêm tài khoản": tạo tài khoản rồi (nếu chọn) xếp vào bộ phận, kể cả bộ phận tạo mới ngay trong cửa sổ.

use leptos::prelude::*;
use crate::api::departments::{create_department, list_departments, set_account_department};
use crate::api::settings::{create_account, AccountResult};
use crate::api::validate::{check_full_name, check_username};
use crate::components::toast::Toasts;
use crate::components::ui::{Dialog, DialogActions};
use super::chung::{
    dept_options, role_options, BODY_CLASS, CANCEL_CLASS, ERROR_CLASS, INPUT_CLASS, LABEL_CLASS, NETWORK_ERROR, NEW_DEPT,
    NEW_DEPT_COLOR, SUBMIT_CLASS,
};

type Input = (String, String, String, String, String, String);

/// Creates an account WITHOUT a password: the user sets it at first sign-in. `refresh` reloads the table.
/// The outcome (toast + reload) is reported from inside the action, so it still shows when the dialog was closed early.
#[component]
pub(super) fn CreateAccountModal(on_close: Callback<()>, refresh: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let username = RwSignal::new(String::new());
    let full_name = RwSignal::new(String::new());
    let role = RwSignal::new("VIEWER".to_string());
    let dept = RwSignal::new(String::new());
    let new_dept_name = RwSignal::new(String::new());
    let new_dept_code = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    // Read when the dialog is built (after a click), shown inside <Transition>.
    let departments = Resource::new(|| (), |_| list_departments());

    // 1) create the account, 2) (if a department was chosen) create the new department, 3) put the account in it.
    // Account first: a duplicate username must not leave an orphan department behind. A failure after step 1 is
    // returned next to the result so it is reported to the user.
    let action = Action::new(move |input: &Input| {
        let (username, full_name, role, dept, new_name, new_code) = input.clone();
        async move {
            let r = match create_account(username, full_name, role).await {
                Ok(r) => r,
                Err(e) => {
                    toasts.push(false, NETWORK_ERROR);
                    return Err::<(AccountResult, Option<String>), ServerFnError>(e);
                }
            };
            if !r.ok {
                toasts.push(false, r.message.clone());
                return Ok((r, None));
            }
            let dept_error = if dept.is_empty() { None } else {
                async {
                if r.user_id.is_empty() {
                    return Some("không lấy được mã tài khoản mới".to_string());
                }
                let mut dept_id = dept.clone();
                if dept == NEW_DEPT {
                    match create_department(new_name, new_code, String::new(), NEW_DEPT_COLOR.to_string()).await {
                        Ok(m) if m.ok => dept_id = m.code,
                        Ok(m) => return Some(m.message),
                        Err(_) => return Some(NETWORK_ERROR.to_string()),
                    }
                }
                match set_account_department(r.user_id.clone(), dept_id, false).await {
                    Ok(m) if m.ok => None,
                    Ok(m) => Some(m.message),
                    Err(_) => Some(NETWORK_ERROR.to_string()),
                }
                }
                .await
            };
            // Report here, not in an Effect: the dialog may already be closed (x pressed while creating)
            toasts.push(true, r.message.clone());
            if let Some(e) = &dept_error {
                toasts.push(false, format!("Đã tạo tài khoản nhưng chưa xếp được vào bộ phận: {e}"));
            }
            refresh.update(|n| *n += 1);
            Ok((r, dept_error))
        }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok((r, _))) if r.ok => on_close.run(()),
        Some(Ok((r, _))) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        let name = username.get().trim().to_lowercase();
        if let Err(m) = check_username(&name) {
            error.set(Some(m));
            return;
        }
        if let Err(m) = check_full_name(&full_name.get()) {
            error.set(Some(m));
            return;
        }
        if dept.get() == NEW_DEPT && (new_dept_name.get().trim().is_empty() || new_dept_code.get().trim().is_empty()) {
            error.set(Some("Nhập tên và mã ngắn cho bộ phận mới.".to_string()));
            return;
        }
        action.dispatch((name, full_name.get(), role.get(), dept.get(), new_dept_name.get(), new_dept_code.get()));
    };

    let options = role_options(role);

    view! {
        <Dialog title="Thêm tài khoản" on_close=on_close>
            <form class=BODY_CLASS on:submit=on_submit>
                <label class=LABEL_CLASS>
                    "Tên đăng nhập"
                    <input
                        type="text"
                        autocomplete="off"
                        class=INPUT_CLASS
                        prop:value=move || username.get()
                        on:input=move |ev| username.set(event_target_value(&ev))
                    />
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
                    <select class=INPUT_CLASS on:change=move |ev| role.set(event_target_value(&ev))>
                        {options}
                    </select>
                </label>
                <label class=LABEL_CLASS>
                    "Bộ phận"
                    <Transition fallback=|| view! {
                        <select disabled class=INPUT_CLASS><option>"— Chưa phân bộ phận —"</option></select>
                    }>
                        {move || {
                            departments.get().map(|r| match r {
                                Ok(list) => view! {
                                    <select
                                        class=INPUT_CLASS
                                        prop:value=move || dept.get()
                                        on:change=move |ev| dept.set(event_target_value(&ev))
                                    >
                                        {dept_options(list, "", dept)}
                                    </select>
                                }
                                .into_any(),
                                Err(_) => view! { <span class="text-[0.8125rem] text-ui-late-ink">"Không tải được danh sách bộ phận."</span> }.into_any(),
                            })
                        }}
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
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <DialogActions>
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang tạo…" } else { "Tạo tài khoản" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
