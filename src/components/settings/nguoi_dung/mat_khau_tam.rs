//! Cửa sổ hiện mật khẩu tạm sau khi tạo/đặt lại tài khoản.

use leptos::prelude::*;
use crate::components::modal::Modal;
use super::chung::SUBMIT_CLASS;

/// Hộp thoại hiện mật khẩu tạm. Chỉ hiện một lần: đóng lại là không xem được nữa.
#[component]
pub(super) fn CredentialModal(username: String, password: String, on_close: Callback<()>) -> impl IntoView {
    view! {
        <Modal title="Mật khẩu tạm" on_close=on_close>
            <p class="text-sm text-slate-300">
                "Gửi mật khẩu này cho " <span class="font-mono text-white">{username}</span>
                ". Họ sẽ phải đổi mật khẩu ở lần đăng nhập đầu tiên."
            </p>
            <p class="mt-4 select-all rounded-xl border border-white/10 bg-slate-950/60 px-4 py-3 text-center font-mono text-xl tracking-wider text-cyan-300">
                {password}
            </p>
            <p class="mt-3 rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-xs text-amber-200">
                "Mật khẩu này chỉ hiện một lần và không được lưu ở đâu cả. Hãy chép lại trước khi đóng. Nếu mất, hãy đặt lại mật khẩu."
            </p>
            <div class="mt-6 flex justify-end">
                <button type="button" class=SUBMIT_CLASS on:click=move |_| on_close.run(())>
                    "Tôi đã ghi lại"
                </button>
            </div>
        </Modal>
    }
}
