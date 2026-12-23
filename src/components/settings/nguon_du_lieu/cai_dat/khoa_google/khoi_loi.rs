//! Detail block under a failing key (mockup `_Loi`): when it started, the real Google error, the apps affected, the fix.

use leptos::prelude::*;

use crate::api::google_keys::GoogleKeyItem;
use super::super::chung::app_labels;

// `minmax(0,1fr)` in the one-column phone layout too: a long Google error wraps instead of widening the grid
const ROW: &str = "grid grid-cols-[minmax(0,1fr)] gap-0.5 py-1 md:grid-cols-[9.375rem_minmax(0,1fr)] md:gap-3";
const ROW_LABEL: &str = "text-[0.6875rem] font-semibold text-ui-muted md:text-xs md:font-normal";

fn step(n: u8, bold: &'static str, rest: &'static str) -> impl IntoView {
    view! {
        <li class="flex items-start gap-2">
            <span class="inline-flex size-5 flex-none items-center justify-center rounded-full bg-ui-accent-2 text-[0.6875rem] font-bold text-ui-surface">{n}</span>
            <span><b>{bold}</b>{rest}</span>
        </li>
    }
}

#[component]
pub(super) fn KhoiLoi(
    item: GoogleKeyItem,
    /// Phone card: no own frame (the card draws the tinted strip).
    #[prop(optional)]
    flat: bool,
) -> impl IntoView {
    let since = match (item.error_since.is_empty(), item.fail_count) {
        (true, 0) => String::new(),
        (true, n) => format!("{n} lần đồng bộ thất bại"),
        (false, 0) => format!("Từ {}", item.error_since),
        (false, n) => format!("Từ {} · {n} lần đồng bộ thất bại", item.error_since),
    };
    let labels = app_labels(&item.apps);
    let affected = if labels.is_empty() {
        "Chưa có ứng dụng nào dùng khóa này.".to_string()
    } else {
        format!("{}. Dữ liệu đã có vẫn xem được.", labels.join(" · "))
    };
    view! {
        <div class=if flat { "" } else { "rounded-[10px] border border-[#f2c9bb] bg-[#fff8f5] px-3 py-2.5" } data-testid="khoi-loi">
            <p class="m-0 mb-1.5 text-[0.8125rem] font-bold text-ui-late-ink">
                {format!("✖ Google từ chối \"{}\" — các ứng dụng dùng khóa này không đọc, ghi được", item.name)}
            </p>
            <div class="text-[0.8125rem]">
                {(!since.is_empty()).then(|| view! {
                    <div class=ROW><span class=ROW_LABEL>"Lần xảy ra"</span><span>{since.clone()}</span></div>
                })}
                <div class=ROW>
                    <span class=ROW_LABEL>"Nội dung lỗi"</span>
                    <span class="min-w-0">
                        <span class="break-all rounded-md border border-dashed border-[#c9c6be] bg-ui-surface px-1.5 py-0.5 font-mono text-xs" data-testid="loi-noi-dung">
                            {item.last_error.clone()}
                        </span>
                    </span>
                </div>
                <div class=ROW><span class=ROW_LABEL>"Ứng dụng bị ảnh hưởng"</span><span>{affected}</span></div>
                <div class=ROW>
                    <span class=ROW_LABEL>"Cách sửa"</span>
                    <div>
                        <ol class="m-0 flex list-none flex-col gap-2 p-0 md:gap-1">
                            {step(1, "Tạo khóa mới", " — Google Cloud Console → IAM và quản trị → Tài khoản dịch vụ → chọn tài khoản → Khóa → Thêm khóa → JSON.")}
                            {step(2, "Bấm Thay khóa", " — tải file .json mới hoặc dán nội dung.")}
                            {step(3, "Bật API nếu cần", " — API và dịch vụ → bật Google Sheets API và Google Drive API.")}
                        </ol>
                        <p class="m-0 mt-1.5 text-xs text-ui-muted">
                            "Nếu dùng tài khoản dịch vụ mới (email mới) thì phải chia sẻ lại sheet và thư mục Drive cho email mới."
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
