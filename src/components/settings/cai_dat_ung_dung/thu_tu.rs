//! Display table of the "Cài đặt ứng dụng" tab: order, shown names and level (page / sub-form) of every feature key,
//! hidden rows, and the five app tabs. Pure data and functions (no Leptos) so they are unit tested.
//! A feature key that exists in the data but not in `ORDER` is appended at the end of its app (page level, server
//! name), so keys added later by other tasks are never lost; add them here to place them.

use crate::api::apps::FeatureAdminItem;
use crate::api::departments::DepartmentItem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: &'static str,
    pub label: &'static str,
    /// true = sub-form shown indented under the page above it.
    pub sub: bool,
}

const fn page(key: &'static str, label: &'static str) -> Row {
    Row { key, label, sub: false }
}
const fn sub(key: &'static str, label: &'static str) -> Row {
    Row { key, label, sub: true }
}

pub const ORDER: &[(&str, &[Row])] = &[
    (
        "maintenance",
        &[
            page("maintenance.overview", "Tổng quan"),
            page("maintenance.equipment_view", "Danh sách thiết bị"),
            sub("maintenance.equipment_add", "Thêm thiết bị"),
            sub("maintenance.equipment_detail", "Chi tiết thiết bị"),
            sub("maintenance.equipment_update", "Sửa thiết bị"),
            sub("maintenance.equipment_hide", "Ẩn thiết bị"),
            page("maintenance.annual_view", "Kế hoạch năm"),
            page("maintenance.monthly_view", "Lịch bảo trì tháng"),
            page("maintenance.history_view", "Lịch sử bảo trì"),
            sub("maintenance.history_add", "Thêm lần bảo trì"),
            sub("maintenance.history_delete", "Xóa lần bảo trì"),
            page("maintenance.repairs", "Lịch sử sửa chữa"),
            sub("maintenance.repair_add", "Sửa chữa thiết bị"),
            sub("maintenance.repair_delete", "Xóa lần sửa chữa"),
            page("maintenance.export", "Xuất file (CSV/Excel)"),
            page("maintenance.sheet_sync", "Đồng bộ Google Sheet"),
        ],
    ),
    (
        "suachua",
        &[
            page("suachua.overview", "Tổng quan"),
            page("suachua.view", "MAINTENANCE REQUIRED"),
            sub("suachua.report", "Tạo yêu cầu sửa chữa"),
            sub("suachua.detail", "Chi tiết yêu cầu sửa chữa"),
            sub("suachua.claim", "Nhận sửa"),
            sub("suachua.result_done", "Kết quả: Hoạt động bình thường"),
            sub("suachua.result_monitoring", "Kết quả: Đang theo dõi"),
            sub("suachua.result_vendor", "Kết quả: Chờ nhà thầu phản hồi"),
            sub("suachua.result_parts", "Kết quả: Thiếu vật tư"),
            sub("suachua.result_need_info", "Kết quả: Cần bổ sung thông tin"),
            sub("suachua.result_not_done", "Kết quả: Không nhận phiếu này"),
            sub("suachua.result_scrap", "Kết quả: Đề xuất hủy"),
            sub("suachua.approve", "Duyệt hủy thiết bị"),
            page("suachua.export", "Xuất file (CSV/Excel)"),
        ],
    ),
    (
        "events",
        &[
            page("events.overview", "Tổng quan"),
            page("events.week", "Lịch tuần"),
            page("events.month", "Lịch tháng"),
            sub("events.detail", "Chi tiết tiệc"),
            sub("events.beo", "Xem phiếu BEO / layout"),
            sub("events.beo_download", "Tải phiếu BEO / layout"),
            sub("events.stage", "Mô phỏng sân khấu"),
            sub("events.match", "Khớp BEO"),
            sub("events.match_pick", "Chọn phiếu BEO"),
            page("events.ccdc", "CHECKS-CC-DC"),
            sub("events.ccdc_edit", "Nhập thông số tiêu chuẩn"),
            page("events.export", "Xuất file (CSV/Excel)"),
        ],
    ),
    (
        "hoso",
        &[
            page("hoso.overview", "Tổng quan"),
            page("hoso.view", "Danh sách hồ sơ"),
            sub("hoso.detail", "Chi tiết hồ sơ"),
            sub("hoso.add", "Thêm file / hồ sơ: Gia hạn"),
            sub("hoso.add_new", "Thêm file / hồ sơ: Hạng mục mới"),
            page("hoso.guide", "Hướng dẫn vận hành"),
            sub("hoso.guide_add", "Thêm hướng dẫn"),
            page("hoso.export", "Xuất file (CSV/Excel)"),
        ],
    ),
    (
        "nangluong",
        &[
            page("nangluong.overview", "Tổng quan"),
            page("nangluong.dien", "Điện"),
            page("nangluong.nuoc_cap", "Nước thủy cục"),
            page("nangluong.w_cafe", "Điện W Cafe"),
            page("nangluong.nuoc_thai", "Nước thải"),
            page("nangluong.toa_nha", "Chỉ số điện tòa nhà"),
            page("nangluong.export", "Xuất file (CSV/Excel)"),
        ],
    ),
    ("tool", &[page("tool.dlc", "Dữ liệu chung"), sub("tool.dlc_sync", "Đồng bộ lại nguồn"), page("tool.qr", "Tạo mã QR code"), sub("tool.qr_sua", "Sửa mẫu QR")]),
];

/// Keys that exist in the data but are not shown in the table (still stored; only the row is hidden).
/// The five first are also `apps::UNMANAGED_FEATURES` (the server ignores their stored switch). The last three are
/// merged keys that were split (TASK-151, QT14): kept in the data, no function uses them any more.
pub const HIDDEN: &[&str] = &[
    "events.pdf",
    "events.sync",
    "hoso.settings",
    "suachua.settings",
    "nangluong.sync",
    "maintenance.equipment_edit",
    "maintenance.history_edit",
    "suachua.handle",
];

/// Apps that never appear (mail scanning lives under Nguồn dữ liệu).
pub const HIDDEN_APPS: &[&str] = &["mail"];

/// The app tabs: (value of `o` in the URL, app key). The first one is the default.
pub const TABS: [(&str, &str); 6] = [("bao-tri", "maintenance"), ("mr", "suachua"), ("lich-tiec", "events"), ("ho-so", "hoso"), ("nang-luong", "nangluong"), ("tool", "tool")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppTab {
    BaoTri,
    Mr,
    LichTiec,
    HoSo,
    NangLuong,
    Tool,
}

impl AppTab {
    pub const ALL: [AppTab; 6] = [AppTab::BaoTri, AppTab::Mr, AppTab::LichTiec, AppTab::HoSo, AppTab::NangLuong, AppTab::Tool];

    fn index(self) -> usize {
        match self {
            AppTab::BaoTri => 0,
            AppTab::Mr => 1,
            AppTab::LichTiec => 2,
            AppTab::HoSo => 3,
            AppTab::NangLuong => 4,
            AppTab::Tool => 5,
        }
    }
    /// Value of `o` in the URL.
    pub fn slug(self) -> &'static str {
        TABS[self.index()].0
    }
    pub fn app_key(self) -> &'static str {
        TABS[self.index()].1
    }
    /// Name shown on the tab and in the app row (the server name of an app differs, e.g. "Bảo trì thiết bị").
    pub fn label(self) -> &'static str {
        match self {
            AppTab::BaoTri => "Bảo trì",
            AppTab::Mr => "MAINTENANCE REQUIRED",
            AppTab::LichTiec => "Lịch tiệc",
            AppTab::HoSo => "Hồ sơ",
            AppTab::NangLuong => "Năng Lượng",
            AppTab::Tool => "Tool hỗ trợ",
        }
    }
    pub fn href(self) -> String {
        format!("/settings?tab=apps&o={}", self.slug())
    }
}

/// Reads the selected tab from a query string such as `?tab=apps&o=ho-so`. Missing or unknown value = first tab.
pub fn o_from_search(search: &str) -> AppTab {
    let value = search
        .trim_start_matches('?')
        .split('&')
        .find_map(|p| p.strip_prefix("o="))
        .unwrap_or("");
    AppTab::ALL.into_iter().find(|t| t.slug() == value).unwrap_or(AppTab::BaoTri)
}

/// One displayed feature line.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub label: String,
    pub sub: bool,
    pub item: FeatureAdminItem,
}

/// Lines of one app in display order: `ORDER` first (only keys present in `features`), hidden keys dropped,
/// unknown keys appended at the end as page-level lines.
pub fn rows_for(app: &str, features: &[FeatureAdminItem]) -> Vec<Line> {
    let order: &[Row] = ORDER.iter().find(|(a, _)| *a == app).map(|(_, r)| *r).unwrap_or(&[]);
    let mut lines: Vec<Line> = order
        .iter()
        .filter(|r| !HIDDEN.contains(&r.key))
        .filter_map(|r| {
            features
                .iter()
                .find(|f| f.key == r.key)
                .map(|f| Line { label: r.label.to_string(), sub: r.sub, item: f.clone() })
        })
        .collect();
    for f in features {
        if HIDDEN.contains(&f.key.as_str()) || order.iter().any(|r| r.key == f.key) {
            continue;
        }
        lines.push(Line { label: f.name.clone(), sub: false, item: f.clone() });
    }
    lines
}

/// The displayed lines of one app that the person may use (`keys` = `preview_features_of`). Hidden keys never count, so
/// the total of the preview equals the sum of the lines it lists (QA-1-02, TASK-150).
pub fn allowed_lines(app: &str, features: &[FeatureAdminItem], keys: &[String]) -> Vec<Line> {
    rows_for(app, features).into_iter().filter(|l| keys.contains(&l.item.key)).collect()
}

/// Text of a department button for a group of lists (`None` = all departments).
/// Same list everywhere: all → "Tất cả", otherwise the department names; different lists → "Khác nhau".
pub fn dept_summary(lists: &[Option<Vec<String>>], departments: &[DepartmentItem]) -> String {
    let Some(first) = lists.first() else {
        return "Tất cả".to_string();
    };
    let norm = |l: &Option<Vec<String>>| {
        l.as_ref().map(|v| {
            let mut v = v.clone();
            v.sort();
            v.dedup();
            v
        })
    };
    let first_n = norm(first);
    if lists.iter().any(|l| norm(l) != first_n) {
        return "Khác nhau".to_string();
    }
    match first_n {
        None => "Tất cả".to_string(),
        Some(ids) => {
            let names: Vec<&str> = departments.iter().filter(|d| ids.contains(&d.id)).map(|d| d.name.as_str()).collect();
            if names.is_empty() {
                "Không bộ phận".to_string()
            } else {
                names.join(", ")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feat(key: &str, name: &str) -> FeatureAdminItem {
        FeatureAdminItem {
            key: key.into(),
            name: name.into(),
            description: String::new(),
            min_role: "VIEWER".into(),
            enabled: true,
            allowed_roles: vec![],
            departments: None,
        }
    }
    fn dept(id: &str, name: &str) -> DepartmentItem {
        DepartmentItem {
            id: id.into(),
            name: name.into(),
            code: String::new(),
            description: String::new(),
            color: "#000000".into(),
            is_active: true,
            members: 0,
            heads: vec![],
        }
    }

    #[test]
    fn rows_follow_order_and_hide() {
        // Data comes in a different order and has hidden + unknown keys
        let data = vec![
            feat("maintenance.sheet_sync", "x"),
            feat("maintenance.equipment_edit", "x"),
            feat("maintenance.history_edit", "x"),
            feat("maintenance.equipment_hide", "x"),
            feat("maintenance.equipment_update", "x"),
            feat("maintenance.equipment_detail", "x"),
            feat("maintenance.equipment_add", "x"),
            feat("maintenance.history_delete", "x"),
            feat("maintenance.history_add", "x"),
            feat("maintenance.overview", "x"),
            feat("maintenance.equipment_view", "x"),
        ];
        let rows = rows_for("maintenance", &data);
        let keys: Vec<&str> = rows.iter().map(|l| l.item.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "maintenance.overview",
                "maintenance.equipment_view",
                "maintenance.equipment_add",
                "maintenance.equipment_detail",
                "maintenance.equipment_update",
                "maintenance.equipment_hide",
                "maintenance.history_add",
                "maintenance.history_delete",
                "maintenance.sheet_sync",
            ]
        );
        assert!(rows[2].sub && !rows[1].sub);
        assert_eq!(rows[2].label, "Thêm thiết bị");
        assert_eq!(rows[6].label, "Thêm lần bảo trì");
    }

    #[test]
    fn allowed_lines_skip_hidden_keys() {
        let data = vec![feat("events.week", "x"), feat("events.sync", "x"), feat("events.detail", "x")];
        let keys: Vec<String> = ["events.week", "events.sync"].iter().map(|k| k.to_string()).collect();
        let lines = allowed_lines("events", &data, &keys);
        assert_eq!(lines.iter().map(|l| l.item.key.as_str()).collect::<Vec<_>>(), ["events.week"], "events.sync is hidden");
    }

    #[test]
    fn repair_rows_sit_under_the_repairs_page() {
        let without = rows_for("maintenance", &[feat("maintenance.repairs", "x")]);
        assert_eq!(without.len(), 1);
        let data = [feat("maintenance.repair_delete", "x"), feat("maintenance.repair_add", "x"), feat("maintenance.repairs", "x")];
        let with = rows_for("maintenance", &data);
        assert_eq!(
            with.iter().map(|l| l.item.key.as_str()).collect::<Vec<_>>(),
            ["maintenance.repairs", "maintenance.repair_add", "maintenance.repair_delete"]
        );
        assert!(!with[0].sub && with[1].sub && with[2].sub);
        assert_eq!((with[1].label.as_str(), with[2].label.as_str()), ("Sửa chữa thiết bị", "Xóa lần sửa chữa"));
    }

    #[test]
    fn unknown_key_goes_last_with_server_name() {
        let rows = rows_for("hoso", &[feat("hoso.new_thing", "Tính năng mới"), feat("hoso.view", "x"), feat("hoso.settings", "x")]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].item.key, "hoso.view");
        assert_eq!(rows[1].label, "Tính năng mới");
        assert!(!rows[1].sub);
    }

    #[test]
    fn events_pdf_and_sync_hidden() {
        let rows = rows_for("events", &[feat("events.pdf", "x"), feat("events.beo", "x"), feat("events.sync", "x"), feat("events.week", "x")]);
        assert_eq!(rows.iter().map(|l| l.item.key.as_str()).collect::<Vec<_>>(), ["events.week", "events.beo"]);
    }

    #[test]
    fn o_from_search_cases() {
        assert_eq!(o_from_search("?tab=apps&o=ho-so"), AppTab::HoSo);
        assert_eq!(o_from_search("?o=mr&tab=apps"), AppTab::Mr);
        assert_eq!(o_from_search("?tab=apps&o=lich-tiec"), AppTab::LichTiec);
        assert_eq!(o_from_search("?tab=apps&o=bao-tri"), AppTab::BaoTri);
        assert_eq!(o_from_search("?tab=apps"), AppTab::BaoTri);
        assert_eq!(o_from_search(""), AppTab::BaoTri);
        assert_eq!(o_from_search("?tab=apps&o=la"), AppTab::BaoTri);
        assert_eq!(AppTab::HoSo.href(), "/settings?tab=apps&o=ho-so");
        assert_eq!(AppTab::Mr.app_key(), "suachua");
        assert_eq!(o_from_search("?tab=apps&o=nang-luong"), AppTab::NangLuong);
        assert_eq!(AppTab::NangLuong.app_key(), "nangluong");
    }

    #[test]
    fn summary_cases() {
        let ds = vec![dept("a", "Kỹ thuật"), dept("b", "Buồng phòng")];
        assert_eq!(dept_summary(&[], &ds), "Tất cả");
        assert_eq!(dept_summary(&[None, None], &ds), "Tất cả");
        assert_eq!(dept_summary(&[Some(vec!["b".into(), "a".into()]), Some(vec!["a".into(), "b".into()])], &ds), "Kỹ thuật, Buồng phòng");
        assert_eq!(dept_summary(&[None, Some(vec!["a".into()])], &ds), "Khác nhau");
        assert_eq!(dept_summary(&[Some(vec!["a".into()])], &ds), "Kỹ thuật");
        assert_eq!(dept_summary(&[Some(vec![])], &ds), "Không bộ phận");
    }
}
