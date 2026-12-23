//! "Hướng dẫn cài đặt" của một nhóm nguồn: 6 bước + lưu ý riêng. Email để chia sẻ ghi ở dòng nguồn, không ghi ở đây.

use leptos::prelude::*;
use crate::nang_luong::cot::la_nang_luong;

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

pub(super) fn columns_for(kind: &str) -> Vec<(&'static str, bool)> {
    match kind {
        "equipment" => EQUIPMENT_COLUMNS.to_vec(),
        "maintenance_log" => MAINTENANCE_COLUMNS.to_vec(),
        "repair_log" => REPAIR_COLUMNS.to_vec(),
        k => crate::nang_luong::cot::cot_cua(k),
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
        k if la_nang_luong(k) => &[
            "Mỗi ngày một dòng. Ứng dụng lấy các cột tổng có sẵn trong Sheet, không tự tính lại.",
            "Ngày không hợp lệ thì dòng đó không được đồng bộ. Thiếu tổng thì vẫn đồng bộ, Tổng quan không tính ngày đó.",
            "Dòng đã xóa khỏi Sheet thì lần đồng bộ sau cũng xóa khỏi ứng dụng.",
        ],
        _ => &[
            "Lịch Banquet đọc theo vị trí cột, không theo tên tiêu đề: C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh.",
            "Dòng không có ngày hợp lệ (ví dụ dòng tiêu đề) được bỏ qua. Mỗi lần đồng bộ thay toàn bộ lịch Banquet bằng nội dung sheet.",
        ],
    }
}

/// Bước 2: (quyền cần cấp, đuôi giải thích). Lịch Banquet chỉ đọc nên cấp Người xem; các nhóm khác còn ghi lại vào sheet.
fn share_step(kind: &str) -> (&'static str, Option<&'static str>) {
    match kind {
        "banquet" => ("Người xem", None),
        k if la_nang_luong(k) => ("Người xem", Some(" (ứng dụng chỉ đọc)")),
        _ => ("Người chỉnh sửa", Some(" (ứng dụng đọc và ghi vào sheet)")),
    }
}

/// Hướng dẫn cài đặt một nhóm.
#[component]
pub(super) fn HuongDan(kind: &'static str) -> impl IntoView {
    let columns = columns_for(kind);
    let step1 = if columns.is_empty() {
        view! { <span>"Mở file Google Sheet lịch Banquet; các cột C đến G chứa ngày, giờ, sự kiện, số khách, sảnh (xem Lưu ý)."</span> }.into_any()
    } else {
        let join = |required: bool| {
            columns.iter().filter(|(_, r)| *r == required).map(|(h, _)| *h).collect::<Vec<_>>().join(" · ")
        };
        let optional = join(false);
        view! {
            <span>
                "Mỗi sheet có một hàng tiêu đề chứa các cột sau (tên không phân biệt hoa thường)."
                <span class="mt-1 block"><b class="text-white">"Bắt buộc: "</b>{join(true)}</span>
                {(!optional.is_empty()).then(|| view! { <span class="mt-1 block"><b class="text-white">"Không bắt buộc: "</b>{optional}</span> })}
            </span>
        }
        .into_any()
    };
    let (role, role_note) = share_step(kind);
    let share = view! {
        <span>
            "Mở sheet → Chia sẻ → thêm email ghi ở dòng nguồn (email của khóa mà ứng dụng đang dùng, đổi khóa ở tab Cài đặt thì email đổi theo), quyền "
            <b class="text-white">{role}</b>{role_note}"."
        </span>
    };
    let notes = notes_for(kind).iter().map(|n| view! { <li>{*n}</li> }).collect_view();
    view! {
        <div class="mb-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4 text-sm text-slate-300" data-testid="huong-dan">
            <ol class="list-decimal space-y-2 pl-5">
                <li><b class="text-white">"Chuẩn bị sheet. "</b>{step1}</li>
                <li><b class="text-white">"Chia sẻ sheet cho tài khoản dịch vụ. "</b>{share}</li>
                <li><b class="text-white">"Thêm nguồn. "</b>"Bấm \"+ Thêm nguồn\" ở nhóm này, dán ID hoặc nguyên đường link của file, ghi tên tab (hoặc A:Z) và số hàng tiêu đề."</li>
                <li><b class="text-white">"Kiểm tra. "</b>"Bấm \"Kiểm tra kết nối\" để chắc ứng dụng đọc được sheet và thấy đủ cột."</li>
                <li><b class="text-white">"Đồng bộ lần đầu. "</b>"Bấm \"Kiểm tra dữ liệu\" để app đọc Sheet và so với dữ liệu đang có; Sheet có dữ liệu mới thì nút \"Đồng bộ app\" sáng. Bấm \"Đồng bộ app\", xem trước dữ liệu rồi xác nhận để lưu vào ứng dụng."</li>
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
            assert_eq!(columns_for(name), expected_headers(kind), "kind {name}");
        }
    }
}

#[cfg(test)]
mod share_tests {
    use super::*;

    #[test]
    fn share_step_text() {
        assert_eq!(share_step("banquet"), ("Người xem", None));
        assert_eq!(share_step("energy_dien"), ("Người xem", Some(" (ứng dụng chỉ đọc)")));
        for kind in ["equipment", "maintenance_log", "repair_log"] {
            assert_eq!(share_step(kind), ("Người chỉnh sửa", Some(" (ứng dụng đọc và ghi vào sheet)")), "{kind}");
        }
    }
}
