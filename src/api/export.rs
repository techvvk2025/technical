use serde::Deserialize;

use crate::api::equipment::EquipmentFilter;
use crate::api::plan::PlanQuery;

/// Các bộ dữ liệu có thể xuất: (mã dùng trong đường dẫn, tên hiển thị, mô tả).
pub const DATASETS: [(&str, &str, &str); 5] = [
    (
        "equipment",
        "Danh sách thiết bị",
        "Toàn bộ thiết bị đang quản lý: ID, tên, nhóm, loại, vị trí, mã thiết bị, tần suất.",
    ),
    (
        "annual",
        "Kế hoạch bảo trì năm",
        "Mỗi thiết bị một dòng với các tháng T1 đến T12 (ô X). Cùng dạng với file nhập nên có thể nhập lại.",
    ),
    (
        "monthly",
        "Lịch tuần của một tháng",
        "Các tuần ISO của tháng và những thiết bị có lịch trong từng tuần (ô X).",
    ),
    (
        "history",
        "Lịch sử bảo trì",
        "Từng lần bảo trì đã thực hiện: ngày, thiết bị, hình thức, nội dung, người thực hiện, nguồn dữ liệu.",
    ),
    (
        "repairs",
        "Lịch sử sửa chữa",
        "Từng lần sửa chữa: ngày ghi nhận, thiết bị, loại, nhóm, tình trạng, nguyên nhân, phương án, sau sửa chữa, người nhập.",
    ),
];

/// Tham số trên đường dẫn `/export/...`. Trường nào vắng thì lấy giá trị mặc định.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ExportParams {
    /// "csv" hoặc "xlsx"
    pub format: String,
    pub year: i32,
    pub month: i32,
    pub search: String,
    pub group: String,
    pub type_label: String,
    pub location: String,
    pub frequency: String,
    pub status: String,
    pub sort: String,
    pub desc: bool,
}

/// Mã hóa phần trăm (UTF-8) để đưa chuỗi, kể cả tiếng Việt, vào đường dẫn.
pub fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Ghép các cặp khóa=giá trị; bỏ qua giá trị rỗng.
pub fn build(pairs: &[(&str, String)]) -> String {
    pairs
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("{k}={}", urlencode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

pub fn equipment_query(f: &EquipmentFilter) -> String {
    build(&[
        ("search", f.search.clone()),
        ("group", f.group.clone()),
        ("type_label", f.type_label.clone()),
        ("location", f.location.clone()),
        ("frequency", f.frequency.clone()),
        ("sort", f.sort.clone()),
        ("desc", if f.desc { "true".to_string() } else { String::new() }),
    ])
}

/// Query of the annual plan download for the page's filters. A missing year stays out: the server then uses this year.
pub fn annual_query(q: &PlanQuery) -> String {
    build(&[
        ("year", q.nam.map(|y| y.to_string()).unwrap_or_default()),
        ("group", q.group.clone()),
        ("type_label", q.type_label.clone()),
    ])
}

/// Query of the monthly plan download. A missing year / month stays out: the server then uses this year / month.
pub fn monthly_query(q: &PlanQuery) -> String {
    build(&[
        ("year", q.nam.map(|y| y.to_string()).unwrap_or_default()),
        ("month", q.thang.map(|m| m.to_string()).unwrap_or_default()),
        ("group", q.group.clone()),
        ("type_label", q.type_label.clone()),
    ])
}

/// Query of the history download from the page's URL filters. A missing year stays out: the server then uses this year.
pub fn history_page_query(q: &PlanQuery) -> String {
    build(&[
        ("year", q.nam.map(|y| y.to_string()).unwrap_or_default()),
        ("month", q.thang.map(|m| m.to_string()).unwrap_or_default()),
        ("group", q.group.clone()),
        ("type_label", q.type_label.clone()),
    ])
}

/// Query of the repair history download from the page's URL filters (same keys as the history download).
pub fn repair_page_query(q: &PlanQuery) -> String {
    history_page_query(q)
}

/// Đường dẫn tải xuống đầy đủ, ví dụ `/export/annual?format=xlsx&year=2027`.
pub fn export_href(dataset: &str, format: &str, query: &str) -> String {
    export_path(&format!("/export/{dataset}"), format, query)
}

/// Như `export_href` cho đường dẫn xuất của ứng dụng khác, ví dụ `/sua-chua/xuat`.
pub fn export_path(path: &str, format: &str, query: &str) -> String {
    let sep = if query.is_empty() { "" } else { "&" };
    format!("{path}?format={format}{sep}{query}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_encoding_handles_vietnamese_and_reserved_characters() {
        assert_eq!(urlencode("abc-_.~123"), "abc-_.~123");
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("&=#?"), "%26%3D%23%3F");
        assert_eq!(urlencode("Điện"), "%C4%90i%E1%BB%87n"); // UTF-8: Đ = C4 90, ệ = E1 BB 87
    }

    #[test]
    fn queries_skip_empty_values() {
        assert_eq!(equipment_query(&EquipmentFilter::default()), "sort=code");

        let f = EquipmentFilter {
            search: "Vino".into(),
            group: "NUOC".into(),
            type_label: "LOA FULL".into(),
            desc: true,
            ..Default::default()
        };
        assert_eq!(equipment_query(&f), "search=Vino&group=NUOC&type_label=LOA%20FULL&sort=code&desc=true");
    }

    #[test]
    fn plan_queries_follow_the_page_filters() {
        assert_eq!(annual_query(&PlanQuery::default()), "");
        let q = PlanQuery { nam: Some(2025), thang: Some(11), type_label: "LOA FULL".into(), group: "ÂM THANH".into(), ..Default::default() };
        assert_eq!(annual_query(&q), "year=2025&group=%C3%82M%20THANH&type_label=LOA%20FULL");
        assert_eq!(monthly_query(&q), "year=2025&month=11&group=%C3%82M%20THANH&type_label=LOA%20FULL");
        assert_eq!(monthly_query(&PlanQuery::default()), "");
    }

    #[test]
    fn history_page_query_follows_filters() {
        assert_eq!(history_page_query(&PlanQuery::default()), "");
        let q = PlanQuery { nam: Some(2025), thang: Some(11), type_label: "LOA FULL".into(), group: "ÂM THANH".into(), ..Default::default() };
        assert_eq!(history_page_query(&q), "year=2025&month=11&group=%C3%82M%20THANH&type_label=LOA%20FULL");
    }

    #[test]
    fn repair_page_query_follows_filters() {
        assert_eq!(repair_page_query(&PlanQuery::default()), "");
        let q = PlanQuery { nam: Some(2026), thang: Some(3), type_label: "LOA FULL".into(), group: "ÂM THANH".into(), ..Default::default() };
        assert_eq!(repair_page_query(&q), "year=2026&month=3&group=%C3%82M%20THANH&type_label=LOA%20FULL");
    }

    #[test]
    fn hrefs() {
        assert_eq!(
            export_href("annual", "xlsx", "year=2027"),
            "/export/annual?format=xlsx&year=2027"
        );
        assert_eq!(export_href("equipment", "csv", ""), "/export/equipment?format=csv");
    }

    #[test]
    fn all_datasets_have_unique_codes() {
        let codes: std::collections::HashSet<&str> = DATASETS.iter().map(|d| d.0).collect();
        assert_eq!(codes.len(), DATASETS.len());
    }
}