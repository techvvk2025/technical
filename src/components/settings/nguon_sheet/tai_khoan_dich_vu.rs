//! Ô hiện email Service Account.

use leptos::prelude::*;

/// Khung hiện email Service Account để người dùng chia sẻ Google Sheet cho email này.
#[component]
pub(super) fn AccountBox(email: Option<String>) -> impl IntoView {
    match email {
        Some(email) => view! {
            <div class="mb-4 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
                <p class="text-xs text-slate-400">
                    "Muốn ứng dụng đọc được một file Google Sheet, hãy mở file đó, bấm Chia sẻ và thêm email này với quyền Người xem:"
                </p>
                <p class="mt-2 select-all break-all font-mono text-sm text-cyan-300">{email}</p>
                <p class="mt-2 text-xs text-slate-500">
                    "Ứng dụng chỉ đọc, không ghi ngược vào sheet. Khi thêm nguồn, dán ID hoặc nguyên đường link của file đều được."
                </p>
            </div>
        }
        .into_any(),
        None => view! {
            <div class="mb-4 rounded-2xl border border-amber-400/30 bg-amber-400/10 p-4 text-sm text-amber-200" role="alert">
                "Chưa đọc được khóa Service Account (biến GOOGLE_SA_KEY_JSON hoặc GOOGLE_SA_KEY_FILE). Phải cấu hình khóa thì mới kiểm tra kết nối được."
            </div>
        }
        .into_any(),
    }
}
