//! "Hướng dẫn cài đặt" của một nhóm nguồn: 6 bước + lưu ý riêng, kèm email tài khoản dịch vụ và nút Chép.

use leptos::prelude::*;

/// Cột tiêu đề cho từng loại: (tên tiêu đề, bắt buộc). Khớp `server::sheet_sync::parse` (test bên dưới so sánh).
/// Viết lại ở đây vì WASM không dùng được module `server`.
pub(super) const EQUIPMENT_COLUMNS: &[(&str, bool)] = &[
    ("ID THIẾT BỊ", true),
    ("NHÓM THIẾT BỊ", true),
    ("LOẠI", false),
    ("MÃ THIẾT BỊ", false),
    ("TÊN THIẾT BỊ", true),
    ("VỊ TRÍ", false),
    ("MODEL", false),
    ("TẦN SUẤT BẢO TRÌ", false),
];

pub(super) const MAINTENANCE_COLUMNS: &[(&str, bool)] = &[
    ("NGÀY BẢO TRÌ", true),
    ("ID THIẾT BỊ", true),
    ("NHÓM THIẾT BỊ", false),
    ("LOẠI", false),
    ("TÊN THIẾT BỊ", false),
    ("VỊ TRÍ", false),
    ("HÌNH THỨC", false),
    ("NỘI DUNG BẢO TRÌ", false),
    ("HÌNH ẢNH", false),
    ("NGƯỜI THỰC HIỆN", false),
    ("NGƯỜI HỖ TRỢ", false),
    ("GHI CHÚ", false),
];

pub(super) const REPAIR_COLUMNS: &[(&str, bool)] = &[
    ("NGÀY GHI NHẬN", true),
    ("NGÀY BẮT ĐẦU SỬA CHỮA", false),
    ("NGÀY HOÀN THÀNH SỬA CHỮA", false),
    ("ID THIẾT BỊ", true),
    ("TÊN THIẾT BỊ", true),
    ("VỊ TRÍ", false),
    ("TÌNH TRẠNG/ MÃ LỖI", true),
    ("NGUYÊN NHÂN", false),
    ("PHƯƠNG ÁN SỬA CHỮA", false),
    ("TÌNH TRẠNG SAU SỬA CHỮA", false),
    ("NGƯỜI NHẬP", false),
    ("NGƯỜI HỖ TRỢ", false),
    ("GHI CHÚ", false),
];

pub(super) fn columns_for(kind: &str) -> &'static [(&'static str, bool)] {
    match kind {
        "equipment" => EQUIPMENT_COLUMNS,
        "maintenance_log" => MAINTENANCE_COLUMNS,
        "repair_log" => REPAIR_COLUMNS,
        _ => &[],
    }
}

/// Các dòng "Lưu ý" riêng của từng nhóm.
fn notes_for(kind: &str) -> &'static [&'static str] {
    match kind {
        "equipment" => &[
            "Mỗi lần đồng bộ cập nhật theo cột ID THIẾT BỊ: thiết bị có ID mới được thêm, ID đã có được cập nhật.",
            "Tần suất bảo trì ghi dạng \"6 tháng\", \"1 năm\" hoặc \"Không áp dụng\".",
        ],
        "maintenance_log" => &[
            "Dòng có ID THIẾT BỊ chưa có trong danh sách thiết bị sẽ bị bỏ qua, nên đồng bộ Danh sách thiết bị trước.",
            "Cột HÌNH ẢNH nhận đường link ảnh; mỗi dòng một lần bảo trì.",
        ],
        "repair_log" => &[
            "Dòng có ID THIẾT BỊ chưa có trong danh sách thiết bị sẽ bị bỏ qua, nên đồng bộ Danh sách thiết bị trước.",
            "Ngày ghi nhận là ngày phát hiện hỏng; ngày bắt đầu và ngày hoàn thành có thể để trống khi chưa sửa xong.",
        ],
        _ => &[
            "Lịch Banquet đọc theo vị trí cột, không theo tên tiêu đề: C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh.",
            "Dòng không có ngày hợp lệ (ví dụ dòng tiêu đề) được bỏ qua. Mỗi lần đồng bộ thay toàn bộ lịch Banquet bằng nội dung sheet.",
        ],
    }
}

/// Chép chữ vào bộ nhớ tạm của trình duyệt. Chỉ chạy ở trình duyệt (sự kiện bấm).
#[cfg(feature = "hydrate")]
fn copy_to_clipboard(text: &str) {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::js_sys::{Function, Reflect};
    let Some(window) = web_sys::window() else { return };
    let get = |obj: &JsValue, key: &str| Reflect::get(obj, &JsValue::from_str(key)).ok();
    let Some(navigator) = get(window.as_ref(), "navigator") else { return };
    let Some(clipboard) = get(&navigator, "clipboard") else { return };
    if clipboard.is_undefined() || clipboard.is_null() {
        return;
    }
    if let Some(f) = get(&clipboard, "writeText").and_then(|f| f.dyn_into::<Function>().ok()) {
        let _ = f.call1(&clipboard, &JsValue::from_str(text));
    }
}

#[cfg(not(feature = "hydrate"))]
fn copy_to_clipboard(_text: &str) {}

#[component]
fn EmailChep(email: String) -> impl IntoView {
    let copied = RwSignal::new(false);
    let text = email.clone();
    view! {
        <span class="mt-1 flex flex-wrap items-center gap-2">
            <span class="select-all break-all font-mono text-sm text-cyan-300" data-testid="sa-email">{email}</span>
            <button
                type="button"
                class="h-8 rounded-lg border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white"
                on:click=move |_| {
                    copy_to_clipboard(&text);
                    copied.set(true);
                }
            >
                {move || if copied.get() { "Đã chép" } else { "Chép" }}
            </button>
        </span>
    }
}

/// Hướng dẫn cài đặt một nhóm. `email` = email tài khoản dịch vụ (`None` = máy chủ chưa cấu hình khóa).
#[component]
pub(super) fn HuongDan(kind: &'static str, email: Option<String>) -> impl IntoView {
    let columns = columns_for(kind);
    let step1 = if columns.is_empty() {
        view! { <span>"Mở file Google Sheet lịch Banquet; các cột C đến G chứa ngày, giờ, sự kiện, số khách, sảnh (xem Lưu ý)."</span> }.into_any()
    } else {
        let join = |required: bool| {
            columns.iter().filter(|(_, r)| *r == required).map(|(h, _)| *h).collect::<Vec<_>>().join(" · ")
        };
        view! {
            <span>
                "Mỗi sheet có một hàng tiêu đề chứa các cột sau (tên không phân biệt hoa thường)."
                <span class="mt-1 block"><b class="text-white">"Bắt buộc: "</b>{join(true)}</span>
                <span class="mt-1 block"><b class="text-white">"Không bắt buộc: "</b>{join(false)}</span>
            </span>
        }
        .into_any()
    };
    let share = match email {
        Some(email) => view! {
            <span>
                "Mở file, bấm Chia sẻ, thêm email tài khoản dịch vụ dưới đây với quyền "<b class="text-white">"Người chỉnh sửa"</b>":"
                <EmailChep email=email />
            </span>
        }
        .into_any(),
        None => view! {
            <span class="text-amber-300" role="alert">
                "Chưa đọc được khóa tài khoản dịch vụ (biến GOOGLE_SA_KEY_JSON hoặc GOOGLE_SA_KEY_FILE) nên chưa có email để chia sẻ."
            </span>
        }
        .into_any(),
    };
    let notes = notes_for(kind).iter().map(|n| view! { <li>{*n}</li> }).collect_view();
    view! {
        <div class="mb-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4 text-sm text-slate-300" data-testid="huong-dan">
            <ol class="list-decimal space-y-2 pl-5">
                <li><b class="text-white">"Chuẩn bị sheet. "</b>{step1}</li>
                <li><b class="text-white">"Chia sẻ sheet. "</b>{share}</li>
                <li><b class="text-white">"Thêm nguồn. "</b>"Bấm \"+ Thêm nguồn\" ở nhóm này, dán ID hoặc nguyên đường link của file, ghi tên tab (hoặc A:Z) và số hàng tiêu đề."</li>
                <li><b class="text-white">"Kiểm tra. "</b>"Bấm \"Kiểm tra kết nối\" để chắc ứng dụng đọc được sheet và thấy đủ cột."</li>
                <li><b class="text-white">"Đồng bộ lần đầu. "</b>"Bấm \"Đồng bộ\", xem trước dữ liệu rồi xác nhận để lưu vào ứng dụng."</li>
                <li><b class="text-white">"Tự đồng bộ. "</b>"Chọn chu kỳ ở cột Tự đồng bộ nếu muốn ứng dụng tự cập nhật; để Tắt thì chỉ đồng bộ khi bấm."</li>
            </ol>
            <p class="mt-3 text-xs font-semibold uppercase tracking-wide text-slate-400">"Lưu ý"</p>
            <ul class="mt-1 list-disc space-y-1 pl-5 text-xs text-slate-400">{notes}</ul>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::server::sheet_sync::parse::{expected_headers, Kind};

    #[test]
    fn columns_match_parser() {
        for (name, kind) in [("equipment", Kind::Equipment), ("maintenance_log", Kind::MaintenanceLog), ("repair_log", Kind::RepairLog)] {
            assert_eq!(columns_for(name), expected_headers(kind).as_slice(), "kind {name}");
        }
    }
}
