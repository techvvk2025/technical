//! Lõi thuần của trang Hướng dẫn vận hành: đọc tab "HUONG DAN VAN HANH" theo tên cột, lọc theo nhóm / thiết bị / ô tìm,
//! đếm theo nhóm thiết bị, kế hoạch ghi ô. Không gọi Google, không đụng database; biên dịch được cả cho trình duyệt.

use crate::ho_so::logic::{drive_file_id, fold, Cell, CellValue, CellWrite, Ymd};

use super::api::HdRow;

/// Tên tab Sheet (trong cùng file Sheet của Hồ sơ) và tên thư mục Drive (trong thư mục gốc của Hồ sơ). Chốt 22/12/2026.
pub const TAB: &str = "HUONG DAN VAN HANH";
pub const FOLDER: &str = "Huong dan van hanh";

/// Các cột, theo thứ tự nên đặt trong tab (để báo khi thiếu tab hoặc thiếu cột).
pub const HEADERS: [&str; 7] = ["Tên hướng dẫn", "Nhóm", "Mã thiết bị", "Phiên bản", "Ngày cập nhật", "File", "Ghi chú"];

/// Giá trị của nút lọc "nhóm không có trong Danh sách thiết bị".
pub const OTHER: &str = "~khac";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cols {
    pub name: usize,
    pub group: usize,
    pub device: Option<usize>,
    pub version: Option<usize>,
    pub updated: Option<usize>,
    pub file: usize,
    pub note: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuideRow {
    /// Số dòng trong Sheet (từ 1).
    pub row: usize,
    pub name: String,
    pub group: String,
    pub device: String,
    pub version: String,
    pub updated: Option<Ymd>,
    pub updated_text: String,
    /// Link file: chip Drive, hoặc link dán dạng chữ.
    pub file_uri: Option<String>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guides {
    pub cols: Cols,
    pub rows: Vec<GuideRow>,
    /// Dòng cuối (từ 1) có tên hướng dẫn; dòng mới ghi vào dòng kế tiếp.
    pub last_row: usize,
}

fn index(headers: &[String], names: &[&str]) -> Option<usize> {
    headers.iter().position(|h| {
        let f = fold(h);
        names.iter().any(|n| f == *n)
    })
}

/// Đọc cột theo tên tiêu đề (bỏ dấu, không phân biệt hoa thường). Bắt buộc: Tên hướng dẫn, Nhóm, File.
pub fn read_columns(headers: &[String]) -> Result<Cols, Vec<&'static str>> {
    let name = index(headers, &["ten huong dan", "huong dan"]);
    let group = index(headers, &["nhom", "nhom thiet bi"]);
    let file = index(headers, &["file", "tep"]);
    let mut missing = Vec::new();
    for (v, n) in [(name, HEADERS[0]), (group, HEADERS[1]), (file, HEADERS[5])] {
        if v.is_none() {
            missing.push(n);
        }
    }
    match (name, group, file) {
        (Some(name), Some(group), Some(file)) => Ok(Cols {
            name,
            group,
            device: index(headers, &["ma thiet bi", "thiet bi", "id thiet bi"]),
            version: index(headers, &["phien ban"]),
            updated: index(headers, &["ngay cap nhat", "cap nhat"]),
            file,
            note: index(headers, &["ghi chu"]),
        }),
        _ => Err(missing),
    }
}

/// Câu báo khi chưa có tab.
pub fn no_tab_text() -> String {
    format!("Chưa có tab \"{TAB}\" trong file Sheet của Hồ sơ. Tạo tab này, dòng đầu ghi các cột: {}.", HEADERS.join(" · "))
}

fn cell(grid: &[Vec<Cell>], r: usize, c: usize) -> Cell {
    grid.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default()
}

/// Đọc bảng: dòng tiêu đề là dòng đầu tiên (trong 10 dòng đầu) có đủ cột bắt buộc; dòng không có tên bị bỏ qua.
pub fn parse(grid: &[Vec<Cell>]) -> Result<Guides, String> {
    let mut missing_best: Option<Vec<&'static str>> = None;
    for h in 0..grid.len().min(10) {
        let headers: Vec<String> = grid[h].iter().map(|c| c.text.clone()).collect();
        match read_columns(&headers) {
            Ok(cols) => return Ok(build(grid, h, cols)),
            Err(m) if m.len() < 3 => missing_best = Some(m),
            Err(_) => {}
        }
    }
    Err(match missing_best {
        Some(m) => format!("Tab \"{TAB}\" thiếu cột: {}. Kiểm tra lại tên cột ở dòng tiêu đề.", m.join(", ")),
        None if grid.iter().all(|r| r.iter().all(|c| c.text.trim().is_empty())) => {
            format!("Tab \"{TAB}\" đang trống. Dòng đầu ghi các cột: {}.", HEADERS.join(" · "))
        }
        None => format!("Không thấy dòng tiêu đề trong tab \"{TAB}\" (cần các cột: {}).", HEADERS.join(" · ")),
    })
}

fn build(grid: &[Vec<Cell>], h: usize, cols: Cols) -> Guides {
    let mut rows = Vec::new();
    let mut last_row = h + 1;
    for r in h + 1..grid.len() {
        let name = cell(grid, r, cols.name).text.trim().to_string();
        if name.is_empty() {
            continue;
        }
        last_row = r + 1;
        let get = |c: Option<usize>| c.map(|c| cell(grid, r, c)).unwrap_or_default();
        let file = cell(grid, r, cols.file);
        let upd = get(cols.updated);
        let file_uri = file.chip_uri.clone().or_else(|| {
            let t = file.text.trim();
            (t.starts_with("http") && drive_file_id(t).is_some()).then(|| t.to_string())
        });
        rows.push(GuideRow {
            row: r + 1,
            name,
            group: cell(grid, r, cols.group).text.trim().to_string(),
            device: get(cols.device).text.trim().to_string(),
            version: get(cols.version).text.trim().to_string(),
            updated: upd.number.and_then(Ymd::from_serial).or_else(|| Ymd::parse(&upd.text)),
            updated_text: upd.text.trim().to_string(),
            file_uri,
            note: get(cols.note).text.trim().to_string(),
        });
    }
    Guides { cols, rows, last_row }
}

/// Khóa của dòng (dùng cho nút "+ File"): số dòng trong Sheet.
pub fn key_of(row: usize) -> String {
    format!("r{row}")
}

/// Tên nhóm của Danh sách thiết bị khớp với ô Nhóm (bỏ dấu, không phân biệt hoa thường); không khớp = `None`.
pub fn match_group<'a>(groups: &'a [String], value: &str) -> Option<&'a String> {
    let f = fold(value);
    (!f.is_empty()).then(|| groups.iter().find(|g| fold(g) == f)).flatten()
}

/// Dòng hiển thị. `names`: (mã, tên) thiết bị đọc từ Danh sách thiết bị. Ngày dạng dd/mm/yyyy.
pub fn to_rows(g: &Guides, groups: &[String], names: &[(String, String)]) -> Vec<HdRow> {
    g.rows
        .iter()
        .map(|r| {
            let device_name = names.iter().find(|(c, _)| c.eq_ignore_ascii_case(&r.device)).map(|(_, n)| n.clone()).unwrap_or_default();
            HdRow {
                key: key_of(r.row),
                name: r.name.clone(),
                group: r.group.clone(),
                group_key: match_group(groups, &r.group).cloned().unwrap_or_else(|| OTHER.to_string()),
                device: r.device.clone(),
                device_name,
                version: r.version.clone(),
                updated: r.updated.map(|d| d.vn()).unwrap_or_else(|| r.updated_text.clone()),
                file_id: r.file_uri.as_deref().and_then(drive_file_id),
                note: r.note.clone(),
            }
        })
        .collect()
}

/// Số hướng dẫn theo từng nhóm của Danh sách thiết bị (chỉ nhóm có ít nhất 1 hướng dẫn, giữ thứ tự của danh sách nhóm)
/// và số hướng dẫn có nhóm không nằm trong danh sách.
pub fn group_counts(rows: &[HdRow], groups: &[String]) -> (Vec<(String, usize)>, usize) {
    let counts: Vec<(String, usize)> =
        groups.iter().map(|g| (g.clone(), rows.iter().filter(|r| r.group_key == *g).count())).filter(|(_, n)| *n > 0).collect();
    let other = rows.iter().filter(|r| r.group_key == OTHER).count();
    (counts, other)
}

/// Thiết bị có trong các hướng dẫn (cho ô chọn Thiết bị): (mã, chữ hiện), không trùng, theo chữ hiện.
pub fn device_options(rows: &[HdRow]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for r in rows.iter().filter(|r| !r.device.is_empty()) {
        if !out.iter().any(|(c, _)| c.eq_ignore_ascii_case(&r.device)) {
            out.push((r.device.clone(), device_label(r)));
        }
    }
    out.sort_by_key(|(_, l)| fold(l));
    out
}

/// Chữ hiện cho thiết bị: tên trong Danh sách thiết bị, không có thì mã.
pub fn device_label(r: &HdRow) -> String {
    if r.device_name.is_empty() { r.device.clone() } else { r.device_name.clone() }
}

/// Lọc: `group` rỗng = tất cả; `device` rỗng = tất cả; ô tìm khớp tên, nhóm, thiết bị (mã, tên), phiên bản, ghi chú.
pub fn filter<'a>(rows: &'a [HdRow], group: &str, device: &str, q: &str) -> Vec<&'a HdRow> {
    let needle = fold(q);
    rows.iter()
        .filter(|r| group.is_empty() || r.group_key == group)
        .filter(|r| device.is_empty() || r.device.eq_ignore_ascii_case(device))
        .filter(|r| needle.is_empty() || fold(&format!("{} {} {} {} {} {}", r.name, r.group, r.device, r.device_name, r.version, r.note)).contains(&needle))
        .collect()
}

/// Ô ghi cho hướng dẫn mới (mọi cột có trong tab).
pub fn new_row_cells(c: &Cols, name: &str, group: &str, device: &str, version: &str, today: Ymd, note: &str, file_uri: &str) -> Vec<CellWrite> {
    let mut out = vec![
        CellWrite { col: c.name, value: CellValue::Text(name.to_string()) },
        CellWrite { col: c.group, value: CellValue::Text(group.to_string()) },
    ];
    for (col, v) in [(c.device, device), (c.version, version), (c.note, note)] {
        if let (Some(col), false) = (col, v.is_empty()) {
            out.push(CellWrite { col, value: CellValue::Text(v.to_string()) });
        }
    }
    if let Some(col) = c.updated {
        out.push(CellWrite { col, value: CellValue::Number(today.serial()) });
    }
    out.push(CellWrite { col: c.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

/// Ô ghi khi thêm file mới cho hướng dẫn có sẵn: File, Ngày cập nhật, Phiên bản (chỉ khi có nhập).
pub fn new_file_cells(c: &Cols, version: &str, today: Ymd, file_uri: &str) -> Vec<CellWrite> {
    let mut out = Vec::new();
    if let (Some(col), false) = (c.version, version.is_empty()) {
        out.push(CellWrite { col, value: CellValue::Text(version.to_string()) });
    }
    if let Some(col) = c.updated {
        out.push(CellWrite { col, value: CellValue::Number(today.serial()) });
    }
    out.push(CellWrite { col: c.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

/// Kiểm chữ nhập (tên, phiên bản, ghi chú): bỏ ký tự điều khiển, gộp khoảng trắng, giới hạn độ dài.
pub fn clean_text(label: &str, s: &str, max: usize) -> Result<String, String> {
    let t = s.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > max {
        return Err(format!("{label} dài quá {max} ký tự."));
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Cell {
        Cell { text: s.into(), ..Default::default() }
    }
    fn heads(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn columns_are_read_by_header_name_without_accents_or_case() {
        let c = read_columns(&heads(&["GHI CHÚ", "file", "ten huong dan", "NHÓM", "Mã Thiết Bị", "Phiên bản", "ngày cập nhật"])).unwrap();
        assert_eq!((c.name, c.group, c.device, c.version, c.updated, c.file, c.note), (2, 3, Some(4), Some(5), Some(6), 1, Some(0)));
        assert_eq!(read_columns(&heads(&["Tên hướng dẫn", "Phiên bản"])).unwrap_err(), vec!["Nhóm", "File"]);
    }

    #[test]
    fn table_finds_header_skips_empty_names_and_reads_dates_and_links() {
        let grid = vec![
            vec![t("Danh sách hướng dẫn")],
            vec![t("Tên hướng dẫn"), t("Nhóm"), t("Mã thiết bị"), t("Phiên bản"), t("Ngày cập nhật"), t("File"), t("Ghi chú")],
            vec![t("Vận hành máy A"), t("Điện"), t("MPD-01"), t("v3"), Cell { text: "02/12/2026".into(), number: Some(Ymd::new(2026, 12, 2).unwrap().serial()), chip_uri: None },
                 Cell { text: "a.pdf".into(), number: None, chip_uri: Some("https://drive.google.com/file/d/FILEAAAA0001/view".into()) }, t("")],
            vec![t(""), t("Nước")],
            vec![t("Bơm nước"), t("nuoc"), t(""), t(""), t("5/1/2026"), t("https://drive.google.com/open?id=FILEBBBB0002"), t("ca đêm")],
        ];
        let g = parse(&grid).unwrap();
        assert_eq!(g.rows.len(), 2);
        assert_eq!(g.last_row, 5);
        assert_eq!(g.rows[0].row, 3);
        assert_eq!(g.rows[0].updated, Ymd::new(2026, 12, 2));
        assert_eq!(g.rows[1].updated, Ymd::new(2026, 1, 5));
        assert_eq!(drive_file_id(g.rows[1].file_uri.as_deref().unwrap()).as_deref(), Some("FILEBBBB0002"));
        // tab trống / thiếu cột: câu báo có tên cột
        assert!(parse(&[]).unwrap_err().contains("đang trống"));
        assert!(parse(&[vec![t("Tên hướng dẫn"), t("Nhóm")]]).unwrap_err().contains("thiếu cột: File"));
    }

    fn row(name: &str, group: &str, key: &str, dev: &str, dev_name: &str) -> HdRow {
        HdRow { key: name.into(), name: name.into(), group: group.into(), group_key: key.into(), device: dev.into(), device_name: dev_name.into(), version: "v1".into(), updated: String::new(), file_id: None, note: String::new() }
    }

    #[test]
    fn rows_match_equipment_groups_and_device_names() {
        let grid = vec![
            vec![t("Tên hướng dẫn"), t("Nhóm"), t("Mã thiết bị"), t("Ngày cập nhật"), t("File")],
            vec![t("A"), t("dien"), t("mpd-01"), t("2026-12-22"), t("")],
            vec![t("B"), t("Bếp"), t(""), t(""), t("")],
        ];
        let groups = vec!["Điện".to_string(), "Nước".to_string()];
        let rows = to_rows(&parse(&grid).unwrap(), &groups, &[("MPD-01".into(), "Máy phát 1".into())]);
        assert_eq!((rows[0].group_key.as_str(), rows[0].device_name.as_str(), rows[0].updated.as_str(), rows[0].key.as_str()), ("Điện", "Máy phát 1", "22/12/2026", "r2"));
        assert_eq!(rows[1].group_key, OTHER);
        assert_eq!(group_counts(&rows, &groups), (vec![("Điện".to_string(), 1)], 1));
    }

    #[test]
    fn filters_combine_group_device_and_search() {
        let rows = vec![row("Vận hành máy phát", "Điện", "Điện", "MPD-01", "Máy phát 1"), row("Bơm", "Nước", "Nước", "B-02", ""), row("Chuyển ATS", "Điện", "Điện", "", "")];
        let names = |v: Vec<&HdRow>| v.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        assert_eq!(filter(&rows, "", "", "").len(), 3);
        assert_eq!(names(filter(&rows, "Điện", "", "")), vec!["Vận hành máy phát", "Chuyển ATS"]);
        assert_eq!(names(filter(&rows, "", "mpd-01", "")), vec!["Vận hành máy phát"]);
        assert_eq!(names(filter(&rows, "Điện", "", "may phat")), vec!["Vận hành máy phát"]);
        assert_eq!(names(filter(&rows, "", "", "MAY PHAT 1")), vec!["Vận hành máy phát"]);
        assert!(filter(&rows, "Nước", "MPD-01", "").is_empty());
        // STT 1, 2, 3 theo danh sách đang hiển thị
        let shown = filter(&rows, "Điện", "", "");
        let stt: Vec<usize> = shown.iter().enumerate().map(|(i, _)| i + 1).collect();
        assert_eq!(stt, vec![1, 2]);
        assert_eq!(device_options(&rows), vec![("B-02".to_string(), "B-02".to_string()), ("MPD-01".to_string(), "Máy phát 1".to_string())]);
    }

    #[test]
    fn writes_touch_only_known_columns() {
        let c = read_columns(&heads(&["Tên hướng dẫn", "Nhóm", "Mã thiết bị", "Phiên bản", "Ngày cập nhật", "File", "Ghi chú"])).unwrap();
        let d = Ymd::new(2026, 12, 22).unwrap();
        let w = new_row_cells(&c, "A", "Điện", "", "v1", d, "", "U");
        let cols: Vec<usize> = w.iter().map(|x| x.col).collect();
        assert_eq!(cols, vec![0, 1, 3, 4, 5]);
        assert_eq!(w[3].value, CellValue::Number(d.serial()));
        let w = new_file_cells(&c, "", d, "U");
        assert_eq!(w.iter().map(|x| x.col).collect::<Vec<_>>(), vec![4, 5]);
        let w = new_file_cells(&c, "v2", d, "U");
        assert_eq!(w[0], CellWrite { col: 3, value: CellValue::Text("v2".into()) });
        assert_eq!(clean_text("Tên", "  a \n b ", 10).unwrap(), "a b");
        assert!(clean_text("Tên", "abcdef", 3).is_err());
    }
}
