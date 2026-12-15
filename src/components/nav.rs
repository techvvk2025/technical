use super::icons::IconKind;

/// A main menu entry (top row under the header).
pub struct Section {
    pub label: &'static str,
    pub href: &'static str,
    pub admin_only: bool,
    /// App sở hữu mục này (ẩn khi app tắt hoặc người dùng không có quyền). `None` = phần lõi.
    pub app: Option<&'static str>,
    /// Biểu tượng trên thanh menu dưới cùng (điện thoại).
    pub icon: IconKind,
}

/// Main menu. Edit labels here; do not change `href`.
pub const SECTIONS: [Section; 6] = [
    Section { label: "TRANG CHỦ", href: "/", admin_only: false, app: None, icon: IconKind::Home },
    Section { label: "BẢO TRÌ", href: "/bao-tri/tong-quan", admin_only: false, app: Some("maintenance"), icon: IconKind::Equipment },
    // Thẻ chính riêng (báo sửa thiết bị/cơ sở vật chất, xử lý, kết quả), trang riêng /sua-chua; tên hiển thị = hằng số SUACHUA_NAME.
    Section { label: crate::apps::SUACHUA_NAME, href: "/sua-chua", admin_only: false, app: Some("suachua"), icon: IconKind::Wrench },
    // LỊCH TIỆC thay cho hai mục LỊCH và BANQUET cũ: bên trong có hai thẻ Lịch Tháng (Google Sheet) và Lịch Tuần (mail BEO).
    Section { label: "LỊCH TIỆC", href: "/events", admin_only: false, app: Some("events"), icon: IconKind::CalendarMonth },
    Section { label: "HỒ SƠ", href: "/ho-so", admin_only: false, app: Some("hoso"), icon: IconKind::Folder },
    // Quản trị = Cài đặt (phần lõi, luôn có): người dùng, nhật ký, nguồn Google Sheet, quét mail, ứng dụng đều là các tab trong /settings.
    Section { label: "QUẢN TRỊ", href: "/settings", admin_only: true, app: None, icon: IconKind::Settings },
];

pub struct SubItem {
    pub label: &'static str,
    pub href: &'static str,
}

/// Vị trí mục QUẢN TRỊ trong `SECTIONS` (mục cuối).
pub const SETTINGS_SECTION: usize = 5;

/// Sub menu shown under BẢO TRÌ.
pub const MAINTENANCE_SUB: [SubItem; 6] = [
    SubItem { label: "Tổng quan", href: "/bao-tri/tong-quan" },
    SubItem { label: "Danh sách thiết bị", href: "/equipment" },
    SubItem { label: "Kế hoạch năm", href: "/maintenance/annual" },
    SubItem { label: "Lịch bảo trì tháng", href: "/maintenance/monthly" },
    SubItem { label: "Lịch sử bảo trì", href: "/maintenance/history" },
    SubItem { label: "Lịch sử sửa chữa", href: "/maintenance/repairs" },
];

/// Hàng menu con của QUẢN TRỊ (chỉ ADMIN) = các tab của trang Cài đặt. Tab được chọn theo `?tab=<khóa>` trên URL
/// nên đường dẫn mở thẳng được một tab, và menu trên máy tính lẫn thanh dưới điện thoại dùng chung danh sách này.
pub const SETTINGS_TABS: [SubItem; 8] = [
    SubItem { label: "Tài khoản của tôi", href: "/settings?tab=account" },
    SubItem { label: "Người dùng", href: "/settings?tab=users" },
    SubItem { label: "Bộ phận", href: "/settings?tab=departments" },
    SubItem { label: "Nhật ký thay đổi", href: "/settings?tab=audit" },
    SubItem { label: "Nhật ký tải dữ liệu", href: "/settings?tab=exports" },
    SubItem { label: "Nhật ký đăng nhập", href: "/settings?tab=logins" },
    SubItem { label: "Nguồn dữ liệu", href: "/settings?tab=sources" },
    SubItem { label: "Ứng dụng", href: "/settings?tab=apps" },
];

/// Tab mặc định khi URL không có `?tab=` hoặc khóa không hợp lệ.
pub const DEFAULT_SETTINGS_TAB: &str = "users";

/// Khóa tab hợp lệ (một trong `SETTINGS_TABS`), hoặc tab mặc định.
pub fn settings_tab_key(tab: Option<&str>) -> &'static str {
    SETTINGS_TABS
        .iter()
        .filter_map(|t| t.href.split_once("?tab=").map(|(_, k)| k))
        .find(|k| Some(*k) == tab)
        .unwrap_or(DEFAULT_SETTINGS_TAB)
}

/// Mục con có đang được chọn không. Mục dạng `/settings?tab=...` so cả khóa tab; mục thường chỉ so đường dẫn.
pub fn sub_item_active(path: &str, tab: Option<&str>, it: &SubItem) -> bool {
    match it.href.split_once("?tab=") {
        Some((base, key)) => is_active(path, base) && settings_tab_key(tab) == key,
        None => is_active(path, it.href),
    }
}

/// Index into `SECTIONS` of the area a path belongs to (None for /login etc.).
pub fn active_section(path: &str) -> Option<usize> {
    let p = path.trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    if p == "/" {
        return Some(0);
    }
    if is_active(p, "/events/admin") || is_active(p, "/settings") {
        return Some(SETTINGS_SECTION);
    }
    if is_active(p, "/ho-so") {
        return Some(4);
    }
    if is_active(p, "/events") {
        return Some(3);
    }
    // Trang cũ /maintenance/facility-repairs chuyển hướng sang /sua-chua
    if is_active(p, "/sua-chua") || is_active(p, "/maintenance/facility-repairs") {
        return Some(2);
    }
    if ["/bao-tri", "/dashboard", "/equipment", "/maintenance", "/import-export"]
        .iter()
        .any(|h| is_active(p, h))
    {
        return Some(1);
    }
    None
}

/// Sub menu entries for a section index (empty when the section has none).
pub fn sub_items(section: Option<usize>) -> &'static [SubItem] {
    match section {
        Some(1) => &MAINTENANCE_SUB,
        Some(SETTINGS_SECTION) => &SETTINGS_TABS,
        _ => &[],
    }
}

/// Mục nào đang được chọn: đúng đường dẫn, hoặc là trang con (ví dụ /equipment/ABC).
pub fn is_active(current: &str, href: &str) -> bool {
    current == href || current.starts_with(&format!("{href}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_section_by_path() {
        assert_eq!(active_section("/"), Some(0));
        for p in ["/bao-tri/tong-quan", "/dashboard", "/dashboard/", "/equipment", "/equipment/A01", "/maintenance/annual", "/import-export"] {
            assert_eq!(active_section(p), Some(1), "{p}");
        }
        for p in ["/sua-chua", "/sua-chua/", "/maintenance/facility-repairs"] {
            assert_eq!(active_section(p), Some(2), "{p}");
        }
        for p in ["/events", "/events/week", "/events/12", "/events/12/stage"] {
            assert_eq!(active_section(p), Some(3), "{p}");
        }
        for p in ["/ho-so", "/ho-so/8", "/ho-so/r12"] {
            assert_eq!(active_section(p), Some(4), "{p}");
        }
        assert_eq!(active_section("/events/admin"), Some(SETTINGS_SECTION));
        assert_eq!(active_section("/settings"), Some(SETTINGS_SECTION));
        for p in ["/login", "/change-password", "/xyz", "/overview"] {
            assert_eq!(active_section(p), None, "{p}");
        }
    }

    #[test]
    fn settings_tab_selection() {
        assert_eq!(settings_tab_key(None), "users");
        assert_eq!(settings_tab_key(Some("sources")), "sources");
        assert_eq!(settings_tab_key(Some("khong-co")), "users");
        let sources = SETTINGS_TABS.iter().find(|t| t.href.ends_with("tab=sources")).unwrap();
        assert!(sub_item_active("/settings", Some("sources"), sources));
        assert!(!sub_item_active("/settings", None, sources));
        assert!(sub_item_active("/settings", None, &SETTINGS_TABS[1]));
        assert!(!sub_item_active("/bao-tri/tong-quan", Some("sources"), sources));
        assert!(sub_item_active("/bao-tri/tong-quan", None, &MAINTENANCE_SUB[0]));
    }

    #[test]
    fn sub_menus() {
        assert_eq!(sub_items(Some(1)).len(), 6);
        let expected = [
            ("Tổng quan", "/bao-tri/tong-quan"),
            ("Danh sách thiết bị", "/equipment"),
            ("Kế hoạch năm", "/maintenance/annual"),
            ("Lịch bảo trì tháng", "/maintenance/monthly"),
            ("Lịch sử bảo trì", "/maintenance/history"),
            ("Lịch sử sửa chữa", "/maintenance/repairs"),
        ];
        for (s, (label, href)) in MAINTENANCE_SUB.iter().zip(expected) {
            assert_eq!((s.label, s.href), (label, href));
        }
        assert!(!MAINTENANCE_SUB.iter().any(|s| s.href == "/import-export"), "Nhập / Xuất đã bỏ khỏi menu");
        assert_eq!(SECTIONS[1].href, "/bao-tri/tong-quan");
        assert!(!MAINTENANCE_SUB.iter().any(|s| s.href.contains("facility")), "Sửa chữa đã thành thẻ chính");
        // QUẢN TRỊ: hàng menu con là các tab của /settings
        assert_eq!(SECTIONS[SETTINGS_SECTION].href, "/settings");
        assert_eq!(sub_items(Some(SETTINGS_SECTION)).len(), 8);
        for i in [Some(0), Some(2), Some(3), Some(4), None] {
            assert!(sub_items(i).is_empty());
        }
        assert_eq!(SECTIONS[2].label, "MAINTENANCE REQUIRED");
        assert_eq!(SECTIONS[2].href, "/sua-chua");
        assert_eq!(SECTIONS[3].label, "LỊCH TIỆC");
        assert_eq!(SECTIONS[4].href, "/ho-so");
        assert!(SECTIONS[SETTINGS_SECTION].admin_only);
        assert!(!SECTIONS[0].admin_only);
    }
}
