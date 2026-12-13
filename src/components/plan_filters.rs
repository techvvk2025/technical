//! Bộ lọc dùng chung cho Kế hoạch năm và Lịch tháng: chọn Tháng, Nhóm thiết bị, "Xóa bộ lọc"
//! và 4 nút trạng thái kèm số lượt. Mọi lựa chọn có tác dụng ngay (không có ô tìm kiếm, không cần bấm "Xem kết quả").

use leptos::prelude::*;

use super::form::FilterSelect;
use crate::api::plan::{StatusCounts, STATUS_ALL, STATUS_DONE, STATUS_OVERDUE, STATUS_PLANNED};

const SELECT_CLASS: &str = "h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-slate-100 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

/// (mã lọc gửi lên server, nhãn). Thứ tự hiện trên màn hình.
const PILLS: [(&str, &str); 4] = [
    (STATUS_ALL, "Tất cả"),
    (STATUS_PLANNED, "Đã lên kế hoạch"),
    (STATUS_OVERDUE, "Quá hạn"),
    (STATUS_DONE, "Hoàn thành"),
];

fn count_of(c: &StatusCounts, code: &str) -> i64 {
    match code {
        STATUS_PLANNED => c.planned,
        STATUS_OVERDUE => c.overdue,
        STATUS_DONE => c.done,
        _ => c.all,
    }
}

#[component]
pub fn PlanFilterBar(
    groups: Signal<Vec<String>>,
    /// Tháng đang chọn (1..=12; 0 = cả năm).
    month: Signal<i32>,
    /// Nhãn của giá trị 0; `None` = không có lựa chọn "cả năm" (Lịch tháng luôn có một tháng).
    month_all_label: Option<&'static str>,
    group: Signal<String>,
    status: Signal<String>,
    /// Số lượt theo trạng thái; `None` khi đang tải.
    counts: Signal<Option<StatusCounts>>,
    on_month: Callback<i32>,
    on_group: Callback<String>,
    on_status: Callback<String>,
    on_clear: Callback<()>,
) -> impl IntoView {
    // Hàm tạo mới mỗi lần gọi (không `.clone()` danh sách view): ở chế độ erase_components của cargo-leptos,
    // `AnyView` không có `Clone` nên `Vec<View<..>>` cũng không clone được.
    let month_options = || {
        (1..=12)
            .map(|m| view! { <option class="bg-slate-900" value=m.to_string()>{format!("Tháng {m}")}</option> })
            .collect_view()
    };

    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                <label class="block">
                    <span class="mb-1 block text-[11px] font-medium uppercase tracking-wide text-slate-400">"Tháng"</span>
                    // `month` có thể phụ thuộc Resource (tháng hiện tại của server): bọc Suspense để hydrate khớp
                    <Suspense fallback=move || view! { <select disabled class=SELECT_CLASS><option>"…"</option></select> }>
                        <select
                            class=SELECT_CLASS
                            prop:value=move || month.get().to_string()
                            on:change=move |ev| on_month.run(event_target_value(&ev).parse().unwrap_or(0))
                        >
                            {month_all_label.map(|l| view! { <option class="bg-slate-900" value="0">{l}</option> })}
                            {month_options()}
                        </select>
                    </Suspense>
                </label>
                <FilterSelect
                    label="Nhóm thiết bị"
                    all_label="Tất cả nhóm"
                    value=group
                    options=groups
                    on_change=on_group
                />
                <div class="flex items-end">
                    <button
                        type="button"
                        class="h-10 w-full rounded-xl border border-white/15 text-sm font-medium text-slate-200 transition hover:bg-white/10"
                        on:click=move |_| on_clear.run(())
                    >
                        "Xóa bộ lọc"
                    </button>
                </div>
            </div>
            // `counts` đọc Resource: phải nằm trong Transition (giữ số cũ khi đang tải số mới)
            <Transition fallback=move || view! { <Pills status=status counts=None on_status=on_status /> }>
                {move || view! { <Pills status=status counts=counts.get() on_status=on_status /> }}
            </Transition>
        </div>
    }
}

/// Hàng 4 nút trạng thái; `counts` = None thì chỉ hiện nhãn.
#[component]
fn Pills(status: Signal<String>, counts: Option<StatusCounts>, on_status: Callback<String>) -> impl IntoView {
    view! {
        <div class="mt-4 flex flex-wrap gap-2" role="group" aria-label="Lọc theo trạng thái">
            {PILLS
                .iter()
                .map(|&(code, label)| {
                    let active = move || status.get() == code;
                    let text = match &counts {
                        Some(c) => format!("{label} ({})", super::format::fmt_int(count_of(c, code))),
                        None => label.to_string(),
                    };
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || active().to_string()
                            class=move || {
                                if active() {
                                    "rounded-full border border-white bg-white px-4 py-1.5 text-sm font-semibold text-slate-900"
                                } else {
                                    "rounded-full border border-white/15 px-4 py-1.5 text-sm text-slate-300 transition hover:bg-white/10"
                                }
                            }
                            on:click=move |_| on_status.run(code.to_string())
                        >
                            {text}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}
