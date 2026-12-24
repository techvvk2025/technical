//! TASK-105: phần THUẦN của đồng bộ Google Sheet (không database, không mạng).
//! Ghép cột theo TÊN tiêu đề, đọc dòng, tạo dấu vân tay chống nhập lặp, so sánh với dữ liệu đang có.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use sha2::{Digest, Sha256};

use crate::api::validate::{check_code, check_name, check_optional};
pub use crate::api::sheet_sources::HeaderReport;
use crate::server::import::report::{Issue, IssueCode};
use crate::server::import::text::{clean, clean_opt, key, parse_frequency};
use crate::server::ma_thiet_bi::BangMa;
use crate::server::sheets::column_letter;

pub const LABEL_UNSET: &str = "Chưa đặt";
pub const LABEL_NA: &str = "Không áp dụng";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Equipment,
    MaintenanceLog,
    RepairLog,
}

impl Kind {
    /// Giá trị cột `kind` của bảng `sheet_sources`.
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "equipment" => Some(Kind::Equipment),
            "maintenance_log" => Some(Kind::MaintenanceLog),
            "repair_log" => Some(Kind::RepairLog),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Tần suất
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frequency {
    Months(i32),
    /// Sheet ghi "Không áp dụng".
    NotApplicable,
    /// Ô trống.
    Unset,
    /// Có chữ nhưng không hiểu được (ví dụ gõ nhầm). Giữ nguyên chữ gốc để báo cảnh báo.
    Unknown(String),
}

/// "12 tháng" và "1 năm" là một: luôn lưu dạng chuẩn (giống `canonical_frequency` của form thiết bị).
pub fn canonical_frequency(months: i32) -> String {
    if months % 12 == 0 {
        format!("{} năm", months / 12)
    } else {
        format!("{months} tháng")
    }
}

pub fn classify_frequency(raw: &str) -> Frequency {
    let c = clean(raw);
    if c.is_empty() {
        return Frequency::Unset;
    }
    if key(&c) == key(LABEL_NA) {
        return Frequency::NotApplicable;
    }
    if key(&c) == key(LABEL_UNSET) {
        return Frequency::Unset;
    }
    match parse_frequency(&c) {
        Some(m) => Frequency::Months(m),
        None => Frequency::Unknown(c),
    }
}

impl Frequency {
    /// (nhãn lưu trong `frequency_label`, số tháng lưu trong `frequency_months`).
    /// "Chưa đặt" và "Không áp dụng" đều có số tháng = NULL, nên không lên lịch bảo trì.
    pub fn label_and_months(&self) -> (String, Option<i32>) {
        match self {
            Frequency::Months(m) => (canonical_frequency(*m), Some(*m)),
            Frequency::NotApplicable => (LABEL_NA.to_string(), None),
            Frequency::Unset | Frequency::Unknown(_) => (LABEL_UNSET.to_string(), None),
        }
    }
}

/// Dùng cho form Sửa/Thêm thiết bị: nhận số tháng, "Không áp dụng" và "Chưa đặt".
/// `None` = không hiểu được.
pub fn frequency_from_label(label: &str) -> Option<(String, Option<i32>)> {
    match classify_frequency(label) {
        Frequency::Unknown(_) => None,
        // Ô trống không hợp lệ khi người dùng tự nhập trong form: bắt họ chọn.
        Frequency::Unset if clean(label).is_empty() => None,
        f => Some(f.label_and_months()),
    }
}

// ---------------------------------------------------------------------------
// Ngày, dấu vân tay
// ---------------------------------------------------------------------------

/// "23/12/2024", "5/1/2025", "2025-01-05" (+ giờ phía sau thì bỏ). Kiểu Việt Nam: ngày trước, tháng sau.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let first = s.split_whitespace().next()?;
    let parts: Vec<&str> = first.split(['/', '-', '.']).collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let (d, m, y): (u32, u32, i32) = if parts[0].len() == 4 {
        (parts[2].parse().ok()?, parts[1].parse().ok()?, parts[0].parse().ok()?)
    } else if parts[2].len() == 4 {
        (parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?)
    } else {
        return None;
    };
    if !(2000..=2100).contains(&y) {
        return None;
    }
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Dấu vân tay của một dòng: SHA-256 của các phần đã chuẩn hóa (không phân biệt hoa thường, bỏ khoảng trắng thừa).
pub fn fingerprint(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(key(p).as_bytes());
        h.update([0x1f]);
    }
    hex::encode(h.finalize())
}

/// Hai dòng giống hệt nhau trong cùng một sheet vẫn là hai dòng: thêm số thứ tự lần xuất hiện (`#1`, `#2`...).
/// Nhờ đó đồng bộ lại nhiều lần không nhân đôi dòng.
pub fn with_occurrence(fingerprints: Vec<String>) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    fingerprints
        .into_iter()
        .map(|fp| {
            let n = seen.entry(fp.clone()).and_modify(|n| *n += 1).or_insert(1);
            format!("{fp}#{n}")
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Ghép cột theo tên tiêu đề
// ---------------------------------------------------------------------------

struct FieldSpec {
    field: &'static str,
    /// Tên tiêu đề kỳ vọng trong sheet.
    header: &'static str,
    /// Cột phải có trong sheet (ô của từng dòng thì kiểm tra riêng).
    required: bool,
}

const fn f(field: &'static str, header: &'static str, required: bool) -> FieldSpec {
    FieldSpec { field, header, required }
}

const EQUIPMENT_FIELDS: &[FieldSpec] = &[
    f("code", "ID THIẾT BỊ", true),
    f("group", "NHÓM THIẾT BỊ", true),
    f("type_label", "LOẠI", false),
    f("device_code", "MÃ THIẾT BỊ", false),
    f("name", "TÊN THIẾT BỊ", true),
    f("location", "VỊ TRÍ", false),
    f("model_code", "MODEL", false),
    f("frequency", "TẦN SUẤT BẢO TRÌ", false),
];

const MAINTENANCE_FIELDS: &[FieldSpec] = &[
    f("date", "NGÀY BẢO TRÌ", true),
    f("code", "ID THIẾT BỊ", true),
    f("group", "NHÓM THIẾT BỊ", false),
    f("type_label", "LOẠI", false),
    f("name", "TÊN THIẾT BỊ", false),
    f("location", "VỊ TRÍ", false),
    f("form", "HÌNH THỨC", false),
    f("content", "NỘI DUNG BẢO TRÌ", false),
    f("image", "HÌNH ẢNH", false),
    f("performed_by", "NGƯỜI THỰC HIỆN", false),
    f("helper", "NGƯỜI HỖ TRỢ", false),
    f("note", "GHI CHÚ", false),
];

const REPAIR_FIELDS: &[FieldSpec] = &[
    f("recorded", "NGÀY GHI NHẬN", true),
    f("started", "NGÀY BẮT ĐẦU SỬA CHỮA", false),
    f("completed", "NGÀY HOÀN THÀNH SỬA CHỮA", false),
    f("code", "ID THIẾT BỊ", true),
    f("name", "TÊN THIẾT BỊ", true),
    f("location", "VỊ TRÍ", false),
    f("status", "TÌNH TRẠNG/ MÃ LỖI", true),
    f("cause", "NGUYÊN NHÂN", false),
    f("solution", "PHƯƠNG ÁN SỬA CHỮA", false),
    f("status_after", "TÌNH TRẠNG SAU SỬA CHỮA", false),
    f("entered_by", "NGƯỜI NHẬP", false),
    f("helper", "NGƯỜI HỖ TRỢ", false),
    f("note", "GHI CHÚ", false),
];

fn specs(kind: Kind) -> &'static [FieldSpec] {
    match kind {
        Kind::Equipment => EQUIPMENT_FIELDS,
        Kind::MaintenanceLog => MAINTENANCE_FIELDS,
        Kind::RepairLog => REPAIR_FIELDS,
    }
}

/// Tiêu đề cột mà đồng bộ kỳ vọng cho từng loại: (tên tiêu đề, bắt buộc). Dùng để đối chiếu
/// bảng hướng dẫn ở Quản trị › Nguồn dữ liệu (`huong_dan.rs`).
pub fn expected_headers(kind: Kind) -> Vec<(&'static str, bool)> {
    specs(kind).iter().map(|s| (s.header, s.required)).collect()
}

/// So tên tiêu đề: không phân biệt hoa thường và bỏ mọi khoảng trắng ("Tình Trạng/ Mã lỗi" = "TÌNH TRẠNG/MÃ LỖI").
pub fn norm_header(s: &str) -> String {
    key(s).chars().filter(|c| !c.is_whitespace()).collect()
}

/// Một cột đã ghép: trường của ứng dụng <-> cột trong sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnMatch {
    pub field: &'static str,
    /// Tên tiêu đề kỳ vọng.
    pub expected: &'static str,
    /// (vị trí cột bắt đầu từ 0, chữ cột, tiêu đề thật trong sheet); None = không thấy.
    pub found: Option<(usize, String, String)>,
}

#[derive(Clone, Debug)]
pub struct Mapping {
    pub matches: Vec<ColumnMatch>,
}

impl Mapping {
    pub(crate) fn idx(&self, field: &str) -> Option<usize> {
        self.matches.iter().find(|m| m.field == field).and_then(|m| m.found.as_ref().map(|(i, _, _)| *i))
    }

    /// A1 reference of `field` on sheet row `line` ("D37"); `None` if the column is not mapped.
    fn cell_ref(&self, field: &str, line: usize) -> Option<String> {
        self.matches
            .iter()
            .find(|m| m.field == field)
            .and_then(|m| m.found.as_ref().map(|(_, letter, _)| format!("{letter}{line}")))
    }
}

// ---------------------------------------------------------------------------
// Báo cáo khớp cột (TASK-182)
// ---------------------------------------------------------------------------

/// Lower-case, no diacritics, letters and digits only ("TÌNH TRẠNG/ MÃ LỖI" -> "tinhtrangmaloi").
fn fold(s: &str) -> String {
    use unicode_normalization::char::is_combining_mark;
    use unicode_normalization::UnicodeNormalization;
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| if c == 'đ' || c == 'Đ' { 'd' } else { c })
        .flat_map(|c| c.to_lowercase())
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn edit_distance(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The header cell (letter, title) that looks like the missing column `missing`, or `None` when unsure.
/// Similar = equal after folding, one contains the other (>= 3 chars), or edit distance <= 3 (names >= 8 chars).
pub fn near_match(missing: &str, candidates: &[(String, String)]) -> Option<(String, String)> {
    let target = fold(missing);
    if target.is_empty() {
        return None;
    }
    let tc: Vec<char> = target.chars().collect();
    let mut best: Option<(usize, &(String, String))> = None;
    for cand in candidates {
        let f = fold(&cand.1);
        if f.is_empty() {
            continue;
        }
        let score = if f == target {
            Some(0)
        } else if f.chars().count() >= 3 && (target.contains(&f) || f.contains(&target)) {
            Some(1)
        } else {
            let fc: Vec<char> = f.chars().collect();
            let d = edit_distance(&tc, &fc);
            (d <= 3 && tc.len().min(fc.len()) >= 8).then_some(1 + d)
        };
        if let Some(sc) = score {
            if best.is_none_or(|(b, _)| sc < b) {
                best = Some((sc, cand));
            }
        }
    }
    best.map(|(_, c)| c.clone())
}

/// How the header row matches what this kind of sheet needs (never fails; used for the "khớp cột" label).
pub fn header_report(kind: Kind, header: &[String]) -> HeaderReport {
    header_report_for(&expected_headers(kind), header)
}

/// So hàng tiêu đề với các cột cần có; `None` = không có hàng tiêu đề để so.
pub fn bao_cao_cot(can: &[(&'static str, bool)], rows: &[Vec<String>], header_row: i32) -> Option<HeaderReport> {
    split_header(rows, header_row).ok().map(|(h, _)| header_report_for(can, h))
}

/// Same for any list of (header name, required), e.g. the Năng Lượng files.
pub fn header_report_for(expected: &[(&'static str, bool)], header: &[String]) -> HeaderReport {
    let by_name: HashMap<String, usize> = {
        let mut m = HashMap::new();
        for (i, h) in header.iter().enumerate() {
            let k = norm_header(h);
            if !k.is_empty() {
                m.entry(k).or_insert(i);
            }
        }
        m
    };
    let mut used: HashSet<usize> = HashSet::new();
    let mut matched = 0;
    let mut missing_required = Vec::new();
    let mut missing_optional = Vec::new();
    for &(name, required) in expected {
        match by_name.get(&norm_header(name)) {
            Some(&i) => {
                matched += 1;
                used.insert(i);
            }
            None if required => missing_required.push(name.to_string()),
            None => missing_optional.push(name.to_string()),
        }
    }
    let read: Vec<(String, String)> = header
        .iter()
        .enumerate()
        .filter(|(_, h)| !clean(h).is_empty())
        .map(|(i, h)| (column_letter(i), clean(h)))
        .collect();
    // Only columns not already taken by an exact match can be a "close" candidate.
    let free: Vec<(String, String)> = header
        .iter()
        .enumerate()
        .filter(|(i, h)| !used.contains(i) && !clean(h).is_empty())
        .map(|(i, h)| (column_letter(i), clean(h)))
        .collect();
    let near = missing_required
        .iter()
        .filter_map(|m| near_match(m, &free).map(|(letter, title)| (m.clone(), letter, title)))
        .collect();
    HeaderReport { expected: expected.len(), matched, missing_required, missing_optional, read, near }
}

/// Why a sheet was refused before any row was read, for the stored problem list:
/// `(code, header report)` computed from the raw rows. `None` header = no header row to look at.
pub fn classify_refusal(kind: Kind, rows: &[Vec<String>], header_row: i32) -> (IssueCode, Option<HeaderReport>) {
    let Ok((header, _)) = split_header(rows, header_row) else {
        return (IssueCode::Other, None);
    };
    if kind == Kind::Equipment {
        let wrong: Vec<String> = NOT_EQUIPMENT_HEADERS.iter().map(|x| norm_header(x)).collect();
        if header.iter().any(|h| wrong.contains(&norm_header(h))) {
            return (IssueCode::WrongSheet, Some(header_report(kind, header)));
        }
    }
    let rep = header_report(kind, header);
    let code = if rep.missing_required.is_empty() { IssueCode::Other } else { IssueCode::MissingColumn };
    (code, Some(rep))
}

/// Header report for a sheet read, or `None` when there is no usable header row.
pub fn header_report_of(kind: Kind, rows: &[Vec<String>], header_row: i32) -> Option<HeaderReport> {
    let (header, _) = split_header(rows, header_row).ok()?;
    Some(header_report(kind, header))
}

/// Câu báo khi thiếu cột bắt buộc: tên các cột thiếu và các tiêu đề đang có.
pub fn missing_columns_text(missing: &[&str], header: &[String]) -> String {
    let have: Vec<String> = header.iter().map(|h| clean(h)).filter(|h| !h.is_empty()).collect();
    format!(
        "Không tìm thấy cột bắt buộc: {}. Các tiêu đề đang đọc được: {}",
        missing.join(", "),
        if have.is_empty() { "(không có)".to_string() } else { have.join(" | ") }
    )
}

/// Ghép cột theo tên tiêu đề. Thiếu cột bắt buộc thì trả lỗi liệt kê rõ các cột thiếu và các tiêu đề đang có.
pub fn map_columns(kind: Kind, header: &[String]) -> Result<Mapping, String> {
    let by_name: HashMap<String, usize> = {
        let mut m = HashMap::new();
        for (i, h) in header.iter().enumerate() {
            let k = norm_header(h);
            if !k.is_empty() {
                m.entry(k).or_insert(i);
            }
        }
        m
    };
    let mut matches = Vec::new();
    let mut missing: Vec<&str> = Vec::new();
    for s in specs(kind) {
        let found = by_name
            .get(&norm_header(s.header))
            .map(|&i| (i, column_letter(i), clean(&header[i])));
        if found.is_none() && s.required {
            missing.push(s.header);
        }
        matches.push(ColumnMatch { field: s.field, expected: s.header, found });
    }
    if !missing.is_empty() {
        return Err(missing_columns_text(&missing, header));
    }
    Ok(Mapping { matches })
}

/// Cột trong sheet có tiêu đề nhưng ứng dụng không có chỗ lưu: (chữ cột, tiêu đề, số ô có dữ liệu).
pub fn unsaved_columns(mapping: &Mapping, header: &[String], data: &[&Vec<String>]) -> Vec<(String, String, usize)> {
    let used: HashSet<usize> = mapping.matches.iter().filter_map(|m| m.found.as_ref().map(|(i, _, _)| *i)).collect();
    header
        .iter()
        .enumerate()
        .filter(|(i, h)| !used.contains(i) && !clean(h).is_empty())
        .map(|(i, h)| {
            let n = data.iter().filter(|r| !cell(r, i).is_empty()).count();
            (column_letter(i), clean(h), n)
        })
        .collect()
}

fn cell(row: &[String], i: usize) -> String {
    row.get(i).map(|s| clean(s)).unwrap_or_default()
}

fn opt(row: &[String], mapping: &Mapping, field: &str) -> Option<String> {
    mapping.idx(field).and_then(|i| clean_opt(row.get(i).map(String::as_str).unwrap_or("")))
}

fn text(row: &[String], mapping: &Mapping, field: &str) -> String {
    mapping.idx(field).map(|i| cell(row, i)).unwrap_or_default()
}

fn is_blank_row(row: &[String]) -> bool {
    row.iter().all(|c| c.trim().is_empty())
}

/// Tách hàng tiêu đề khỏi dữ liệu. `header_row` tính từ 1.
pub fn split_header(rows: &[Vec<String>], header_row: i32) -> Result<(&[String], &[Vec<String>]), String> {
    if header_row < 1 {
        return Err("Đồng bộ ghép cột theo tên tiêu đề nên cần hàng tiêu đề (đặt từ 1 trở lên trong phần Sửa nguồn).".to_string());
    }
    let n = header_row as usize;
    match rows.get(n - 1) {
        Some(h) => Ok((h.as_slice(), &rows[n..])),
        None => Err(format!("Sheet không có dòng {n} để làm hàng tiêu đề.")),
    }
}

// ---------------------------------------------------------------------------
// Danh sách thiết bị
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct EquipmentRow {
    pub line: usize,
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: Option<String>,
    pub device_code: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency: Frequency,
}

#[derive(Debug)]
pub struct Parsed<T> {
    pub mapping: Mapping,
    pub rows: Vec<T>,
    pub issues: Vec<Issue>,
    /// Số dòng có dữ liệu (kể cả dòng bị bỏ qua vì lỗi).
    pub total_rows: usize,
    pub blank_rows: usize,
    pub unsaved: Vec<(String, String, usize)>,
    /// ID thiết bị trùng nhau trên Sheet (dạng `key`): không dòng nào được nhận.
    pub trung: HashSet<String>,
}

fn missing_optional_columns(mapping: &Mapping, issues: &mut Vec<Issue>) {
    for m in &mapping.matches {
        if m.found.is_none() {
            issues.push(
                Issue::warning(0, format!("Không thấy cột \"{}\" trong sheet: trường này sẽ để trống", m.expected))
                    .with_code(IssueCode::MissingColumn),
            );
        }
    }
}

/// Headers that only appear in maintenance-log / repair-log sheets. Seeing one in an equipment source
/// almost certainly means the wrong Sheet ID/tab was configured (TASK-110 QA-1-06).
const NOT_EQUIPMENT_HEADERS: &[&str] = &["NGÀY BẢO TRÌ", "NỘI DUNG BẢO TRÌ", "NGÀY GHI NHẬN", "TÌNH TRẠNG/ MÃ LỖI"];

/// Minimum number of ID-matched equipment before "too many edits" needs a human confirmation.
pub const MASS_MIN_MATCHED: usize = 10;
/// Minimum number of active equipment before "too many additions" needs a human confirmation.
pub const MASS_MIN_EXISTING: usize = 20;

/// Why this run needs a human confirmation, or None. Thresholds: PRD TASK-112 §7 Q1.
pub fn mass_change_reason(existing_active: usize, matched: usize, updated: usize, inserted: usize) -> Option<String> {
    let mut why = Vec::new();
    if matched >= MASS_MIN_MATCHED && updated * 2 > matched {
        why.push(format!("sẽ sửa {updated}/{matched} thiết bị trùng ID (hơn 50 %)"));
    }
    if existing_active >= MASS_MIN_EXISTING && inserted * 2 > existing_active {
        why.push(format!("sẽ thêm {inserted} thiết bị mới trong khi ứng dụng đang có {existing_active} (hơn 50 %)"));
    }
    (!why.is_empty()).then(|| format!("Thay đổi lớn: {}.", why.join("; ")))
}

/// SHA-256 (hex) of the sheet data a sync works on. Trailing blank cells/rows are ignored so that
/// adding empty rows at the bottom does not change the hash.
pub fn data_hash(rows: &[Vec<String>], header_row: i32) -> String {
    let mut h = Sha256::new();
    h.update(header_row.to_string().as_bytes());
    let last = rows.iter().rposition(|r| r.iter().any(|c| !c.trim().is_empty())).map_or(0, |i| i + 1);
    for row in &rows[..last] {
        let end = row.iter().rposition(|c| !c.trim().is_empty()).map_or(0, |i| i + 1);
        h.update([0x1e]);
        for cell in &row[..end] {
            h.update(clean(cell).as_bytes());
            h.update([0x1f]);
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// ID xuất hiện ở từ hai dòng trở lên -> vị trí các dòng đó (tính từ dòng dữ liệu đầu).
fn trung_id(data: &[Vec<String>], mapping: &Mapping, ma: &BangMa) -> HashMap<String, Vec<usize>> {
    let mut v: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, row) in data.iter().enumerate() {
        let k = key(&ma.nay(&text(row, mapping, "code")));
        if !k.is_empty() {
            v.entry(k).or_default().push(i);
        }
    }
    v.retain(|_, ds| ds.len() > 1);
    v
}

pub fn parse_equipment(rows: &[Vec<String>], header_row: i32, ma: &BangMa) -> Result<Parsed<EquipmentRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let wrong: Vec<String> = NOT_EQUIPMENT_HEADERS.iter().map(|x| norm_header(x)).collect();
    if let Some((i, h)) = header.iter().enumerate().find(|(_, h)| wrong.contains(&norm_header(h))) {
        return Err(format!(
            "Sheet này có cột \"{}\" (cột {}), giống sheet Lịch sử bảo trì hoặc Sửa chữa, không phải Danh sách thiết bị. Kiểm tra lại Sheet ID và tên tab của nguồn. Chưa ghi gì.",
            clean(h),
            column_letter(i)
        ));
    }
    let mapping = map_columns(Kind::Equipment, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out: Vec<EquipmentRow> = Vec::new();
    // Người dùng chốt 3a (19/12/2026): hai dòng trùng ID thì không nhận dòng nào, báo admin
    let trung = trung_id(data, &mapping, ma);
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let code = text(row, &mapping, "code");
        let name = text(row, &mapping, "name");
        let group = text(row, &mapping, "group");
        let mut missing = Vec::new();
        let mut first_missing: Option<(&str, IssueCode)> = None;
        if code.is_empty() {
            missing.push("ID THIẾT BỊ");
            first_missing.get_or_insert(("code", IssueCode::MissingId));
        }
        if name.is_empty() {
            missing.push("TÊN THIẾT BỊ");
            first_missing.get_or_insert(("name", IssueCode::MissingValue));
        }
        if group.is_empty() {
            missing.push("NHÓM THIẾT BỊ");
            first_missing.get_or_insert(("group", IssueCode::MissingValue));
        }
        if let Some((field, why)) = first_missing {
            issues.push(
                Issue::error(line, format!("Thiếu {}: dòng này không được đồng bộ", missing.join(", ")))
                    .at(mapping.cell_ref(field, line), "")
                    .with_code(why),
            );
            continue;
        }
        // Same rules as the add-equipment form (server/equipment.rs::normalize): upper-case code, name, lengths.
        // ID cũ của thiết bị đã đổi ID: về ID đang dùng
        let code = ma.nay(&code.to_uppercase());
        if let Err(m) = check_code(&code) {
            issues.push(
                Issue::error(line, format!("{code}: {m} Dòng này không được đồng bộ."))
                    .at(mapping.cell_ref("code", line), text(row, &mapping, "code"))
                    .with_code(IssueCode::CodeFormat),
            );
            continue;
        }
        if let Err(m) = check_name(&name) {
            issues.push(
                Issue::error(line, format!("{code}: {m} Dòng này không được đồng bộ."))
                    .at(mapping.cell_ref("name", line), name.clone()),
            );
            continue;
        }
        let location = opt(row, &mapping, "location");
        let model_code = opt(row, &mapping, "model_code");
        if let Err(m) = check_optional("Vị trí", location.as_deref(), 200)
            .and_then(|_| check_optional("Mã tài sản", model_code.as_deref(), 100))
        {
            issues.push(Issue::error(line, format!("{code}: {m} Dòng này không được đồng bộ.")));
            continue;
        }
        if let Some(vi_tri) = trung.get(&key(&code)) {
            let khac: Vec<String> = vi_tri.iter().map(|v| header_row as usize + 1 + v).filter(|l| *l != line).map(|l| l.to_string()).collect();
            issues.push(
                Issue::warning(line, format!("{code}: trùng ID với dòng {}, không nhận các dòng trùng (dữ liệu trong ứng dụng giữ nguyên)", khac.join(", ")))
                    .at(mapping.cell_ref("code", line), code.clone())
                    .with_code(IssueCode::Duplicate),
            );
            continue;
        }
        let frequency = classify_frequency(&text(row, &mapping, "frequency"));
        if let Frequency::Unknown(raw) = &frequency {
            issues.push(
                Issue::warning(
                    line,
                    format!("{code}: không hiểu tần suất \"{raw}\", sẽ ghi \"{LABEL_UNSET}\" (sửa lại trong sheet hoặc trong ứng dụng)"),
                )
                .at(mapping.cell_ref("frequency", line), raw.clone())
                .with_code(IssueCode::BadFrequency),
            );
        }
        out.push(EquipmentRow {
            line,
            code,
            name,
            group,
            type_label: opt(row, &mapping, "type_label"),
            device_code: opt(row, &mapping, "device_code"),
            location,
            model_code,
            frequency,
        });
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved, trung: trung.into_keys().collect() })
}

/// Thiết bị đang có trong ứng dụng (chưa bị ẩn).
#[derive(Clone, Debug, PartialEq)]
pub struct ExistingEquipment {
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: Option<String>,
    pub device_code: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency_label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldChange {
    /// Khóa dùng trong nhật ký (cùng tên với `Snapshot::json` của trang Thiết bị).
    pub key: &'static str,
    /// Tên tiếng Việt để hiển thị.
    pub field: &'static str,
    pub before: Option<String>,
    pub after: Option<String>,
}

fn differs(a: &Option<String>, b: &Option<String>) -> bool {
    a.as_deref().map(clean).filter(|s| !s.is_empty()) != b.as_deref().map(clean).filter(|s| !s.is_empty())
}

/// Quy tắc 3: sheet thắng với tên, nhóm, loại, vị trí. Mã thiết bị (cột D) và model chỉ ghi đè khi sheet có dữ liệu,
/// để ô trống trong sheet không xóa mất giá trị đã nhập trong ứng dụng. KHÔNG đụng tới tần suất.
pub fn diff_equipment(existing: &ExistingEquipment, row: &EquipmentRow) -> Vec<FieldChange> {
    let mut v = Vec::new();
    if clean(&existing.name) != clean(&row.name) {
        v.push(FieldChange { key: "name", field: "tên", before: Some(existing.name.clone()), after: Some(row.name.clone()) });
    }
    // Nhóm so không phân biệt hoa thường (tên nhóm là duy nhất theo chữ viết, nhưng "Âm thanh" và "ÂM THANH" là một nhóm).
    if key(&existing.group) != key(&row.group) {
        v.push(FieldChange { key: "group", field: "nhóm", before: Some(existing.group.clone()), after: Some(row.group.clone()) });
    }
    if differs(&existing.type_label, &row.type_label) {
        v.push(FieldChange { key: "type_label", field: "loại", before: existing.type_label.clone(), after: row.type_label.clone() });
    }
    if differs(&existing.location, &row.location) {
        v.push(FieldChange { key: "location", field: "vị trí", before: existing.location.clone(), after: row.location.clone() });
    }
    if row.device_code.is_some() && differs(&existing.device_code, &row.device_code) {
        v.push(FieldChange { key: "device_code", field: "mã thiết bị (cột D)", before: existing.device_code.clone(), after: row.device_code.clone() });
    }
    if row.model_code.is_some() && differs(&existing.model_code, &row.model_code) {
        v.push(FieldChange { key: "model_code", field: "model", before: existing.model_code.clone(), after: row.model_code.clone() });
    }
    v
}

#[derive(Debug, Default)]
pub struct EquipmentPlan {
    /// Chỉ số trong `rows` của thiết bị mới.
    pub inserts: Vec<usize>,
    /// (chỉ số trong `rows`, các trường đổi).
    pub updates: Vec<(usize, Vec<FieldChange>)>,
    pub unchanged: usize,
    /// Mã thiết bị có trong ứng dụng nhưng không có trong sheet (quy tắc 4: giữ nguyên, chỉ liệt kê).
    pub not_in_sheet: Vec<String>,
    pub issues: Vec<Issue>,
    /// Codes that exist only as hidden equipment: skipped, never re-created (PRD TASK-105 R12).
    pub skipped_hidden: usize,
}

pub fn plan_equipment(
    existing: &[ExistingEquipment],
    hidden_codes: &HashSet<String>,
    rows: &[EquipmentRow],
) -> EquipmentPlan {
    let by_key: HashMap<String, &ExistingEquipment> = existing.iter().map(|e| (key(&e.code), e)).collect();
    let mut plan = EquipmentPlan::default();
    let mut in_sheet: HashSet<String> = HashSet::new();
    for (i, r) in rows.iter().enumerate() {
        let k = key(&r.code);
        in_sheet.insert(k.clone());
        match by_key.get(&k) {
            None => {
                if hidden_codes.contains(&k) {
                    plan.skipped_hidden += 1;
                    plan.issues.push(
                        Issue::warning(
                            r.line,
                            format!(
                                "{}: thiết bị này đang ẩn trong ứng dụng nên bị bỏ qua (không tạo lại). Muốn dùng lại mã này thì đổi ID trong sheet hoặc nhờ quản trị khôi phục.",
                                r.code
                            ),
                        )
                        .with_code(IssueCode::HiddenEquipment),
                    );
                    continue; // never push to inserts
                }
                plan.inserts.push(i);
            }
            Some(e) => {
                let changes = diff_equipment(e, r);
                let (sheet_label, _) = r.frequency.label_and_months();
                if clean(&e.frequency_label) != clean(&sheet_label) && !matches!(r.frequency, Frequency::Unknown(_)) {
                    plan.issues.push(Issue::info(
                        r.line,
                        format!(
                            "{}: tần suất trong sheet (\"{sheet_label}\") khác ứng dụng (\"{}\"); giữ nguyên tần suất trong ứng dụng",
                            r.code, e.frequency_label
                        ),
                    ));
                }
                if changes.is_empty() {
                    plan.unchanged += 1;
                } else {
                    plan.updates.push((i, changes));
                }
            }
        }
    }
    plan.not_in_sheet = existing
        .iter()
        .filter(|e| !in_sheet.contains(&key(&e.code)))
        .map(|e| e.code.clone())
        .collect();
    plan.not_in_sheet.sort();
    plan
}

// ---------------------------------------------------------------------------
// Lịch sử bảo trì
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct MaintenanceRow {
    pub line: usize,
    pub date: NaiveDate,
    pub code: String,
    pub group: Option<String>,
    pub type_label: Option<String>,
    pub name: Option<String>,
    pub location: Option<String>,
    pub form: Option<String>,
    pub content: Option<String>,
    pub image: Option<String>,
    pub performed_by: Option<String>,
    pub helper: Option<String>,
    pub note: Option<String>,
    /// Đã kèm số lần xuất hiện.
    pub fingerprint: String,
}

pub fn parse_maintenance(rows: &[Vec<String>], header_row: i32, ma: &BangMa) -> Result<Parsed<MaintenanceRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let mapping = map_columns(Kind::MaintenanceLog, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out = Vec::new();
    let mut base_fps = Vec::new();
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let code = text(row, &mapping, "code");
        let raw_date = text(row, &mapping, "date");
        let Some(date) = parse_date(&raw_date) else {
            let why = if raw_date.is_empty() { "thiếu NGÀY BẢO TRÌ".to_string() } else { format!("không đọc được ngày \"{raw_date}\"") };
            issues.push(
                Issue::error(line, format!("{why}: dòng này không được đồng bộ"))
                    .at(mapping.cell_ref("date", line), raw_date.clone())
                    .with_code(if raw_date.is_empty() { IssueCode::MissingValue } else { IssueCode::BadDate }),
            );
            continue;
        };
        if code.is_empty() {
            issues.push(
                Issue::error(line, "Thiếu ID THIẾT BỊ: dòng này không được đồng bộ")
                    .at(mapping.cell_ref("code", line), "")
                    .with_code(IssueCode::MissingId),
            );
            continue;
        }
        let form = opt(row, &mapping, "form");
        let content = opt(row, &mapping, "content");
        // Dấu vân tay lịch sử bảo trì: ngày, ID, hình thức, nội dung (đề xuất của tôi, chưa được người dùng chốt riêng).
        base_fps.push(fingerprint(&[
            &date.format("%Y-%m-%d").to_string(),
            ma.goc(&code),
            form.as_deref().unwrap_or(""),
            content.as_deref().unwrap_or(""),
        ]));
        out.push(MaintenanceRow {
            line,
            date,
            code: ma.nay(&code),
            group: opt(row, &mapping, "group"),
            type_label: opt(row, &mapping, "type_label"),
            name: opt(row, &mapping, "name"),
            location: opt(row, &mapping, "location"),
            form,
            content,
            image: opt(row, &mapping, "image"),
            performed_by: opt(row, &mapping, "performed_by"),
            helper: opt(row, &mapping, "helper"),
            note: opt(row, &mapping, "note"),
            fingerprint: String::new(),
        });
    }
    for (r, fp) in out.iter_mut().zip(with_occurrence(base_fps)) {
        r.fingerprint = fp;
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved, trung: HashSet::new() })
}

// ---------------------------------------------------------------------------
// Sửa chữa
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct RepairRow {
    pub line: usize,
    pub recorded: NaiveDate,
    pub started: Option<NaiveDate>,
    pub completed: Option<NaiveDate>,
    /// Có thể trống (sự cố không gắn với thiết bị nào).
    pub code: Option<String>,
    /// Cột E: tên thiết bị, hoặc mô tả sự cố khi không có ID.
    pub name: String,
    pub location: Option<String>,
    pub status: String,
    pub cause: Option<String>,
    pub solution: Option<String>,
    pub status_after: Option<String>,
    pub entered_by: Option<String>,
    pub helper: Option<String>,
    pub note: Option<String>,
    pub fingerprint: String,
}

/// Các cột tiến độ được cập nhật khi dòng đã có: ngày bắt đầu (B), ngày hoàn thành (C), nguyên nhân (H),
/// phương án (I), tình trạng sau sửa chữa (J).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairProgress {
    pub started: Option<NaiveDate>,
    pub completed: Option<NaiveDate>,
    pub cause: Option<String>,
    pub solution: Option<String>,
    pub status_after: Option<String>,
}

impl RepairRow {
    pub fn progress(&self) -> RepairProgress {
        RepairProgress {
            started: self.started,
            completed: self.completed,
            cause: self.cause.clone(),
            solution: self.solution.clone(),
            status_after: self.status_after.clone(),
        }
    }
}

fn opt_date(row: &[String], mapping: &Mapping, field: &str, line: usize, issues: &mut Vec<Issue>) -> Option<NaiveDate> {
    let raw = text(row, mapping, field);
    if raw.is_empty() {
        return None;
    }
    let d = parse_date(&raw);
    if d.is_none() {
        issues.push(
            Issue::warning(line, format!("không đọc được ngày \"{raw}\" (cột {field}), để trống"))
                .at(mapping.cell_ref(field, line), raw.clone())
                .with_code(IssueCode::BadDate),
        );
    }
    d
}

pub fn parse_repairs(rows: &[Vec<String>], header_row: i32, ma: &BangMa) -> Result<Parsed<RepairRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let mapping = map_columns(Kind::RepairLog, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out = Vec::new();
    let mut base_fps = Vec::new();
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let raw_date = text(row, &mapping, "recorded");
        let Some(recorded) = parse_date(&raw_date) else {
            let why = if raw_date.is_empty() { "thiếu NGÀY GHI NHẬN".to_string() } else { format!("không đọc được ngày \"{raw_date}\"") };
            issues.push(
                Issue::error(line, format!("{why}: dòng này không được đồng bộ"))
                    .at(mapping.cell_ref("recorded", line), raw_date.clone())
                    .with_code(if raw_date.is_empty() { IssueCode::MissingValue } else { IssueCode::BadDate }),
            );
            continue;
        };
        let code = opt(row, &mapping, "code");
        let name = text(row, &mapping, "name");
        let status = text(row, &mapping, "status");
        if code.is_none() {
            issues.push(Issue::info(line, format!("Không có ID thiết bị (\"{name}\"): vẫn đồng bộ, hiển thị theo cột TÊN THIẾT BỊ")));
        }
        let started = opt_date(row, &mapping, "started", line, &mut issues);
        let completed = opt_date(row, &mapping, "completed", line, &mut issues);
        // Dấu vân tay sửa chữa (đã chốt): chỉ các cột ổn định A (ngày ghi nhận), D (ID), E (tên), G (tình trạng/mã lỗi).
        // KHÔNG dùng ngày bắt đầu/hoàn thành vì các ô này được điền dần.
        base_fps.push(fingerprint(&[
            &recorded.format("%Y-%m-%d").to_string(),
            ma.goc(code.as_deref().unwrap_or("")),
            &name,
            &status,
        ]));
        out.push(RepairRow {
            line,
            recorded,
            started,
            completed,
            code: code.map(|c| ma.nay(&c)),
            name,
            location: opt(row, &mapping, "location"),
            status,
            cause: opt(row, &mapping, "cause"),
            solution: opt(row, &mapping, "solution"),
            status_after: opt(row, &mapping, "status_after"),
            entered_by: opt(row, &mapping, "entered_by"),
            helper: opt(row, &mapping, "helper"),
            note: opt(row, &mapping, "note"),
            fingerprint: String::new(),
        });
    }
    for (r, fp) in out.iter_mut().zip(with_occurrence(base_fps)) {
        r.fingerprint = fp;
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved, trung: HashSet::new() })
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RepairPlan {
    pub inserts: Vec<usize>,
    /// Dòng đã có nhưng cột tiến độ khác sheet.
    pub updates: Vec<usize>,
    pub unchanged: usize,
}

pub fn plan_repairs(existing: &HashMap<String, RepairProgress>, rows: &[RepairRow]) -> RepairPlan {
    let mut p = RepairPlan::default();
    for (i, r) in rows.iter().enumerate() {
        match existing.get(&r.fingerprint) {
            None => p.inserts.push(i),
            Some(old) if *old != r.progress() => p.updates.push(i),
            Some(_) => p.unchanged += 1,
        }
    }
    p
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MaintenancePlan {
    pub inserts: Vec<usize>,
    pub unchanged: usize,
}

pub fn plan_maintenance(existing: &HashSet<String>, rows: &[MaintenanceRow]) -> MaintenancePlan {
    let mut p = MaintenancePlan::default();
    for (i, r) in rows.iter().enumerate() {
        if existing.contains(&r.fingerprint) {
            p.unchanged += 1;
        } else {
            p.inserts.push(i);
        }
    }
    p
}

// ---------------------------------------------------------------------------
// ID lạ (quy tắc 8)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownId {
    pub code: String,
    pub name: Option<String>,
    pub location: Option<String>,
    pub rows: usize,
}

/// ID có trong lịch sử bảo trì/sửa chữa mà chưa có trong danh sách thiết bị. `known` là các mã đã qua `key()`.
pub fn unknown_ids<'a>(
    known: &HashSet<String>,
    entries: impl Iterator<Item = (&'a str, Option<&'a str>, Option<&'a str>)>,
) -> Vec<UnknownId> {
    let mut order: Vec<String> = Vec::new();
    let mut map: HashMap<String, UnknownId> = HashMap::new();
    for (code, name, location) in entries {
        let k = key(code);
        if k.is_empty() || known.contains(&k) {
            continue;
        }
        let e = map.entry(k.clone()).or_insert_with(|| {
            order.push(k.clone());
            UnknownId { code: clean(code), name: None, location: None, rows: 0 }
        });
        e.rows += 1;
        if e.name.is_none() {
            e.name = name.and_then(clean_opt);
        }
        if e.location.is_none() {
            e.location = location.and_then(clean_opt);
        }
    }
    order.into_iter().filter_map(|k| map.remove(&k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn equipment_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "MÃ THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "NCC BẢO TRÌ", "NĂM SẢN XUẤT", "HẠN BẢO HÀNH", "HÌNH THỨC", "TẦN SUẤT BẢO TRÌ", "TÌNH TRẠNG"]),
            r(&["A0001", "ÂM THANH", "AMPLY", "TOA .01", "AMPLIER TOA", "LOBBY", "", "", "", "", "", "Không áp dụng"]),
            r(&["A0002", "ÂM THANH", "AMPLY", "TOA .01", "AMPLIER TOA", "FOYER FELIX", "", "", "", "", "", ""]),
            r(&["", "", "", "", "", ""]),
            r(&["A0003", "ÂM THANH", "AMPLY", "JBL .01", "Amply CSMA-2120", "MỞ NHẠC BACKGROUND", "", "Cty X", "", "", "", "6 tháng", "Tốt"]),
        ]
    }

    #[test]
    fn date_formats() {
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd);
        assert_eq!(parse_date("23/12/2024"), d(2024, 12, 23));
        assert_eq!(parse_date("5/1/2025"), d(2025, 1, 5));
        assert_eq!(parse_date("05/01/2025 08:30"), d(2025, 1, 5));
        assert_eq!(parse_date("2025-01-05"), d(2025, 1, 5));
        assert_eq!(parse_date("31/02/2025"), None);
        assert_eq!(parse_date("5/1/25"), None);
        assert_eq!(parse_date("hello"), None);
        assert_eq!(parse_date(""), None);
        assert_eq!(parse_date("1/2"), None);
    }

    #[test]
    fn frequency_rules() {
        assert_eq!(classify_frequency("6 tháng"), Frequency::Months(6));
        assert_eq!(classify_frequency("12 tháng").label_and_months(), ("1 năm".to_string(), Some(12)));
        assert_eq!(classify_frequency("Không áp dụng").label_and_months(), ("Không áp dụng".to_string(), None));
        assert_eq!(classify_frequency("KHÔNG ÁP DỤNG"), Frequency::NotApplicable);
        assert_eq!(classify_frequency("").label_and_months(), ("Chưa đặt".to_string(), None));
        assert_eq!(classify_frequency("  ").label_and_months(), ("Chưa đặt".to_string(), None));
        let f = classify_frequency("hàng quý");
        assert_eq!(f, Frequency::Unknown("hàng quý".to_string()));
        assert_eq!(f.label_and_months(), ("Chưa đặt".to_string(), None)); // và có cảnh báo khi đọc dòng
        // Form thiết bị: nhận 2 nhãn mới, vẫn từ chối chữ lạ và ô trống
        assert_eq!(frequency_from_label("Chưa đặt"), Some(("Chưa đặt".to_string(), None)));
        assert_eq!(frequency_from_label("Không áp dụng"), Some(("Không áp dụng".to_string(), None)));
        assert_eq!(frequency_from_label("3 Tháng"), Some(("3 tháng".to_string(), Some(3))));
        assert_eq!(frequency_from_label("7 ngày"), None);
        assert_eq!(frequency_from_label(""), None);
    }

    #[test]
    fn fingerprints_ignore_case_spacing_and_count_repeats() {
        assert_eq!(fingerprint(&["a", " B  c "]), fingerprint(&["A", "b c"]));
        assert_ne!(fingerprint(&["a", "b"]), fingerprint(&["ab", ""]));
        let fps = with_occurrence(vec!["x".into(), "y".into(), "x".into()]);
        assert_eq!(fps, vec!["x#1", "y#1", "x#2"]);
    }

    #[test]
    fn maps_columns_by_name_not_letter() {
        // Tiêu đề bị đảo thứ tự: vẫn ghép đúng
        let header = r(&["TÊN THIẾT BỊ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "TẦN SUẤT BẢO TRÌ"]);
        let m = map_columns(Kind::Equipment, &header).unwrap();
        assert_eq!(m.idx("code"), Some(1));
        assert_eq!(m.idx("name"), Some(0));
        assert_eq!(m.idx("model_code"), None);
        let err = map_columns(Kind::Equipment, &r(&["ID THIẾT BỊ", "TÊN"])).unwrap_err();
        assert!(err.contains("NHÓM THIẾT BỊ") && err.contains("TÊN THIẾT BỊ"), "{err}");
        // "Tình Trạng/ Mã lỗi" của sheet sửa chữa khớp dù khác hoa thường và khoảng trắng
        let h = r(&["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "Tình Trạng/ Mã lỗi"]);
        assert!(map_columns(Kind::RepairLog, &h).is_ok());
        let h2 = r(&["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "tình trạng/mã lỗi"]);
        assert!(map_columns(Kind::RepairLog, &h2).is_ok());
    }

    #[test]
    fn parses_equipment_sheet_like_the_screenshot() {
        let p = parse_equipment(&equipment_sheet(), 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.blank_rows, 1);
        let a1 = &p.rows[0];
        assert_eq!((a1.code.as_str(), a1.group.as_str()), ("A0001", "ÂM THANH"));
        assert_eq!(a1.type_label.as_deref(), Some("AMPLY"));
        assert_eq!(a1.device_code.as_deref(), Some("TOA .01"));
        assert_eq!(a1.model_code, None); // cột MODEL trống
        assert_eq!(a1.frequency, Frequency::NotApplicable);
        assert_eq!(p.rows[1].frequency, Frequency::Unset);
        assert_eq!(p.rows[2].frequency, Frequency::Months(6));
        // Cột không có chỗ lưu được liệt kê kèm số ô có dữ liệu
        let un: Vec<_> = p.unsaved.iter().map(|(l, h, n)| (l.as_str(), h.as_str(), *n)).collect();
        assert!(un.contains(&("H", "NCC BẢO TRÌ", 1)), "{un:?}");
        assert!(un.contains(&("M", "TÌNH TRẠNG", 1)), "{un:?}");
        assert!(un.contains(&("I", "NĂM SẢN XUẤT", 0)));
        assert!(!un.iter().any(|(l, _, _)| *l == "G"), "MODEL phải được lưu, không nằm trong danh sách bỏ qua");
        assert!(p.issues.is_empty(), "{:?}", p.issues);
    }

    #[test]
    fn equipment_row_errors_duplicates_and_odd_frequency() {
        let mut rows = equipment_sheet();
        rows.push(r(&["A0001", "ÂM THANH", "", "", "Trùng", "", "", "", "", "", "", "3 tháng"]));
        rows.push(r(&["A0009", "", "", "", "Thiếu nhóm"]));
        rows.push(r(&["A0010", "NƯỚC", "", "", "Bơm", "", "", "", "", "", "", "hàng quý"]));
        let p = parse_equipment(&rows, 1, &BangMa::default()).unwrap();
        let msgs: Vec<String> = p.issues.iter().map(|i| format!("{:?}:{}:{}", i.severity, i.line, i.message)).collect();
        assert!(msgs.iter().any(|m| m.starts_with("Warning:6:") && m.contains("trùng ID")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.starts_with("Error:7:") && m.contains("NHÓM THIẾT BỊ")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.starts_with("Warning:8:") && m.contains("hàng quý")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.starts_with("Warning:2:") && m.contains("trùng ID với dòng 6")), "{msgs:?}");
        assert_eq!(p.rows.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(), ["A0002", "A0003", "A0010"], "3a: không nhận cả hai dòng trùng");
        assert!(p.trung.contains(&key("A0001")));
        assert!(parse_equipment(&equipment_sheet(), 0, &BangMa::default()).is_err());
        assert!(parse_equipment(&equipment_sheet(), 40, &BangMa::default()).is_err());
    }

    fn existing(code: &str) -> ExistingEquipment {
        ExistingEquipment {
            code: code.into(),
            name: "AMPLIER TOA".into(),
            group: "Âm thanh".into(),
            type_label: Some("AMPLY".into()),
            device_code: None,
            location: Some("LOBBY".into()),
            model_code: Some("M-1".into()),
            frequency_label: "6 tháng".into(),
        }
    }

    #[test]
    fn diff_follows_rule_3() {
        let p = parse_equipment(&equipment_sheet(), 1, &BangMa::default()).unwrap();
        let sheet = &p.rows[0]; // A0001
        let d = diff_equipment(&existing("A0001"), sheet);
        let fields: Vec<&str> = d.iter().map(|c| c.field).collect();
        // Nhóm "Âm thanh" và "ÂM THANH" là một: không đổi. Model trống trong sheet: không xóa model trong app.
        assert_eq!(fields, vec!["mã thiết bị (cột D)"], "{d:?}");
        // Vị trí khác -> sheet thắng
        let mut e = existing("A0001");
        e.location = Some("Sảnh".into());
        e.name = "Tên cũ".into();
        let f: Vec<&str> = diff_equipment(&e, sheet).iter().map(|c| c.field).collect();
        assert_eq!(f, vec!["tên", "vị trí", "mã thiết bị (cột D)"]);
        // Sheet để trống vị trí -> sheet thắng (xóa vị trí trong app), có ghi nhật ký trước/sau
        let mut blank_loc = sheet.clone();
        blank_loc.location = None;
        let c = diff_equipment(&existing("A0001"), &blank_loc);
        assert!(c.iter().any(|c| c.field == "vị trí" && c.before.as_deref() == Some("LOBBY") && c.after.is_none()));
        // Tần suất không bao giờ nằm trong diff
        assert!(!c.iter().any(|c| c.field.contains("tần suất")));
    }

    #[test]
    fn plan_lists_new_changed_unchanged_and_missing() {
        let p = parse_equipment(&equipment_sheet(), 1, &BangMa::default()).unwrap();
        let mut a1 = existing("a0001"); // khác hoa thường vẫn là một thiết bị
        a1.device_code = Some("TOA .01".into());
        let a2 = ExistingEquipment { location: Some("Cũ".into()), device_code: Some("TOA .01".into()), ..existing("A0002") };
        let old = ExistingEquipment { code: "Z9".into(), ..existing("Z9") };
        let hidden: HashSet<String> = [key("A0003")].into_iter().collect();
        let plan = plan_equipment(&[a1, a2, old], &hidden, &p.rows);
        assert_eq!(plan.unchanged, 1);
        assert_eq!(plan.updates.len(), 1);
        assert_eq!(plan.updates[0].0, 1);
        // A0003 only exists hidden: skipped, never re-created
        assert!(plan.inserts.is_empty(), "{:?}", plan.inserts);
        assert_eq!(plan.skipped_hidden, 1);
        assert_eq!(plan.not_in_sheet, vec!["Z9".to_string()]);
        // Cảnh báo thiết bị đang ẩn, và ghi chú tần suất khác nhau (A0001: app "6 tháng", sheet "Không áp dụng")
        let msgs: Vec<&str> = plan.issues.iter().map(|i| i.message.as_str()).collect();
        assert!(msgs.iter().any(|m| m.contains("đang ẩn") && m.contains("bỏ qua")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("giữ nguyên tần suất")), "{msgs:?}");
    }

    #[test]
    fn wrong_sheet_type_is_rejected() {
        let mut rows = equipment_sheet();
        rows[0].push(" ngày  bảo trì ".into());
        let e = parse_equipment(&rows, 1, &BangMa::default()).unwrap_err();
        assert!(e.contains("ngày bảo trì") && e.contains("không phải Danh sách thiết bị"), "{e}");
        let m = vec![r(&["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "NHÓM THIẾT BỊ", "NỘI DUNG BẢO TRÌ"])];
        assert!(parse_equipment(&m, 1, &BangMa::default()).is_err());
        let rp = vec![r(&["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "NHÓM THIẾT BỊ", "Tình Trạng/ Mã lỗi"])];
        assert!(parse_equipment(&rp, 1, &BangMa::default()).is_err());
        assert!(parse_equipment(&equipment_sheet(), 1, &BangMa::default()).is_ok());
    }

    #[test]
    fn mass_change_thresholds() {
        assert_eq!(mass_change_reason(0, 9, 9, 0), None);
        assert_eq!(mass_change_reason(0, 10, 5, 0), None);
        assert!(mass_change_reason(0, 10, 6, 0).is_some());
        assert_eq!(mass_change_reason(19, 0, 0, 19), None);
        assert_eq!(mass_change_reason(20, 0, 0, 10), None);
        assert!(mass_change_reason(20, 0, 0, 11).is_some());
    }

    #[test]
    fn data_hash_tracks_content_only() {
        let a = equipment_sheet();
        let h = data_hash(&a, 1);
        assert_eq!(h, data_hash(&a, 1));
        let mut b = a.clone();
        b[1][4] = "Khác".into();
        assert_ne!(h, data_hash(&b, 1));
        let mut c = a.clone();
        c.push(r(&["", ""]));
        c.push(vec![]);
        assert_eq!(h, data_hash(&c, 1));
        assert_ne!(h, data_hash(&a, 2));
    }

    #[test]
    fn equipment_rows_follow_form_rules() {
        let long = "x".repeat(201);
        let mut rows = equipment_sheet();
        rows.push(r(&["A/0104", "ÂM THANH", "L", "", "Tên", "", ""]));
        rows.push(r(&["A 0103", "ÂM THANH", "L", "", "Tên", "", ""]));
        rows.push(r(&["Á0001", "ÂM THANH", "L", "", "Tên", "", ""]));
        rows.push(r(&["A", "ÂM THANH", "L", "", "Tên", "", ""]));
        rows.push(r(&[&"B".repeat(33), "ÂM THANH", "L", "", "Tên", "", ""]));
        rows.push(r(&["N0001", "ÂM THANH", "L", "", &long, "", ""]));
        rows.push(r(&["L0001", "ÂM THANH", "L", "", "Tên", &long, ""]));
        rows.push(r(&["M0001", "ÂM THANH", "L", "", "Tên", "", &"m".repeat(101)]));
        rows.push(r(&["a0200", "ÂM THANH", "L", "", "Tên hợp lệ", "", ""]));
        let p = parse_equipment(&rows, 1, &BangMa::default()).unwrap();
        let errs: Vec<usize> =
            p.issues.iter().filter(|i| matches!(i.severity, crate::server::import::report::Severity::Error)).map(|i| i.line).collect();
        // sheet has header (line 1) + 4 rows (lines 2-5); bad rows are lines 6..=13
        assert_eq!(errs, vec![6, 7, 8, 9, 10, 11, 12, 13], "{:?}", p.issues);
        let codes: Vec<&str> = p.rows.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(codes, vec!["A0001", "A0002", "A0003", "A0200"]); // upper-cased
    }

    #[test]
    fn lower_case_sheet_code_matches_existing() {
        let mut rows = equipment_sheet();
        rows[1][0] = "a0001".into();
        let p = parse_equipment(&rows, 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows[0].code, "A0001");
        let plan = plan_equipment(&[existing("A0001")], &HashSet::new(), &p.rows[..1]);
        assert!(plan.inserts.is_empty());
    }

    fn maintenance_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "HÌNH ẢNH", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"]),
            r(&["11/12/2024", "BN001", "NƯỚC", "BỒN NƯỚC", "Bể nước sinh hoạt", "Tầng trệt", "Bảo trì định kỳ"]),
            r(&["23/12/2024", "BN002", "NƯỚC", "BỒN NƯỚC", "Bồn nước 15m3", "BOH tầng 9", "Bảo trì định kỳ"]),
            r(&["23/12/2024", "BN002", "NƯỚC", "BỒN NƯỚC", "Bồn nước 15m3", "BOH tầng 9", "Bảo trì định kỳ"]),
            r(&["bad", "BN003"]),
            r(&["24/12/2024", ""]),
        ]
    }

    #[test]
    fn maintenance_rows_dedupe_and_errors() {
        let p = parse_maintenance(&maintenance_sheet(), 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.issues.iter().filter(|i| matches!(i.severity, crate::server::import::report::Severity::Error)).count(), 2);
        // Hai dòng giống hệt: vân tay khác nhau nhờ số lần xuất hiện, và ổn định giữa các lần đọc
        assert_ne!(p.rows[1].fingerprint, p.rows[2].fingerprint);
        let again = parse_maintenance(&maintenance_sheet(), 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows[1].fingerprint, again.rows[1].fingerprint);
        let existing: HashSet<String> = [p.rows[0].fingerprint.clone(), p.rows[1].fingerprint.clone()].into_iter().collect();
        let plan = plan_maintenance(&existing, &p.rows);
        assert_eq!(plan.inserts, vec![2]);
        assert_eq!(plan.unchanged, 2);
    }

    fn repair_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["NGÀY GHI NHẬN", "NGÀY BẮT ĐẦU SỬA CHỮA", "NGÀY HOÀN THÀNH SỬA CHỮA", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "Tình Trạng/ Mã lỗi", "NGUYÊN NHÂN", "PHƯƠNG ÁN SỬA CHỮA", "TÌNH TRẠNG SAU SỬA CHỮA", "NGƯỜI NHẬP", "NGƯỜI HỖ TRỢ", "GHI CHÚ"]),
            r(&["26/12/2024", "", "", "TDPP0001", "Tủ phân phối", "Phòng điện trung tâm", "Mất điện tủ MSB 1", "Do thiết bị Even"]),
            r(&["05/01/2025", "", "", "", "Mở đèn đón sớm hơn so với yêu cầu của Cô Dâu", "", "Chương trình brief không đúng"]),
            r(&["10/01/2025", "", "", "TMK0005", "Thang máy khách 5", "Trục AB 9-10", "Lỗi tiếp điểm"]),
        ]
    }

    #[test]
    fn repairs_without_id_are_imported_and_progress_updates_not_duplicate() {
        let p = parse_repairs(&repair_sheet(), 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.rows[1].code, None);
        assert_eq!(p.rows[1].name, "Mở đèn đón sớm hơn so với yêu cầu của Cô Dâu");
        assert!(p.issues.iter().any(|i| i.line == 3 && i.message.contains("Không có ID")));

        // Lần đầu: cả 3 dòng là mới. Lưu lại tiến độ như database.
        let mut db: HashMap<String, RepairProgress> =
            p.rows.iter().map(|r| (r.fingerprint.clone(), r.progress())).collect();
        assert_eq!(plan_repairs(&db, &p.rows), RepairPlan { inserts: vec![], updates: vec![], unchanged: 3 });

        // Người dùng điền ngày hoàn thành + phương án ở sheet: vẫn là CÙNG dòng (vân tay không đổi), chỉ cập nhật tiến độ
        let mut sheet = repair_sheet();
        // Google trả dòng "ragged" (bỏ ô trống ở cuối): nới dòng ra trước khi điền ô cuối
        sheet[1].resize(13, String::new());
        sheet[1][2] = "28/12/2024".into();
        sheet[1][8] = "Thay aptomat".into();
        let p2 = parse_repairs(&sheet, 1, &BangMa::default()).unwrap();
        assert_eq!(p2.rows[0].fingerprint, p.rows[0].fingerprint);
        let plan = plan_repairs(&db, &p2.rows);
        assert_eq!((plan.inserts.len(), plan.updates.clone(), plan.unchanged), (0, vec![0], 2));

        // Sửa chữ ở cột G (thuộc vân tay) thì thành dòng mới: hạn chế đã thống nhất
        sheet[2][6] = "Chương trình brief sai".into();
        let p3 = parse_repairs(&sheet, 1, &BangMa::default()).unwrap();
        db.insert(p2.rows[0].fingerprint.clone(), p2.rows[0].progress());
        let plan3 = plan_repairs(&db, &p3.rows);
        assert_eq!(plan3.inserts, vec![1]);
    }

    #[test]
    fn repair_requires_recorded_date() {
        let mut s = repair_sheet();
        s.push(r(&["", "", "", "X1", "Máy", "", "Hỏng"]));
        let p = parse_repairs(&s, 1, &BangMa::default()).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert!(p.issues.iter().any(|i| i.line == 5 && i.message.contains("NGÀY GHI NHẬN")));
    }

    #[test]
    fn unknown_ids_are_counted_once_per_code() {
        let known: HashSet<String> = [key("BN001")].into_iter().collect();
        let entries = vec![
            ("BN001", Some("a"), None),
            ("bn002", None, Some("BOH")),
            ("BN002", Some("Bồn 15m3"), None),
            (" ", None, None),
            ("TMK0005", Some("Thang máy"), Some("Trục AB")),
        ];
        let u = unknown_ids(&known, entries.into_iter());
        assert_eq!(u.len(), 2);
        assert_eq!((u[0].code.as_str(), u[0].rows), ("bn002", 2));
        assert_eq!(u[0].name.as_deref(), Some("Bồn 15m3"));
        assert_eq!(u[0].location.as_deref(), Some("BOH"));
        assert_eq!(u[1].code, "TMK0005");
    }

    #[test]
    fn header_report_counts_and_near_matches() {
        let h = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let full: Vec<String> = MAINTENANCE_FIELDS.iter().map(|f| f.header.to_string()).collect();
        let r = header_report(Kind::MaintenanceLog, &full);
        assert_eq!((r.expected, r.matched), (12, 12));
        assert!(r.missing_required.is_empty() && r.near.is_empty());

        let mut short = full.clone();
        short[0] = "NGÀY".to_string();
        let r = header_report(Kind::MaintenanceLog, &short);
        assert_eq!((r.expected, r.matched), (12, 11));
        assert_eq!(r.missing_required, vec!["NGÀY BẢO TRÌ"]);
        assert_eq!(r.near, vec![("NGÀY BẢO TRÌ".to_string(), "A".to_string(), "NGÀY".to_string())]);
        assert_eq!(r.read[0], ("A".to_string(), "NGÀY".to_string()));

        // No diacritics / different spacing is still "close".
        let mut rep: Vec<String> = REPAIR_FIELDS.iter().map(|f| f.header.to_string()).collect();
        rep[6] = "TINH TRANG MA LOI".to_string();
        let r = header_report(Kind::RepairLog, &rep);
        assert_eq!(r.near.len(), 1);
        assert_eq!(r.near[0].1, "G");

        // Unrelated titles are not suggested; optional columns are only listed.
        let r = header_report(Kind::Equipment, &h(&["FOO", "BAR"]));
        assert_eq!(r.matched, 0);
        assert_eq!(r.missing_required.len(), 3);
        assert!(r.near.is_empty());
        assert!(!r.missing_optional.is_empty());
        assert!(near_match("ID THIẾT BỊ", &[("A".to_string(), "".to_string())]).is_none());
    }

    #[test]
    fn near_match_rules() {
        let c = |t: &str| vec![("C".to_string(), t.to_string())];
        assert!(near_match("NGÀY BẢO TRÌ", &c("Ngày bảo trì ")).is_some());
        assert!(near_match("NGÀY BẢO TRÌ", &c("NGAY BAO TRI (cũ)")).is_some());
        assert!(near_match("NGÀY BẢO TRÌ", &c("NGÀY BẢO TRI X")).is_some());
        assert!(near_match("NGÀY BẢO TRÌ", &c("GHI CHÚ")).is_none());
        assert!(near_match("LOẠI", &c("LỖI")).is_none());
    }

    #[test]
    fn issues_carry_cell_and_code() {
        let h = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rows = vec![
            h(&["NGÀY BẢO TRÌ", "ID THIẾT BỊ"]),
            h(&["05/01/2025", "A1"]),
            h(&["31/02/2026", "A2"]),
            h(&["06/01/2025", ""]),
        ];
        let p = parse_maintenance(&rows, 1, &BangMa::default()).unwrap();
        let bad = p.issues.iter().find(|i| i.line == 3).unwrap();
        assert_eq!(bad.cell.as_deref(), Some("A3"));
        assert_eq!(bad.content.as_deref(), Some("31/02/2026"));
        assert_eq!(bad.code, IssueCode::BadDate);
        let miss = p.issues.iter().find(|i| i.line == 4).unwrap();
        assert_eq!((miss.cell.as_deref(), miss.code), (Some("B4"), IssueCode::MissingId));
    }

    #[test]
    fn refusal_is_classified() {
        let h = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rows = vec![h(&["NGÀY", "ID THIẾT BỊ"])];
        let (code, rep) = classify_refusal(Kind::MaintenanceLog, &rows, 1);
        assert_eq!(code, IssueCode::MissingColumn);
        assert_eq!(rep.unwrap().missing_required, vec!["NGÀY BẢO TRÌ"]);
        let wrong = vec![h(&["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ"])];
        assert_eq!(classify_refusal(Kind::Equipment, &wrong, 1).0, IssueCode::WrongSheet);
        assert_eq!(classify_refusal(Kind::Equipment, &wrong, 5).0, IssueCode::Other);
        assert!(header_report_of(Kind::Equipment, &wrong, 0).is_none());
    }
}
