//! Cửa sổ hiện mật khẩu tạm sau khi tạo/đặt lại tài khoản. Chỉ hiện một lần; mật khẩu không được ghi log/console.

use leptos::prelude::*;
use crate::browser::{copy_text, select_text};
use crate::components::toast::Toasts;
use crate::components::ui::Dialog;
use super::chung::{ThePerson, BODY_CLASS, SUBMIT_CLASS};

#[component]
pub(super) fn CredentialModal(full_name: String, username: String, password: String, on_close: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let to_copy = password.clone();
    let on_copy = move |_| {
        copy_text(&to_copy, move |ok| {
            if ok {
                toasts.push(true, "Đã chép mật khẩu.");
            } else {
                // Clipboard not available: select the text so the user can copy it by hand
                select_text("#mk-tam");
                toasts.push(false, "Không chép được, hãy chép tay.");
            }
        });
    };
    view! {
        <Dialog title="Mật khẩu tạm" on_close=on_close narrow=true>
            <div class=BODY_CLASS>
                <ThePerson full_name=full_name username=username />
                <div class="flex items-center gap-2 rounded-[10px] border border-dashed border-ui-accent-2 bg-ui-accent-bg-soft p-3">
                    <span id="mk-tam" class="min-w-0 flex-1 select-all break-all text-center font-mono text-xl font-bold tracking-[0.08em] md:text-2xl md:tracking-[0.12em] text-ui-accent">
                        {password}
                    </span>
                    <button
                        type="button"
                        class="min-h-9 shrink-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft"
                        on:click=on_copy
                    >
                        "Sao chép"
                    </button>
                </div>
                <p class="m-0 rounded-lg bg-[#fff1d6] px-2.5 py-2 text-[13px] text-ui-warn-ink">
                    "Chỉ hiện một lần. Chép lại trước khi đóng."
                </p>
                <div class="flex justify-end pt-1">
                    <button type="button" data-main="" class=format!("{SUBMIT_CLASS} w-full md:w-auto") on:click=move |_| on_close.run(())>
                        "Tôi đã ghi lại"
                    </button>
                </div>
            </div>
        </Dialog>
    }
}
