//! Cửa sổ "Xoá" tài khoản.

use leptos::prelude::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::settings::{delete_account, AccountItem};
use super::chung::{CANCEL_CLASS, DANGER_CLASS, ERROR_CLASS, LABEL_CLASS, NETWORK_ERROR};

#[component]
pub(super) fn DeleteAccountModal(item: AccountItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let typed = RwSignal::new(String::new());
    let user_id = item.id.clone();
    let username = item.username.clone();
    let expected = item.username.clone();
    let open_repairs = item.open_repairs;

    let action = Action::new(move |confirm: &String| {
        let user_id = user_id.clone();
        let confirm = confirm.clone();
        async move { delete_account(user_id, confirm).await }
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
        <Modal title="Xóa tài khoản?" on_close=on_close>
            <p class="text-sm font-semibold text-rose-300">{format!("Xóa tài khoản {username}?")}</p>
            <p class="mt-2 text-sm leading-relaxed text-slate-300">
                "Người này sẽ không đăng nhập được nữa và biến mất khỏi danh sách. Lịch sử đã làm (bảo trì, sửa chữa, nhật ký) vẫn giữ và hiện tên kèm \"(đã xóa)\". Không hoàn tác. Tên đăng nhập có thể dùng lại cho tài khoản mới."
            </p>
            {(open_repairs > 0).then(|| view! {
                <p class="mt-3 rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-xs text-amber-200">
                    {format!("Người này đang nhận {open_repairs} yêu cầu sửa chữa chưa xong. Sau khi xóa, hãy vào Sửa chữa và bấm \"Trả lại\" để người khác nhận.")}
                </p>
            })}
            <label class="mt-4 block">
                <span class=LABEL_CLASS>"Gõ lại tên đăng nhập để xác nhận"</span>
                <input
                    type="text"
                    autocomplete="off"
                    class="h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 font-mono text-sm text-white focus:border-rose-300 focus:outline-none focus:ring-2 focus:ring-rose-300/30"
                    prop:value=move || typed.get()
                    on:input=move |ev| typed.set(event_target_value(&ev))
                />
            </label>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=DANGER_CLASS
                    disabled=move || pending.get() || typed.get().trim() != expected
                    on:click=move |_| { action.dispatch(typed.get()); }
                >
                    {move || if pending.get() { "Đang xóa..." } else { "Xóa tài khoản" }}
                </button>
            </div>
        </Modal>
    }
}
