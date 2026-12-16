use leptos::prelude::*;

use crate::browser::hard_navigate;
use crate::components::auth_shell::AuthShell;
use crate::components::settings::tai_khoan::doi_mat_khau::DoiMatKhauForm;
use crate::state::UserContext;

#[component]
pub fn ChangePasswordPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    // Đang bị buộc đổi (mật khẩu tạm) hay tự nguyện đổi?
    let forced = move || user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.must_change_password);

    view! {
        <AuthShell title="Đổi mật khẩu" subtitle="Mật khẩu mới cần ít nhất 10 ký tự, không chứa tên đăng nhập và không dùng mẫu dễ đoán.">
            <Suspense fallback=|| ()>
                {move || match forced() {
                    Some(true) => view! {
                        <p class="mb-4 rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-sm text-amber-200">
                            "Bạn đang dùng mật khẩu tạm. Hãy đặt mật khẩu mới để tiếp tục."
                        </p>
                    }
                    .into_any(),
                    Some(false) => view! {
                        <a href="/" class="mb-4 inline-block text-sm text-cyan-300 hover:text-cyan-200">
                            "← Quay lại"
                        </a>
                    }
                    .into_any(),
                    None => ().into_any(),
                }}
            </Suspense>

            <DoiMatKhauForm on_done=Callback::new(|_| hard_navigate("/")) />
        </AuthShell>
    }
}