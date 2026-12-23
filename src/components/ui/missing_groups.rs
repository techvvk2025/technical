//! Phần 2 (D3 a, người dùng chọn 20/12/2026): trang ghép nhiều nhóm dữ liệu hiện phần tải được, kèm dòng
//! "Chưa tải được: <tên nhóm> · Thử lại" khi database của một nhóm không trả lời.

use leptos::prelude::*;

#[component]
pub fn MissingGroups(missing: Vec<String>) -> impl IntoView {
    (!missing.is_empty()).then(|| {
        view! {
            <div class="mb-2 flex flex-wrap items-center gap-2 rounded-[10px] bg-[#fdf3dc] px-3 py-2 text-[0.8125rem] text-ui-warn-ink" data-testid="chua-tai-duoc">
                <span>{format!("Chưa tải được: {}", missing.join(", "))}</span>
                <span>"·"</span>
                <button type="button" class="font-semibold underline" on:click=move |_| {
                    let _ = window().location().reload();
                }>"Thử lại"</button>
            </div>
        }
    })
}
