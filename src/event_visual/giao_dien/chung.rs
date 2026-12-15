//! Hàm/hằng dùng chung giữa các thẻ Lịch tiệc (Lịch tháng, Khớp BEO, Lịch tuần, Chi tiết tiệc, Xem PDF).

/// Giữ lại các tham số nơi đi (`from`, `y`, `m`, `d`, `w`) khi sang trang xem BEO/layout: "?from=week&y=2026&w=50".
pub(super) fn carry_query(q: &leptos_router::params::ParamsMap) -> String {
    let mut parts = Vec::new();
    for k in ["from", "y", "m", "d", "w"] {
        if let Some(v) = q.get(k) {
            if v.chars().all(|c| c.is_ascii_alphanumeric()) && !v.is_empty() {
                parts.push(format!("{k}={v}"));
            }
        }
    }
    if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) }
}

pub(super) fn thousands(n: i64) -> String {
    crate::components::format::fmt_int(n)
}

/// Màu nhãn sảnh: Nora màu tím, còn lại (Felix và sảnh khác) màu xanh.
pub(super) fn hall_class(label: &str) -> &'static str {
    if label.to_uppercase().contains("NORA") {
        "lt-hall n"
    } else {
        "lt-hall"
    }
}

/// Dòng đỏ dưới tên sảnh khi BEO ghi sân khấu lệch.
pub(super) const SKEW_LINE: &str = "Sân khấu lệch, kiểm tra kỹ beo và layout.";
