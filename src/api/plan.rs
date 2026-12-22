//! Kiểu dữ liệu dùng chung (server và trình duyệt) cho KẾ HOẠCH BẢO TRÌ TỰ ĐỘNG.
//!
//! Kế hoạch không được nhập tay hay lưu lại: nó được TÍNH mỗi lần xem từ
//! (1) tần suất bảo trì của thiết bị và (2) ngày bảo trì gần nhất trong Lịch sử bảo trì
//! (bảng `maintenance_log_entries`, đồng bộ từ Google Sheet). Logic tính nằm ở `server/auto_plan.rs`.

use serde::{Deserialize, Serialize};

use crate::components::ui::period::{Ky, YEAR_MAX, YEAR_MIN};

/// Một ô của lưới (một tháng trong Kế hoạch năm, hoặc một tuần trong Lịch tháng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PlanCell {
    /// Không có kỳ bảo trì và không có lần bảo trì nào trong ô này.
    Empty,
    /// Đã bảo trì: `label` là ngày (dd/mm) của lần gần nhất trong ô; `tip` liệt kê mọi ngày trong ô.
    Done { label: String, tip: String },
    /// Đến kỳ nhưng chưa thực hiện (hiện chữ "X"). `overdue` = ngày dự kiến đã qua.
    Due { overdue: bool, tip: String },
}

impl PlanCell {
    pub fn is_empty(&self) -> bool {
        matches!(self, PlanCell::Empty)
    }

    /// The `title` of the cell: the done dates, or the planned/overdue date. Empty for an empty cell.
    pub fn tip(&self) -> &str {
        match self {
            PlanCell::Empty => "",
            PlanCell::Done { tip, .. } | PlanCell::Due { tip, .. } => tip,
        }
    }

    /// Chữ hiện trong ô, cũng là nội dung ô khi xuất file: "dd/mm", "X" hoặc rỗng.
    pub fn text(&self) -> String {
        match self {
            PlanCell::Empty => String::new(),
            PlanCell::Done { label, .. } => label.clone(),
            PlanCell::Due { .. } => "X".to_string(),
        }
    }
}

/// Status pill on the URL (`trang_thai`). Default = "Tổng thiết bị trong bộ lọc".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanStatus {
    #[default]
    All,
    Plan,
    Upcoming,
    Overdue,
    Done,
}

impl PlanStatus {
    /// URL value; "" for the default.
    pub fn param(self) -> &'static str {
        match self {
            PlanStatus::All => "",
            PlanStatus::Plan => "ke_hoach",
            PlanStatus::Upcoming => "sap_den_han",
            PlanStatus::Overdue => "qua_han",
            PlanStatus::Done => "hoan_thanh",
        }
    }

    /// Unknown value = `All`.
    pub fn parse(s: &str) -> Self {
        match s {
            "ke_hoach" => PlanStatus::Plan,
            "sap_den_han" => PlanStatus::Upcoming,
            "qua_han" => PlanStatus::Overdue,
            "hoan_thanh" => PlanStatus::Done,
            _ => PlanStatus::All,
        }
    }
}

/// URL keys of the annual / monthly plan pages (Vietnamese, no accents - like `ky`/`nam` of the period boxes).
pub const Q_PERIOD: &str = "ky";
pub const Q_YEAR: &str = "nam";
pub const Q_TYPE: &str = "loai";
pub const Q_GROUP: &str = "nhom";
pub const Q_STATUS: &str = "trang_thai";
pub const Q_VIEW: &str = "xem";
pub const Q_PAGE: &str = "trang";

pub const PLAN_PAGE_SIZE: i64 = 30;

/// Values of the Nhóm / Loại boxes that still have a row (conditional filter, see knowledge "bộ lọc có điều kiện").
/// Computed on the server in the same call as the page data.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanFacets {
    pub groups: Vec<String>,
    pub types: Vec<String>,
}
const MAX_FILTER_LEN: usize = 200;
const MAX_PAGE: i64 = 100_000;

/// Filters of the annual / monthly page as found on the URL. `nam`/`thang` None = "today" (filled by the server).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanQuery {
    /// `nam`, 2000..=2100.
    pub nam: Option<i32>,
    /// From `ky=t1..t12`; quarters and bad values give None (monthly page); the annual page ignores it.
    pub thang: Option<u32>,
    /// `loai`, trimmed; longer than 200 chars = "".
    pub type_label: String,
    /// `nhom`, same rule.
    pub group: String,
    /// `trang_thai`.
    pub status: PlanStatus,
    /// `xem=lich` (monthly page).
    pub calendar: bool,
    /// `trang`, 1..=100000.
    pub page: i64,
}

impl Default for PlanQuery {
    fn default() -> Self {
        Self { nam: None, thang: None, type_label: String::new(), group: String::new(), status: PlanStatus::All, calendar: false, page: 1 }
    }
}

impl PlanQuery {
    /// Builds the query from decoded URL values (`get(key)`); bad values fall back to defaults.
    pub fn from_params(get: impl Fn(&str) -> Option<String>) -> Self {
        let text = |key: &str| {
            let v = get(key).unwrap_or_default();
            let v = v.trim();
            if v.chars().count() > MAX_FILTER_LEN {
                String::new()
            } else {
                v.to_string()
            }
        };
        let nam = get(Q_YEAR)
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|v| v.parse::<i32>().ok())
            .filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y));
        let thang = get(Q_PERIOD).and_then(|v| match Ky::parse(&v) {
            Some(Ky::Month(m)) => Some(m),
            _ => None,
        });
        let page = get(Q_PAGE)
            .and_then(|v| v.trim().parse::<i64>().ok())
            .filter(|p| (1..=MAX_PAGE).contains(p))
            .unwrap_or(1);
        Self {
            nam,
            thang,
            type_label: text(Q_TYPE),
            group: text(Q_GROUP),
            status: PlanStatus::parse(get(Q_STATUS).unwrap_or_default().trim()),
            calendar: get(Q_VIEW).as_deref() == Some("lich"),
            page,
        }
    }

    /// Query string: "" when everything is default, otherwise "?a=b&..." (values percent-encoded).
    pub fn to_search(&self) -> String {
        let pairs = [
            (Q_PERIOD, self.thang.map(|m| format!("t{m}")).unwrap_or_default()),
            (Q_YEAR, self.nam.map(|y| y.to_string()).unwrap_or_default()),
            (Q_TYPE, self.type_label.clone()),
            (Q_GROUP, self.group.clone()),
            (Q_STATUS, self.status.param().to_string()),
            (Q_VIEW, if self.calendar { "lich".to_string() } else { String::new() }),
            (Q_PAGE, if self.page > 1 { self.page.to_string() } else { String::new() }),
        ];
        let query = pairs
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{k}={}", crate::api::export::urlencode(v)))
            .collect::<Vec<_>>()
            .join("&");
        if query.is_empty() {
            String::new()
        } else {
            format!("?{query}")
        }
    }

    /// Values the server accepts from a client that did not go through `from_params` (a POSTed query):
    /// out-of-range year/month/page and over-long texts fall back to the defaults.
    pub fn normalized(self) -> Self {
        let text = |v: String| {
            let v = v.trim().to_string();
            if v.chars().count() > MAX_FILTER_LEN {
                String::new()
            } else {
                v
            }
        };
        Self {
            nam: self.nam.filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y)),
            thang: self.thang.filter(|m| (1..=12).contains(m)),
            type_label: text(self.type_label),
            group: text(self.group),
            page: if (1..=MAX_PAGE).contains(&self.page) { self.page } else { 1 },
            ..self
        }
    }

    /// "Xóa bộ lọc": Loại, Nhóm, nút trạng thái and page go away; year, month and the view mode stay.
    pub fn cleared(&self) -> Self {
        Self { nam: self.nam, thang: self.thang, calendar: self.calendar, ..Self::default() }
    }
}

/// Numbers on the pills: `devices` counts devices; `plan`/`upcoming`/`overdue`/`done` count jobs (device x month), like the
/// overview. Invariant: `plan == done + upcoming + overdue`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanCounts {
    pub devices: i64,
    pub plan: i64,
    /// Jobs not done, due after today.
    pub upcoming: i64,
    pub overdue: i64,
    pub done: i64,
}

/// Choices of the filter boxes + the year list + today (server clock): constant for the page's life.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanOptions {
    pub years: Vec<i32>,
    pub today_year: i32,
    pub today_month: u32,
}

/// Ô lọc có điều kiện của Lịch sử bảo trì, Lịch sử sửa chữa: mỗi ô chỉ còn giá trị có dữ liệu theo hai ô kia.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryFacets {
    pub groups: Vec<String>,
    pub types: Vec<String>,
    /// 1..=12
    pub months: Vec<u32>,
}

impl HistoryFacets {
    /// `rows` = các bộ (tháng, nhóm, loại) có dữ liệu trong năm. Mỗi ô bỏ qua chính nó; nhóm, loại trống không thành lựa chọn.
    pub fn from_rows(rows: &[(i32, String, String)], month: u32, group: &str, type_label: &str) -> Self {
        use std::collections::BTreeSet;
        let (mut groups, mut types, mut months) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for (m, g, t) in rows {
            let m = *m as u32;
            let (by_month, by_group, by_type) = (month == 0 || m == month, group.is_empty() || g == group, type_label.is_empty() || t == type_label);
            if by_month && by_type && !g.trim().is_empty() {
                groups.insert(g.clone());
            }
            if by_month && by_group && !t.trim().is_empty() {
                types.insert(t.clone());
            }
            if by_group && by_type {
                months.insert(m);
            }
        }
        Self { groups: groups.into_iter().collect(), types: types.into_iter().collect(), months: months.into_iter().collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_facets_follow_the_other_two_boxes() {
        let r = |m, g: &str, t: &str| (m, g.to_string(), t.to_string());
        let rows = [r(1, "Điện lạnh", "Tủ mát"), r(3, "Điện lạnh", "Máy lạnh"), r(3, "Ánh sáng", "Đèn"), r(5, "", "")];
        let f = |m, g, t| HistoryFacets::from_rows(&rows, m, g, t);
        let all = f(0, "", "");
        assert_eq!((all.groups.len(), all.types.len(), all.months), (2, 3, vec![1, 3, 5]), "nhóm, loại trống không thành lựa chọn");
        let by_group = f(0, "Điện lạnh", "");
        assert_eq!(by_group.types, ["Máy lạnh", "Tủ mát"]);
        assert_eq!(by_group.months, [1, 3]);
        assert_eq!(by_group.groups.len(), 2, "ô đang chọn vẫn đủ giá trị");
        assert_eq!(f(0, "", "Đèn").groups, ["Ánh sáng"], "theo mọi chiều, không theo thứ tự ô");
        assert_eq!(f(1, "", ""), HistoryFacets { groups: vec!["Điện lạnh".into()], types: vec!["Tủ mát".into()], months: vec![1, 3, 5] });
        assert_eq!(f(1, "Ánh sáng", "Đèn"), HistoryFacets { groups: vec![], types: vec![], months: vec![3] });
    }

    fn q(pairs: &[(&str, &str)]) -> PlanQuery {
        PlanQuery::from_params(|k| pairs.iter().find(|(key, _)| *key == k).map(|(_, v)| (*v).to_string()))
    }

    #[test]
    fn plan_query_round_trip() {
        let full = PlanQuery {
            nam: Some(2025),
            thang: Some(11),
            type_label: "LOA FULL".into(),
            group: "ÂM THANH & ĐÈN".into(),
            status: PlanStatus::Overdue,
            calendar: true,
            page: 3,
        };
        let search = full.to_search();
        assert!(search.starts_with("?ky=t11&nam=2025&loai=LOA%20FULL&nhom="));
        assert!(search.ends_with("&trang_thai=qua_han&xem=lich&trang=3"));
        // decode like the router does
        let decoded: Vec<(String, String)> = search
            .trim_start_matches('?')
            .split('&')
            .map(|p| {
                let (k, v) = p.split_once('=').unwrap();
                let mut bytes = Vec::new();
                let raw = v.as_bytes();
                let mut i = 0;
                while i < raw.len() {
                    if raw[i] == b'%' {
                        bytes.push(u8::from_str_radix(&v[i + 1..i + 3], 16).unwrap());
                        i += 3;
                    } else {
                        bytes.push(raw[i]);
                        i += 1;
                    }
                }
                (k.to_string(), String::from_utf8(bytes).unwrap())
            })
            .collect();
        let back = PlanQuery::from_params(|k| decoded.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()));
        assert_eq!(back, full);
    }

    #[test]
    fn plan_query_bad_values() {
        for bad in ["abc", "1999", "2101", "", "-5", "20x6"] {
            assert_eq!(q(&[("nam", bad)]).nam, None, "nam={bad}");
        }
        assert_eq!(q(&[("nam", "2026")]).nam, Some(2026));
        for bad in ["q4", "t13", "t01", "x", "t0", "q1"] {
            assert_eq!(q(&[("ky", bad)]).thang, None, "ky={bad}");
        }
        assert_eq!(q(&[("ky", "T12")]).thang, Some(12));
        assert_eq!(q(&[("ky", "t1")]).thang, Some(1));
        for bad in ["0", "-1", "abc", "100001", ""] {
            assert_eq!(q(&[("trang", bad)]).page, 1, "trang={bad}");
        }
        assert_eq!(q(&[("trang", "999")]).page, 999);
        assert_eq!(q(&[("trang_thai", "x")]).status, PlanStatus::All);
        assert_eq!(q(&[("loai", &"a".repeat(201))]).type_label, "");
        assert_eq!(q(&[("loai", &"a".repeat(200))]).type_label.len(), 200);
        assert_eq!(q(&[("loai", "  LOA  ")]).type_label, "LOA");
        assert!(!q(&[("xem", "bang")]).calendar);
        assert!(q(&[("xem", "lich")]).calendar);
    }

    #[test]
    fn plan_query_defaults_omitted() {
        assert_eq!(PlanQuery::default().to_search(), "");
        assert_eq!(q(&[("nam", "abc"), ("ky", "q4"), ("trang", "-1"), ("trang_thai", "x"), ("xem", "bang")]), PlanQuery::default());
        // page 1 is the default and is not written
        assert_eq!(PlanQuery { page: 1, nam: Some(2026), ..Default::default() }.to_search(), "?nam=2026");
    }

    #[test]
    fn normalized_drops_out_of_range_values() {
        let bad = PlanQuery {
            nam: Some(1999),
            thang: Some(13),
            type_label: "a".repeat(201),
            group: "  Điện ".into(),
            page: -4,
            ..Default::default()
        };
        let n = bad.normalized();
        assert_eq!((n.nam, n.thang, n.type_label.as_str(), n.group.as_str(), n.page), (None, None, "", "Điện", 1));
        let ok = PlanQuery { nam: Some(2026), thang: Some(12), page: 7, ..Default::default() };
        assert_eq!(ok.clone().normalized(), ok);
    }

    #[test]
    fn cleared_keeps_period_and_view() {
        let f = PlanQuery {
            nam: Some(2026),
            thang: Some(5),
            type_label: "X".into(),
            group: "Y".into(),
            status: PlanStatus::Done,
            calendar: true,
            page: 4,
        };
        let c = f.cleared();
        assert_eq!((c.nam, c.thang, c.calendar), (Some(2026), Some(5), true));
        assert_eq!((c.type_label.as_str(), c.group.as_str(), c.status, c.page), ("", "", PlanStatus::All, 1));
        assert_eq!(c.to_search(), "?ky=t5&nam=2026&xem=lich");
    }

    #[test]
    fn status_param_round_trip() {
        for s in [PlanStatus::All, PlanStatus::Plan, PlanStatus::Upcoming, PlanStatus::Overdue, PlanStatus::Done] {
            assert_eq!(PlanStatus::parse(s.param()), s);
        }
        assert_eq!(PlanStatus::default(), PlanStatus::All);
        assert_eq!(PlanStatus::Upcoming.param(), "sap_den_han");
        assert_eq!(q(&[("trang_thai", "qua_han")]).status, PlanStatus::Overdue);
        assert_eq!(PlanStatus::parse("lạ"), PlanStatus::All);
    }

    #[test]
    fn cell_text() {
        assert_eq!(PlanCell::Empty.text(), "");
        assert_eq!(PlanCell::Done { label: "08/01".into(), tip: String::new() }.text(), "08/01");
        assert_eq!(PlanCell::Due { overdue: true, tip: String::new() }.text(), "X");
    }

}
