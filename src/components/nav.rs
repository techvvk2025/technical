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
/// Ứng dụng có mục "Tổng quan" thì luôn mở Tổng quan trước (người dùng chốt 24/12/2026).
pub const SECTIONS: [Section; 8] = [
    Section { label: "TRANG CHỦ", href: "/", admin_only: false, app: None, icon: IconKind::Home },
    Section { label: "BẢO TRÌ", href: "/bao-tri/tong-quan", admin_only: false, app: Some("maintenance"), icon: IconKind::Equipment },
    // Thẻ chính riêng (báo sửa thiết bị/cơ sở vật chất, xử lý, kết quả), trang riêng /sua-chua; tên hiển thị = hằng số SUACHUA_NAME.
    Section { label: crate::apps::SUACHUA_NAME, href: "/sua-chua/tong-quan", admin_only: false, app: Some("suachua"), icon: IconKind::Wrench },
    // LỊCH TIỆC thay cho hai mục LỊCH và BANQUET cũ: bên trong có hai thẻ Lịch Tháng (Google Sheet) và Lịch Tuần (mail BEO).
    Section { label: "LỊCH TIỆC", href: "/events/tong-quan", admin_only: false, app: Some("events"), icon: IconKind::CalendarMonth },
    Section { label: "HỒ SƠ", href: "/ho-so/tong-quan", admin_only: false, app: Some("hoso"), icon: IconKind::Folder },
    Section { label: "NĂNG LƯỢNG", href: "/nang-luong/tong-quan", admin_only: false, app: Some("nangluong"), icon: IconKind::Energy },
    // Không có thẻ ở Trang chủ, chỉ hiện trên máy tính (xem `CHI_MAY_TINH`)
    Section { label: "TOOL HỖ TRỢ", href: "/tool/chuyen-doi", admin_only: false, app: Some("tool"), icon: IconKind::Dashboard },
    // Cài đặt (phần lõi, luôn có). Mọi người thấy mục này; mục con theo vai trò (xem `sub_items_for`).
    Section { label: "CÀI ĐẶT", href: "/settings", admin_only: false, app: None, icon: IconKind::Settings },
];

/// Ứng dụng chỉ dùng trên máy tính: điện thoại không hiện trên menu.
pub const CHI_MAY_TINH: &str = "tool";

/// Khóa các ứng dụng có thẻ, theo thứ tự mặc định. Mỗi người đổi được thứ tự của mình (Tài khoản của tôi › Thứ tự thẻ).
pub const CARD_KEYS: [&str; 5] = ["maintenance", "suachua", "events", "hoso", "nangluong"];

/// Tên thẻ như trên Trang chủ và menu (tên trong `apps.rs` dài hơn: "Bảo trì thiết bị", "Hồ sơ kỹ thuật").
pub fn card_name(key: &'static str) -> &'static str {
    match key {
        "maintenance" => "Bảo trì",
        "hoso" => "Hồ sơ",
        _ => crate::apps::find(key).map(|a| a.name).unwrap_or(key),
    }
}

/// Thứ tự thẻ của một người: các khóa đã lưu còn dùng, rồi đến các khóa chưa có trong bản lưu (ứng dụng mới thêm).
pub fn card_order(saved: &[String]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::with_capacity(CARD_KEYS.len());
    for s in saved {
        if let Some(k) = CARD_KEYS.iter().find(|k| *k == s).filter(|k| !out.contains(k)) {
            out.push(k);
        }
    }
    out.extend(CARD_KEYS.iter().filter(|k| !saved.iter().any(|s| s == *k)));
    out
}

/// Xếp các mục chính (vị trí trong `SECTIONS`) theo thứ tự thẻ: TRANG CHỦ luôn đầu, CÀI ĐẶT luôn cuối.
pub fn order_sections(mut sections: Vec<usize>, saved: &[String]) -> Vec<usize> {
    let order = card_order(saved);
    sections.sort_by_key(|i| match SECTIONS[*i].app {
        Some(app) => 1 + order.iter().position(|k| *k == app).unwrap_or(order.len()),
        None if *i == SETTINGS_SECTION => usize::MAX,
        None => 0,
    });
    sections
}

pub struct SubItem {
    pub label: &'static str,
    pub href: &'static str,
}

/// Vị trí mục CÀI ĐẶT trong `SECTIONS` (mục cuối).
pub const SETTINGS_SECTION: usize = 7;

/// Sub menu shown under BẢO TRÌ.
pub const MAINTENANCE_SUB: [SubItem; 6] = [
    SubItem { label: "Tổng quan", href: "/bao-tri/tong-quan" },
    SubItem { label: "Danh sách thiết bị", href: "/equipment" },
    SubItem { label: "Kế hoạch năm", href: "/maintenance/annual" },
    SubItem { label: "Lịch bảo trì tháng", href: "/maintenance/monthly" },
    SubItem { label: "Lịch sử bảo trì", href: "/maintenance/history" },
    SubItem { label: "Lịch sử sửa chữa", href: "/maintenance/repairs" },
];

/// Sub menu shown under MAINTENANCE REQUIRED.
pub const SUACHUA_SUB: [SubItem; 2] = [
    SubItem { label: "Tổng quan", href: "/sua-chua/tong-quan" },
    SubItem { label: crate::apps::SUACHUA_NAME, href: "/sua-chua" },
];

/// Sub menu shown under LỊCH TIỆC.
pub const EVENTS_SUB: [SubItem; 4] = [
    SubItem { label: "Tổng quan", href: "/events/tong-quan" },
    SubItem { label: "Lịch tuần", href: "/events/week" },
    SubItem { label: "Lịch tháng", href: "/events" },
    SubItem { label: "CHECKS-CC-DC", href: "/events/checks-cc-dc" },
];

/// Sub menu shown under HỒ SƠ.
pub const HOSO_SUB: [SubItem; 3] = [
    SubItem { label: "Tổng quan", href: HOSO_OVERVIEW_HREF },
    SubItem { label: "Danh sách hồ sơ", href: "/ho-so" },
    SubItem { label: "Hướng dẫn vận hành", href: HOSO_GUIDE_HREF },
];

/// Sub menu shown under NĂNG LƯỢNG (thứ tự người dùng chốt 16/12/2026).
pub const NANGLUONG_SUB: [SubItem; 6] = [
    SubItem { label: "Tổng quan", href: "/nang-luong/tong-quan" },
    SubItem { label: "Điện", href: "/nang-luong/dien" },
    SubItem { label: "Nước thủy cục", href: "/nang-luong/nuoc-thuy-cuc" },
    SubItem { label: "Điện W Cafe", href: "/nang-luong/dien-w-cafe" },
    SubItem { label: "Nước thải", href: "/nang-luong/nuoc-thai" },
    SubItem { label: "Chỉ số điện tòa nhà", href: "/nang-luong/chi-so-dien-toa-nha" },
];

/// Sub menu shown under TOOL HỖ TRỢ (mỗi công cụ một mục).
pub const TOOL_SUB: [SubItem; 4] = [
    SubItem { label: "Chuyển đổi dữ liệu", href: "/tool/chuyen-doi" },
    SubItem { label: "Đổi ID thiết bị", href: "/tool/doi-ma" },
    SubItem { label: "Tạo mã QR code", href: "/tool/ma-qr" },
    SubItem { label: "Lịch sử mã đã tạo", href: "/tool/lich-su-ma-qr" },
];

/// Trang Hướng dẫn vận hành nằm dưới `/ho-so`: mục "Danh sách hồ sơ" không sáng khi đang ở trang này.
pub const HOSO_GUIDE_HREF: &str = "/ho-so/huong-dan";
/// Trang Tổng quan Hồ sơ, cũng nằm dưới `/ho-so`.
pub const HOSO_OVERVIEW_HREF: &str = "/ho-so/tong-quan";

/// Menu items that are only active on exactly their own path, because a sibling item lives below them
/// (`/events` = Lịch tháng must not light up on `/events/week`).
const EXACT_SUB_HREFS: [&str; 2] = ["/events", "/sua-chua"];

/// Hàng menu con của CÀI ĐẶT cho ADMIN = các tab của trang Cài đặt. Tab được chọn theo `?tab=<khóa>` trên URL
/// nên đường dẫn mở thẳng được một tab, và menu trên máy tính lẫn thanh dưới điện thoại dùng chung danh sách này.
pub const SETTINGS_TABS: [SubItem; 6] = [
    SubItem { label: "Tài khoản của tôi", href: "/settings?tab=account" },
    SubItem { label: "Người dùng", href: "/settings?tab=users" },
    SubItem { label: "Bộ phận", href: "/settings?tab=departments" },
    SubItem { label: "Nhật ký thay đổi", href: "/settings?tab=audit" },
    SubItem { label: "Nguồn dữ liệu", href: "/settings?tab=sources" },
    SubItem { label: "Cài đặt ứng dụng", href: "/settings?tab=apps" },
];

/// Menu con của CÀI ĐẶT cho người không phải ADMIN: chỉ "Tài khoản của tôi".
pub const MEMBER_SETTINGS_TABS: [SubItem; 1] = [SubItem { label: "Tài khoản của tôi", href: "/settings?tab=account" }];

/// Đường dẫn mục chính CÀI ĐẶT: ADMIN vào tab mặc định, người khác vào thẻ tài khoản.
pub fn settings_href(admin: bool) -> &'static str {
    if admin { "/settings" } else { "/settings?tab=account" }
}

/// Tab đang chọn sau khi áp quyền: người không phải ADMIN luôn ở tab `account`.
pub fn effective_tab(tab: Option<String>, admin: bool) -> Option<String> {
    if admin { tab } else { Some("account".to_string()) }
}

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

/// Mục con chỉ được coi là "trang hiện tại" (aria-current) khi đúng đường dẫn của nó (xem `EXACT_SUB_HREFS`).
pub fn sub_item_exact(it: &SubItem) -> bool {
    EXACT_SUB_HREFS.contains(&it.href) || it.href == "/ho-so"
}

/// Mục con có đang được chọn không. Mục dạng `/settings?tab=...` so cả khóa tab; mục thường chỉ so đường dẫn.
pub fn sub_item_active(path: &str, tab: Option<&str>, it: &SubItem) -> bool {
    match it.href.split_once("?tab=") {
        Some((base, key)) => path.trim_end_matches('/') == base && settings_tab_key(tab) == key,
        None if EXACT_SUB_HREFS.contains(&it.href) => path.trim_end_matches('/') == it.href,
        None if it.href == "/ho-so" => is_active(path, it.href) && !is_active(path, HOSO_GUIDE_HREF) && !is_active(path, HOSO_OVERVIEW_HREF),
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
    if is_active(p, "/nang-luong") {
        return Some(5);
    }
    if is_active(p, "/tool") {
        return Some(6);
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
        Some(2) => &SUACHUA_SUB,
        Some(3) => &EVENTS_SUB,
        Some(4) => &HOSO_SUB,
        Some(5) => &NANGLUONG_SUB,
        Some(6) => &TOOL_SUB,
        Some(SETTINGS_SECTION) => &SETTINGS_TABS,
        _ => &[],
    }
}

/// Như `sub_items` nhưng CÀI ĐẶT chọn danh sách theo vai trò.
pub fn sub_items_for(section: Option<usize>, admin: bool) -> &'static [SubItem] {
    match section {
        Some(SETTINGS_SECTION) if !admin => &MEMBER_SETTINGS_TABS,
        s => sub_items(s),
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
    fn card_order_keeps_saved_order_and_adds_missing() {
        let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(card_order(&[]), CARD_KEYS);
        assert_eq!(card_order(&v(&["events", "xyz", "events", "maintenance"])), ["events", "maintenance", "suachua", "hoso", "nangluong"]);
        assert_eq!(order_sections((0..8).collect(), &[]), [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(order_sections(vec![0, 1, 3, 5, 6, 7], &v(&["nangluong", "events"])), [0, 5, 3, 1, 6, 7]);
        let apps: Vec<_> = SECTIONS.iter().filter_map(|s| s.app).filter(|a| *a != CHI_MAY_TINH).collect();
        assert_eq!(apps, CARD_KEYS);
    }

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
        for p in ["/tool/chuyen-doi", "/tool/doi-ma", "/tool/ma-qr", "/tool/lich-su-ma-qr"] {
            assert_eq!(active_section(p), Some(6), "{p}");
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
        assert_eq!(settings_tab_key(Some("exports")), "users");
        assert_eq!(settings_tab_key(Some("logins")), "users");
        let sources = SETTINGS_TABS.iter().find(|t| t.href.ends_with("tab=sources")).unwrap();
        assert!(sub_item_active("/settings", Some("sources"), sources));
        assert!(!sub_item_active("/settings", None, sources));
        assert!(sub_item_active("/settings", None, &SETTINGS_TABS[1]));
        assert!(!sub_item_active("/bao-tri/tong-quan", Some("sources"), sources));
        assert!(SETTINGS_TABS.iter().all(|t| !sub_item_active("/settings/can-xu-ly", None, t)), "trang cài đặt ô Cần xử lý không tô mục con nào");
        assert_eq!(active_section("/settings/can-xu-ly"), Some(SETTINGS_SECTION));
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
        // CÀI ĐẶT: hàng menu con là các tab của /settings
        assert_eq!(SECTIONS[SETTINGS_SECTION].href, "/settings");
        let admin_tabs = [
            ("Tài khoản của tôi", "/settings?tab=account"),
            ("Người dùng", "/settings?tab=users"),
            ("Bộ phận", "/settings?tab=departments"),
            ("Nhật ký thay đổi", "/settings?tab=audit"),
            ("Nguồn dữ liệu", "/settings?tab=sources"),
            ("Cài đặt ứng dụng", "/settings?tab=apps"),
        ];
        assert_eq!(sub_items(Some(SETTINGS_SECTION)).len(), 6);
        for (s, (label, href)) in SETTINGS_TABS.iter().zip(admin_tabs) {
            assert_eq!((s.label, s.href), (label, href));
        }
        for i in [Some(0), None] {
            assert!(sub_items(i).is_empty());
        }
        let hs: Vec<_> = sub_items(Some(4)).iter().map(|s| (s.label, s.href)).collect();
        let sc: Vec<_> = sub_items(Some(2)).iter().map(|s| (s.label, s.href)).collect();
        assert_eq!(sc, [("Tổng quan", "/sua-chua/tong-quan"), ("MAINTENANCE REQUIRED", "/sua-chua")]);
        assert_eq!(hs, [("Tổng quan", "/ho-so/tong-quan"), ("Danh sách hồ sơ", "/ho-so"), ("Hướng dẫn vận hành", "/ho-so/huong-dan")]);
        let ev: Vec<_> = sub_items(Some(3)).iter().map(|s| (s.label, s.href)).collect();
        assert_eq!(ev, [("Tổng quan", "/events/tong-quan"), ("Lịch tuần", "/events/week"), ("Lịch tháng", "/events"), ("CHECKS-CC-DC", "/events/checks-cc-dc")]);
        assert_eq!(SECTIONS[2].label, "MAINTENANCE REQUIRED");
        assert_eq!(SECTIONS[2].href, "/sua-chua/tong-quan");
        // Có Tổng quan thì Tổng quan đứng đầu, menu và thẻ Trang chủ đều mở nó
        for (i, s) in SECTIONS.iter().enumerate() {
            if let Some(tq) = sub_items(Some(i)).iter().find(|t| t.label == "Tổng quan") {
                assert_eq!((s.href, sub_items(Some(i))[0].href), (tq.href, tq.href), "{}", s.label);
                assert_eq!(s.app.and_then(crate::apps::find).map(|a| a.href), Some(tq.href), "{}", s.label);
            }
        }
        assert_eq!(SECTIONS[3].label, "LỊCH TIỆC");
        assert_eq!(SECTIONS[4].href, "/ho-so/tong-quan");
        assert!(!SECTIONS[SETTINGS_SECTION].admin_only);
        assert!(!SECTIONS[0].admin_only);
    }

    #[test]
    fn hoso_sub_menu_lights_exactly_one_item() {
        let (list, guide) = (&HOSO_SUB[1], &HOSO_SUB[2]);
        assert!(sub_item_active("/ho-so/tong-quan", None, &HOSO_SUB[0]) && !sub_item_active("/ho-so/tong-quan", None, list));
        assert!(sub_item_active("/sua-chua/tong-quan", None, &SUACHUA_SUB[0]) && !sub_item_active("/sua-chua/tong-quan", None, &SUACHUA_SUB[1]));
        for p in ["/ho-so", "/ho-so/8", "/ho-so/r12/xem/ABCDEFGHIJ"] {
            assert!(sub_item_active(p, None, list) && !sub_item_active(p, None, guide), "{p}");
        }
        for p in ["/ho-so/huong-dan", "/ho-so/huong-dan/xem/ABCDEFGHIJ"] {
            assert!(!sub_item_active(p, None, list) && sub_item_active(p, None, guide), "{p}");
            assert_eq!(active_section(p), Some(4), "{p}");
        }
    }

    #[test]
    fn energy_sub_menu_lights_exactly_one_item() {
        assert_eq!(SECTIONS[5].label, "NĂNG LƯỢNG");
        for it in &NANGLUONG_SUB {
            assert_eq!(active_section(it.href), Some(5), "{}", it.href);
            assert_eq!(NANGLUONG_SUB.iter().filter(|s| sub_item_active(it.href, None, s)).count(), 1, "{}", it.href);
        }
    }

    #[test]
    fn events_sub_menu_lights_exactly_one_item() {
        let (week, month) = (&EVENTS_SUB[1], &EVENTS_SUB[2]);
        assert!(sub_item_exact(month) && !sub_item_exact(week));
        assert!(!sub_item_exact(&MAINTENANCE_SUB[0]));
        assert!(sub_item_active("/events/week", None, week));
        assert!(!sub_item_active("/events/week", None, month));
        assert!(sub_item_active("/events", None, month));
        assert!(sub_item_active("/events/", None, month));
        assert!(!sub_item_active("/events", None, week));
        for p in ["/events/12", "/events/12/stage", "/events/12/xem-beo"] {
            assert!(!sub_item_active(p, None, week), "{p}");
            assert!(!sub_item_active(p, None, month), "{p}");
        }
    }

    #[test]
    fn member_settings_menu() {
        let m = sub_items_for(Some(SETTINGS_SECTION), false);
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].label, m[0].href), ("Tài khoản của tôi", "/settings?tab=account"));
        assert_eq!(sub_items_for(Some(SETTINGS_SECTION), true).len(), 6);
        assert_eq!(sub_items_for(Some(1), false).len(), 6);
        assert_eq!(settings_href(false), "/settings?tab=account");
        assert_eq!(settings_href(true), "/settings");
        assert_eq!(effective_tab(Some("users".into()), false), Some("account".into()));
        assert_eq!(effective_tab(None, false), Some("account".into()));
        assert_eq!(effective_tab(Some("users".into()), true), Some("users".into()));
        assert!(sub_item_active("/settings", effective_tab(Some("users".into()), false).as_deref(), &MEMBER_SETTINGS_TABS[0]));
    }
}
