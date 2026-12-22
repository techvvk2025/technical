//! Lõi thuần của app Hồ sơ kỹ thuật: không gọi Google, không đụng database, biên dịch được cả trên server lẫn trình duyệt.
//! Gồm: so tên bỏ dấu, ngày tháng, trạng thái hạn, đọc bảng "DANH MỤC HỒ SƠ", ghép thư mục Drive, kế hoạch ghi ô.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- So tên không phân biệt hoa/thường và dấu

fn fold_char(c: char) -> char {
    match c {
        'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ' | 'ặ' | 'ẳ' | 'ẵ' => 'a',
        'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => 'e',
        'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
        'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ' | 'ợ' | 'ở' | 'ỡ' => 'o',
        'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => 'u',
        'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
        'đ' => 'd',
        other => other,
    }
}

/// Dạng so sánh của một tên: chữ thường, bỏ dấu tiếng Việt (cả dạng dấu rời), ký tự lạ thành một khoảng trắng.
/// "Hợp đồng" và "HOP  DONG" cho cùng kết quả "hop dong".
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut gap = true;
    for c in s.chars().flat_map(|c| c.to_lowercase()) {
        if ('\u{0300}'..='\u{036f}').contains(&c) {
            continue; // dấu rời (chuỗi NFD, thường gặp ở tên thư mục tạo trên máy Mac)
        }
        let c = fold_char(c);
        if c.is_alphanumeric() {
            out.push(c);
            gap = false;
        } else if !gap {
            out.push(' ');
            gap = true;
        }
    }
    out.trim_end().to_string()
}

// ---------------------------------------------------------------- Ngày tháng (không dùng chrono: biên dịch được cho trình duyệt)

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Ymd {
    pub y: i32,
    pub m: u32,
    pub d: u32,
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}

/// Số ngày kể từ 1970-01-01 (thuật toán ngày dương lịch của Howard Hinnant).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((y + if m <= 2 { 1 } else { 0 }) as i32, m, d)
}

impl Ymd {
    pub fn new(y: i32, m: u32, d: u32) -> Option<Ymd> {
        ((1900..=2200).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m)).then_some(Ymd { y, m, d })
    }

    pub fn days(self) -> i64 {
        days_from_civil(self.y, self.m, self.d)
    }

    pub fn from_days(n: i64) -> Ymd {
        let (y, m, d) = civil_from_days(n);
        Ymd { y, m, d }
    }

    /// Số thứ tự ngày của Google Sheets (0 = 30/12/1899).
    pub fn serial(self) -> f64 {
        (self.days() - days_from_civil(1899, 12, 30)) as f64
    }

    pub fn from_serial(serial: f64) -> Option<Ymd> {
        if !serial.is_finite() || !(1.0..=120_000.0).contains(&serial) {
            return None;
        }
        let y = Ymd::from_days(serial.floor() as i64 + days_from_civil(1899, 12, 30));
        Ymd::new(y.y, y.m, y.d)
    }

    /// "dd/mm/yyyy"
    pub fn vn(self) -> String {
        format!("{:02}/{:02}/{}", self.d, self.m, self.y)
    }

    /// "yyyy-mm-dd"
    pub fn iso(self) -> String {
        format!("{}-{:02}-{:02}", self.y, self.m, self.d)
    }

    /// Hiểu "dd/mm/yyyy", "d/m/yyyy", "dd-mm-yyyy", "dd.mm.yyyy" và "yyyy-mm-dd".
    pub fn parse(s: &str) -> Option<Ymd> {
        let t = s.trim();
        let parts: Vec<&str> = t.split(['/', '-', '.']).collect();
        if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let n: Vec<i64> = parts.iter().map(|p| p.parse().unwrap_or(-1)).collect();
        let (y, m, d) = if parts[0].len() == 4 { (n[0], n[1], n[2]) } else if parts[2].len() == 4 { (n[2], n[1], n[0]) } else { return None };
        Ymd::new(y as i32, m as u32, d as u32)
    }

    /// Cộng số tháng (ngày cuối tháng được kéo về ngày cuối của tháng đích: 31/01 + 1 tháng = 28/02 hoặc 29/02).
    pub fn add_months(self, months: i32) -> Ymd {
        let total = self.y * 12 + (self.m as i32 - 1) + months;
        let (y, m) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        Ymd { y, m, d: self.d.min(days_in_month(y, m)) }
    }

    pub fn add_days(self, n: i64) -> Ymd {
        Ymd::from_days(self.days() + n)
    }
}

/// Khoảng thời gian của "Tần suất".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Months(i32),
    Days(i64),
}

/// Đọc cột Tần suất: "1 năm", "3 tháng", "10 Năm", "2 tuần", "Theo quý 3 tháng", "hàng năm", "6 tháng/lần".
/// Không đọc được thì `None` (người dùng tự nhập ngày kết thúc).
pub fn parse_period(freq: &str) -> Option<Period> {
    let f = fold(freq);
    let words: Vec<&str> = f.split(' ').collect();
    let num = words.iter().find_map(|w| w.parse::<i64>().ok().filter(|n| (1..=1200).contains(n)));
    let has = |u: &str| words.contains(&u);
    // đơn vị đứng ngay sau số thì ưu tiên; không có số thì coi là 1 ("hàng năm", "mỗi tháng")
    let n = num.unwrap_or(1);
    if has("nam") {
        Some(Period::Months((n * 12) as i32))
    } else if has("thang") {
        Some(Period::Months(n as i32))
    } else if has("quy") {
        Some(Period::Months(if num.is_some() { n as i32 } else { 3 }))
    } else if has("tuan") {
        Some(Period::Days(n * 7))
    } else if has("ngay") {
        Some(Period::Days(n))
    } else {
        None
    }
}

/// Ngày kết thúc gợi ý = ngày bắt đầu + tần suất (cùng ngày của kỳ sau).
pub fn suggested_end(start: Ymd, freq: &str) -> Option<Ymd> {
    match parse_period(freq)? {
        Period::Months(m) => Some(start.add_months(m)),
        Period::Days(d) => Some(start.add_days(d)),
    }
}

// ---------------------------------------------------------------- Trạng thái hạn

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Expired,
    Soon,
    Valid,
    NoDate,
}

impl Status {
    /// Thứ tự hiện trong danh sách: hết hạn trước, rồi sắp hết hạn, còn hiệu lực, chưa có hạn.
    pub fn rank(self) -> u8 {
        match self {
            Status::Expired => 0,
            Status::Soon => 1,
            Status::Valid => 2,
            Status::NoDate => 3,
        }
    }

    /// Khóa dùng cho lớp CSS và bộ lọc.
    pub fn key(self) -> &'static str {
        match self {
            Status::Expired => "r",
            Status::Soon => "a",
            Status::Valid => "g",
            Status::NoDate => "n",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub status: Status,
    /// Số ngày còn lại (âm = đã quá hạn bấy nhiêu ngày). 0 nếu chưa có hạn.
    pub days: i64,
    pub label: String,
}

/// Trạng thái theo ngày hôm nay. Hết hạn khi ngày kết thúc đã qua; trong `soon_days` ngày tới là "sắp hết hạn".
pub fn standing(end: Option<Ymd>, today: Ymd, soon_days: i64) -> Standing {
    let Some(end) = end else {
        return Standing { status: Status::NoDate, days: 0, label: "Chưa có hạn".into() };
    };
    let days = end.days() - today.days();
    if days < 0 {
        Standing { status: Status::Expired, days, label: format!("Hết hạn {} ngày", -days) }
    } else if days == 0 {
        Standing { status: Status::Soon, days, label: "Hết hạn hôm nay".into() }
    } else if days <= soon_days {
        Standing { status: Status::Soon, days, label: format!("Còn {days} ngày") }
    } else {
        Standing { status: Status::Valid, days, label: format!("Còn {days} ngày") }
    }
}

/// Màu của mức độ ưu tiên theo 4 giá trị trong Sheet; giá trị khác thì màu trung tính.
pub fn priority_class(priority: &str) -> &'static str {
    let f = fold(priority);
    if f.starts_with("bat buoc") {
        "pr-red"
    } else if f.starts_with("khuyen cao") {
        "pr-purple"
    } else if f.starts_with("de xuat") {
        "pr-slate"
    } else if f.starts_with("khong bat buoc") {
        "pr-green"
    } else {
        "pr-none"
    }
}

/// Màu nhãn của Loại hồ sơ (4 loại hiện có; loại khác thì màu trung tính).
pub fn kind_class(kind: &str) -> &'static str {
    match fold(kind).as_str() {
        "giay phep" => "ty-gp",
        "kiem dinh" => "ty-kd",
        "hop dong" => "ty-hd",
        "bao hanh" => "ty-bh",
        _ => "ty-x",
    }
}

// ---------------------------------------------------------------- Bảng "DANH MỤC HỒ SƠ"

/// Một ô của bảng, độc lập với dạng JSON của Google.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    /// Chữ hiển thị.
    pub text: String,
    /// Giá trị số (ngày thì là số thứ tự ngày của Sheets).
    pub number: Option<f64>,
    /// Link của chip file Drive trong ô (nếu có).
    pub chip_uri: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cols {
    pub stt: Option<usize>,
    pub name: usize,
    pub kind: usize,
    pub priority: Option<usize>,
    pub freq: Option<usize>,
    pub status: Option<usize>,
    pub start: Option<usize>,
    pub end: usize,
    pub price: Option<usize>,
    pub file: usize,
    pub note: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetRow {
    /// Số dòng trong Sheet (bắt đầu từ 1).
    pub row: usize,
    pub stt: String,
    pub name: String,
    pub kind: String,
    pub priority: String,
    pub freq: String,
    pub start: Option<Ymd>,
    pub end: Option<Ymd>,
    pub price: Option<f64>,
    pub price_text: String,
    pub note: String,
    pub file_uri: Option<String>,
    pub file_label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Số dòng tiêu đề (từ 1).
    pub header_row: usize,
    pub cols: Cols,
    pub rows: Vec<SheetRow>,
    /// Dòng cuối (từ 1) có Danh mục; dòng mới sẽ ghi vào dòng kế tiếp.
    pub last_row: usize,
    /// Số STT lớn nhất đang có.
    pub max_stt: i64,
}

fn header_index(headers: &[String], names: &[&str]) -> Option<usize> {
    headers.iter().position(|h| {
        let f = fold(h);
        names.iter().any(|n| f == *n)
    })
}

/// Đọc cột theo tên tiêu đề (không phân biệt dấu/hoa thường). Thiếu cột bắt buộc thì báo tên các cột thiếu.
pub fn read_columns(headers: &[String]) -> Result<Cols, Vec<&'static str>> {
    let name = header_index(headers, &["danh muc", "ten danh muc", "hang muc"]);
    let kind = header_index(headers, &["loai ho so", "loai"]);
    let end = header_index(headers, &["ngay ket thuc", "han"]);
    let file = header_index(headers, &["file", "tep", "file ho so"]);
    let mut missing = Vec::new();
    if name.is_none() {
        missing.push("Danh mục");
    }
    if kind.is_none() {
        missing.push("Loại hồ sơ");
    }
    if end.is_none() {
        missing.push("Ngày kết thúc");
    }
    if file.is_none() {
        missing.push("File");
    }
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(Cols {
        stt: header_index(headers, &["stt"]),
        name: name.unwrap(),
        kind: kind.unwrap(),
        priority: header_index(headers, &["muc do uu tien", "muc do"]),
        freq: header_index(headers, &["tan suat"]),
        status: header_index(headers, &["tinh trang"]),
        start: header_index(headers, &["ngay bat dau"]),
        end: end.unwrap(),
        price: header_index(headers, &["don gia", "chi phi"]),
        file: file.unwrap(),
        note: header_index(headers, &["ghi chu"]),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    NoHeader,
    MissingColumns(Vec<&'static str>),
}

impl TableError {
    pub fn message(&self) -> String {
        match self {
            TableError::NoHeader => {
                "Không thấy dòng tiêu đề (cần có các cột Danh mục, Loại hồ sơ, Ngày kết thúc, File) trong 10 dòng đầu của tab.".to_string()
            }
            TableError::MissingColumns(c) => format!("Tab thiếu cột: {}. Kiểm tra lại tên cột ở dòng tiêu đề.", c.join(", ")),
        }
    }
}

fn cell(grid: &[Vec<Cell>], r: usize, c: usize) -> Cell {
    grid.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default()
}

fn date_of(c: &Cell) -> Option<Ymd> {
    c.number.and_then(Ymd::from_serial).or_else(|| Ymd::parse(&c.text))
}

/// Đọc bảng từ lưới ô. Dòng tiêu đề là dòng đầu tiên (trong 10 dòng đầu) có đủ cột bắt buộc; dòng không có Danh mục bị bỏ qua.
pub fn parse_table(grid: &[Vec<Cell>]) -> Result<Table, TableError> {
    let mut last_err = TableError::NoHeader;
    for h in 0..grid.len().min(10) {
        let headers: Vec<String> = grid[h].iter().map(|c| c.text.clone()).collect();
        match read_columns(&headers) {
            Ok(cols) => return Ok(build_table(grid, h, cols)),
            Err(missing) => {
                // nhiều cột khớp nhưng thiếu vài cột: gợi ý đúng tên cột thiếu thay vì báo không thấy tiêu đề
                if missing.len() < 4 {
                    last_err = TableError::MissingColumns(missing);
                }
            }
        }
    }
    Err(last_err)
}

fn build_table(grid: &[Vec<Cell>], h: usize, cols: Cols) -> Table {
    let mut rows = Vec::new();
    let mut last_row = h + 1;
    let mut max_stt = 0i64;
    for r in h + 1..grid.len() {
        let name = cell(grid, r, cols.name).text.trim().to_string();
        let stt_text = cols.stt.map(|c| cell(grid, r, c).text.trim().to_string()).unwrap_or_default();
        if let Ok(n) = stt_text.parse::<i64>() {
            max_stt = max_stt.max(n);
        }
        if name.is_empty() {
            continue;
        }
        last_row = r + 1;
        let get = |c: Option<usize>| c.map(|c| cell(grid, r, c)).unwrap_or_default();
        let price = get(cols.price);
        let file = cell(grid, r, cols.file);
        rows.push(SheetRow {
            row: r + 1,
            stt: stt_text,
            name,
            kind: cell(grid, r, cols.kind).text.trim().to_string(),
            priority: get(cols.priority).text.trim().to_string(),
            freq: get(cols.freq).text.trim().to_string(),
            start: date_of(&get(cols.start)),
            end: date_of(&cell(grid, r, cols.end)),
            price: price.number,
            price_text: price.text.trim().to_string(),
            note: get(cols.note).text.trim().to_string(),
            file_uri: file.chip_uri.clone(),
            file_label: file.text.trim().to_string(),
        });
    }
    Table { header_row: h + 1, cols, rows, last_row, max_stt }
}

/// Khóa của dòng trong đường dẫn trang: STT nếu có và không trùng, ngược lại `r<số dòng>`.
pub fn row_keys(rows: &[SheetRow]) -> Vec<String> {
    rows.iter()
        .map(|r| {
            let dup = rows.iter().filter(|o| !r.stt.is_empty() && o.stt == r.stt).count() > 1;
            if r.stt.is_empty() || dup || !r.stt.bytes().all(|b| b.is_ascii_alphanumeric()) {
                format!("r{}", r.row)
            } else {
                r.stt.clone()
            }
        })
        .collect()
}

/// Sắp xếp: hết hạn lâu nhất trước, rồi sắp hết hạn (gần nhất trước), còn hiệu lực (gần nhất trước), chưa có hạn.
pub fn sort_key(s: &Standing, name: &str) -> (u8, i64, String) {
    (s.status.rank(), s.days, fold(name))
}

// ---------------------------------------------------------------- Link Drive

/// ID file trong link Drive: /file/d/<id>/..., /document/d/<id>, /open?id=<id>, /uc?id=<id>.
pub fn drive_file_id(uri: &str) -> Option<String> {
    let ok = |s: &str| (10..=100).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if let Some(p) = uri.find("/d/") {
        let rest = &uri[p + 3..];
        let id = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
        if ok(id) {
            return Some(id.to_string());
        }
    }
    if let Some(p) = uri.find("id=") {
        let rest = &uri[p + 3..];
        let id = &rest[..rest.find(['&', '#']).unwrap_or(rest.len())];
        if ok(id) {
            return Some(id.to_string());
        }
    }
    None
}

/// ID thư mục trong link Drive (…/folders/<id>?…) hoặc ID trần.
pub fn parse_folder_input(input: &str) -> Result<String, String> {
    let t = input.trim();
    let candidate = match t.find("/folders/") {
        Some(p) => {
            let rest = &t[p + "/folders/".len()..];
            &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())]
        }
        None => t,
    };
    if (10..=100).contains(&candidate.len()) && candidate.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        Ok(candidate.to_string())
    } else {
        Err("Link/ID thư mục Drive không hợp lệ".to_string())
    }
}

pub fn drive_view_link(file_id: &str) -> String {
    format!("https://drive.google.com/file/d/{file_id}/view")
}

// ---------------------------------------------------------------- Ghép thư mục

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    pub name: String,
}

pub enum Found<'a> {
    None,
    One(&'a Named),
    /// Nhiều thư mục trùng tên (sau khi bỏ dấu/hoa thường): không đoán, báo người dùng sửa.
    Many(Vec<&'a Named>),
}

pub fn find_by_name<'a>(items: &'a [Named], wanted: &str) -> Found<'a> {
    let w = fold(wanted);
    if w.is_empty() {
        return Found::None;
    }
    let hits: Vec<&Named> = items.iter().filter(|i| fold(&i.name) == w).collect();
    match hits.len() {
        0 => Found::None,
        1 => Found::One(hits[0]),
        _ => Found::Many(hits),
    }
}

/// Tên thư mục hợp lệ để tạo mới trên Drive.
pub fn clean_folder_name(s: &str) -> Result<String, String> {
    let t: String = s.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() {
        return Err("Tên hạng mục đang trống.".into());
    }
    if t.chars().count() > 100 {
        return Err("Tên hạng mục dài quá 100 ký tự.".into());
    }
    if t.contains(['/', '\\']) {
        return Err("Tên hạng mục không được chứa dấu / hoặc \\.".into());
    }
    Ok(t)
}

pub const MAX_UPLOAD_BYTES: usize = 20 * 1024 * 1024;

/// Câu báo file vượt giới hạn tải lên (dùng chung cho trình duyệt và server). Giao diện không hiện giới hạn trước,
/// nên câu này phải nói rõ file quá lớn và giới hạn bao nhiêu MB.
pub fn too_large_text(max_mb: usize) -> String {
    format!("File quá lớn, giới hạn tối đa {max_mb} MB. Hãy chọn file nhỏ hơn.")
}
pub const ALLOWED_EXT: [&str; 10] = ["pdf", "png", "jpg", "jpeg", "gif", "webp", "doc", "docx", "xls", "xlsx"];

/// Làm sạch tên file người dùng gửi lên: bỏ đường dẫn và ký tự điều khiển, kiểm đuôi file. Giữ nguyên tên gốc.
pub fn clean_file_name(name: &str) -> Result<String, String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let t: String = base.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string();
    if t.is_empty() || t.starts_with('.') {
        return Err("Tên file không hợp lệ.".into());
    }
    if t.chars().count() > 150 {
        return Err("Tên file dài quá 150 ký tự.".into());
    }
    let ext = t.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if !ALLOWED_EXT.contains(&ext.as_str()) {
        return Err(format!("Chỉ nhận file {}.", ALLOWED_EXT.join(", ")));
    }
    Ok(t)
}

/// Nếu tên đã có trong thư mục thì thêm " (2)", " (3)"… trước phần đuôi.
pub fn unique_name(existing: &[String], wanted: &str) -> String {
    let taken = |n: &str| existing.iter().any(|e| e.to_lowercase() == n.to_lowercase());
    if !taken(wanted) {
        return wanted.to_string();
    }
    let (stem, ext) = match wanted.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (wanted.to_string(), String::new()),
    };
    (2..1000).map(|i| format!("{stem} ({i}){ext}")).find(|n| !taken(n)).unwrap_or_else(|| wanted.to_string())
}

pub fn mime_for_ext(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).as_deref() {
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("doc") => "application/msword",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xls") => "application/vnd.ms-excel",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "application/octet-stream",
    }
}

/// Loại file có xem trực tiếp trong khung được không (PDF và ảnh).
pub fn inline_viewable(mime: &str) -> bool {
    matches!(mime, "application/pdf" | "image/png" | "image/jpeg" | "image/gif" | "image/webp")
}

/// Trình xem trong app dùng cho một file: "pdf", "anh", "word", "bang", hoặc "" (không xem được, chỉ tải).
/// File Google (Docs/Sheets…) được xuất ra PDF khi mở nên là "pdf". Word cũ (.doc) không xem được.
pub fn view_kind(name: &str, mime: &str) -> &'static str {
    let n = name.to_lowercase();
    let ext = |es: &[&str]| es.iter().any(|e| n.ends_with(e));
    if mime == "application/pdf" || mime.starts_with("application/vnd.google-apps.") {
        "pdf"
    } else if inline_viewable(mime) {
        "anh"
    } else if mime == "application/vnd.openxmlformats-officedocument.wordprocessingml.document" || ext(&[".docx"]) {
        "word"
    } else if matches!(
        mime,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            | "application/vnd.ms-excel"
            | "application/vnd.ms-excel.sheet.macroEnabled.12"
            | "application/vnd.ms-excel.sheet.binary.macroEnabled.12"
            | "application/vnd.oasis.opendocument.spreadsheet"
    ) || ext(&[".xlsx", ".xlsm", ".xls", ".xlsb", ".ods"])
    {
        "bang"
    } else if ext(&[".pdf"]) {
        "pdf"
    } else {
        ""
    }
}

// ---------------------------------------------------------------- Kế hoạch ghi ô

#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Text(String),
    Number(f64),
    /// Chip file Drive (link file).
    Chip(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellWrite {
    /// Chỉ số cột (từ 0).
    pub col: usize,
    pub value: CellValue,
}

/// Gia hạn / thêm file cho dòng có sẵn: chỉ ghi Ngày bắt đầu, Ngày kết thúc, Đơn giá (khi có nhập) và File.
/// Không bao giờ ghi cột Tình trạng hay các cột khác.
pub fn renew_cells(cols: &Cols, start: Ymd, end: Ymd, price: Option<f64>, file_uri: &str) -> Vec<CellWrite> {
    let mut out = Vec::new();
    if let Some(c) = cols.start {
        out.push(CellWrite { col: c, value: CellValue::Number(start.serial()) });
    }
    out.push(CellWrite { col: cols.end, value: CellValue::Number(end.serial()) });
    if let (Some(c), Some(p)) = (cols.price, price) {
        out.push(CellWrite { col: c, value: CellValue::Number(p) });
    }
    out.push(CellWrite { col: cols.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewItem {
    pub name: String,
    pub kind: String,
    pub priority: String,
    pub freq: String,
    pub start: Ymd,
    pub end: Ymd,
    pub price: Option<f64>,
    pub note: String,
}

/// Dòng hạng mục mới: STT tự tăng, mọi cột trừ Tình trạng (do công thức của Sheet tự tính).
pub fn new_row_cells(cols: &Cols, next_stt: i64, it: &NewItem, file_uri: &str) -> Vec<CellWrite> {
    let mut out = Vec::new();
    if let Some(c) = cols.stt {
        out.push(CellWrite { col: c, value: CellValue::Number(next_stt as f64) });
    }
    out.push(CellWrite { col: cols.name, value: CellValue::Text(it.name.clone()) });
    out.push(CellWrite { col: cols.kind, value: CellValue::Text(it.kind.clone()) });
    if let (Some(c), false) = (cols.priority, it.priority.is_empty()) {
        out.push(CellWrite { col: c, value: CellValue::Text(it.priority.clone()) });
    }
    if let (Some(c), false) = (cols.freq, it.freq.is_empty()) {
        out.push(CellWrite { col: c, value: CellValue::Text(it.freq.clone()) });
    }
    if let Some(c) = cols.start {
        out.push(CellWrite { col: c, value: CellValue::Number(it.start.serial()) });
    }
    out.push(CellWrite { col: cols.end, value: CellValue::Number(it.end.serial()) });
    if let (Some(c), Some(p)) = (cols.price, it.price) {
        out.push(CellWrite { col: c, value: CellValue::Number(p) });
    }
    if let (Some(c), false) = (cols.note, it.note.is_empty()) {
        out.push(CellWrite { col: c, value: CellValue::Text(it.note.clone()) });
    }
    out.push(CellWrite { col: cols.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

/// "3.200.000" cho số tiền (dấu chấm ngăn nghìn kiểu Việt Nam).
pub fn money_vn(v: f64) -> String {
    let n = v.round() as i64;
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Đọc số tiền người dùng gõ: "3.200.000", "3,200,000", "3200000 đ". Trống thì `Ok(None)`.
pub fn parse_money(s: &str) -> Result<Option<f64>, String> {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if s.trim().is_empty() {
        return Ok(None);
    }
    if digits.is_empty() || digits.len() > 13 || s.contains('-') {
        return Err("Đơn giá không hợp lệ.".into());
    }
    Ok(digits.parse::<f64>().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, dd: u32) -> Ymd {
        Ymd::new(y, m, dd).unwrap()
    }

    #[test]
    fn fold_ignores_case_marks_and_punctuation() {
        assert_eq!(fold("Hợp đồng"), "hop dong");
        assert_eq!(fold("  HỢP   ĐỒNG "), "hop dong");
        assert_eq!(fold("Trung thế (LBS)"), "trung the lbs");
        // dấu rời (NFD) như thư mục tạo trên máy Mac
        assert_eq!(fold("Ki\u{0302}\u{0309}m đi\u{0323}nh"), fold("Kỉm định").replace("kim", "kim"));
        assert_eq!(fold("Kiểm Định"), fold("kiem dinh"));
        assert_eq!(fold("Bảo Hành"), "bao hanh");
        assert_eq!(fold(""), "");
    }

    #[test]
    fn nfd_folder_name_matches_nfc_name() {
        let nfd = "Hệ thống gaz".chars().flat_map(|c| match c { 'ệ' => vec!['e', '\u{0323}', '\u{0302}'], o => vec![o] }).collect::<String>();
        assert_eq!(fold(&nfd), fold("Hệ thống gaz"));
    }

    #[test]
    fn dates_round_trip_and_match_sheet_serials() {
        // 01/01/2000 = 36526 (số thứ tự ngày quen thuộc của Excel/Sheets)
        assert_eq!(d(2000, 1, 1).serial(), 36526.0);
        assert_eq!(Ymd::from_serial(36526.0), Some(d(2000, 1, 1)));
        let x = d(2026, 12, 9);
        assert_eq!(Ymd::from_serial(x.serial()), Some(x));
        assert_eq!(Ymd::from_days(x.days()), x);
        assert_eq!(d(2026, 12, 13).days() - d(2026, 12, 9).days(), 4);
        assert_eq!(Ymd::from_serial(f64::NAN), None);
        assert_eq!(Ymd::from_serial(0.0), None);
    }

    #[test]
    fn parse_dates_in_common_formats() {
        assert_eq!(Ymd::parse("09/12/2026"), Some(d(2026, 12, 9)));
        assert_eq!(Ymd::parse("9/1/2027"), Some(d(2027, 1, 9)));
        assert_eq!(Ymd::parse("2026-12-09"), Some(d(2026, 12, 9)));
        assert_eq!(Ymd::parse("09.12.2026"), Some(d(2026, 12, 9)));
        assert_eq!(Ymd::parse("31/02/2026"), None);
        assert_eq!(Ymd::parse("09/12/26"), None);
        assert_eq!(Ymd::parse("Hết hạn"), None);
        assert_eq!(Ymd::parse(""), None);
        assert_eq!(d(2026, 12, 9).vn(), "09/12/2026");
        assert_eq!(d(2026, 12, 9).iso(), "2026-12-09");
    }

    #[test]
    fn add_months_clamps_month_end() {
        assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
        assert_eq!(d(2027, 12, 31).add_months(2), d(2028, 2, 29));
        assert_eq!(d(2026, 12, 9).add_months(12), d(2027, 12, 9));
        assert_eq!(d(2026, 3, 15).add_months(-4), d(2025, 11, 15));
    }

    #[test]
    fn periods_from_frequency_text() {
        assert_eq!(parse_period("1 năm"), Some(Period::Months(12)));
        assert_eq!(parse_period("10 Năm"), Some(Period::Months(120)));
        assert_eq!(parse_period("3 tháng"), Some(Period::Months(3)));
        assert_eq!(parse_period("Theo quý 3 tháng"), Some(Period::Months(3)));
        assert_eq!(parse_period("hàng năm"), Some(Period::Months(12)));
        assert_eq!(parse_period("2 tuần"), Some(Period::Days(14)));
        assert_eq!(parse_period("quý"), Some(Period::Months(3)));
        assert_eq!(parse_period("khi cần"), None);
        assert_eq!(parse_period(""), None);
        assert_eq!(suggested_end(d(2026, 12, 9), "1 năm"), Some(d(2027, 12, 9)));
        assert_eq!(suggested_end(d(2026, 12, 9), "khi cần"), None);
    }

    #[test]
    fn standing_matches_the_sheet_examples() {
        let today = d(2026, 12, 13);
        // STT 8: kết thúc 09/12/2026 -> hết hạn 4 ngày; STT 2: 08/09/2026 -> 96 ngày (đã đối chiếu với ảnh Sheet)
        let s = standing(Some(d(2026, 12, 9)), today, 60);
        assert_eq!((s.status, s.days, s.label.as_str()), (Status::Expired, -4, "Hết hạn 4 ngày"));
        assert_eq!(standing(Some(d(2026, 9, 8)), today, 60).label, "Hết hạn 96 ngày");
        assert_eq!(standing(Some(d(2027, 2, 3)), today, 60).status, Status::Soon);
        assert_eq!(standing(Some(d(2027, 7, 18)), today, 60).status, Status::Valid);
        assert_eq!(standing(Some(d(2027, 7, 18)), today, 60).label, "Còn 217 ngày");
        let t = standing(Some(today), today, 60);
        assert_eq!((t.status, t.label.as_str()), (Status::Soon, "Hết hạn hôm nay"));
        // ranh giới ngưỡng
        assert_eq!(standing(Some(today.add_days(60)), today, 60).status, Status::Soon);
        assert_eq!(standing(Some(today.add_days(61)), today, 60).status, Status::Valid);
        assert_eq!(standing(Some(today.add_days(61)), today, 90).status, Status::Soon);
        assert_eq!(standing(None, today, 60).status, Status::NoDate);
    }

    #[test]
    fn sort_puts_oldest_expired_first() {
        let today = d(2026, 12, 13);
        let mut v = vec![
            ("c", standing(Some(d(2027, 7, 18)), today, 60)),
            ("b", standing(Some(d(2026, 12, 9)), today, 60)),
            ("a", standing(Some(d(2026, 9, 8)), today, 60)),
            ("d", standing(Some(d(2027, 2, 3)), today, 60)),
            ("e", standing(None, today, 60)),
        ];
        v.sort_by_key(|(n, s)| sort_key(s, n));
        assert_eq!(v.iter().map(|(n, _)| *n).collect::<String>(), "abdce");
    }

    #[test]
    fn priority_colors_follow_the_four_values() {
        assert_eq!(priority_class("Bắt buộc theo quy định nhà nước"), "pr-red");
        assert_eq!(priority_class("Khuyến cáo NCC"), "pr-purple");
        assert_eq!(priority_class("Đề xuất vận hành"), "pr-slate");
        assert_eq!(priority_class("Không bắt buộc"), "pr-green");
        assert_eq!(priority_class("Khác"), "pr-none");
        assert_eq!(priority_class(""), "pr-none");
    }

    #[test]
    fn kind_labels_have_colors() {
        assert_eq!(kind_class("Giấy phép"), "ty-gp");
        assert_eq!(kind_class("KIỂM ĐỊNH"), "ty-kd");
        assert_eq!(kind_class("Hợp đồng"), "ty-hd");
        assert_eq!(kind_class("Bảo hành"), "ty-bh");
        assert_eq!(kind_class("Khác"), "ty-x");
    }

    fn c(t: &str) -> Cell {
        Cell { text: t.into(), ..Default::default() }
    }
    fn n(t: &str, v: f64) -> Cell {
        Cell { text: t.into(), number: Some(v), chip_uri: None }
    }
    fn chip(t: &str, uri: &str) -> Cell {
        Cell { text: t.into(), number: None, chip_uri: Some(uri.into()) }
    }

    fn header() -> Vec<Cell> {
        ["STT", "Danh mục", "Loại hồ sơ", "Mức độ ưu tiên", "Tần suất", "Tình trạng", "Ngày bắt đầu", "Ngày kết thúc", "Đơn giá", "File", "Ghi chú"]
            .iter()
            .map(|h| c(h))
            .collect()
    }

    fn sample_grid() -> Vec<Vec<Cell>> {
        let end = d(2026, 12, 9);
        vec![
            header(),
            vec![
                c("8"), c("Hệ thống gaz"), c("Kiểm định"), c("Bắt buộc theo quy định nhà nước"), c("1 năm"), c("Hết hạn (4 ngày)"),
                n("09/12/2025", d(2025, 12, 9).serial()), n("09/12/2026", end.serial()), n("3.200.000", 3_200_000.0),
                chip("Kiem Dinh Gas 2026.pdf", "https://drive.google.com/file/d/AAAAAAAAAAAAAAAAAAAA/view"), c(""),
            ],
            vec![c(""), c(""), c(""), c(""), c(""), c(""), c(""), c(""), c(""), c(""), c("")],
            vec![c("9"), c("Hệ thống lạnh"), c("Kiểm định")],
        ]
    }

    #[test]
    fn table_is_read_by_header_names() {
        let t = parse_table(&sample_grid()).unwrap();
        assert_eq!(t.header_row, 1);
        assert_eq!(t.rows.len(), 2);
        let r = &t.rows[0];
        assert_eq!((r.row, r.stt.as_str(), r.name.as_str(), r.kind.as_str()), (2, "8", "Hệ thống gaz", "Kiểm định"));
        assert_eq!(r.end, Some(d(2026, 12, 9)));
        assert_eq!(r.start, Some(d(2025, 12, 9)));
        assert_eq!(r.price, Some(3_200_000.0));
        assert_eq!(r.file_uri.as_deref(), Some("https://drive.google.com/file/d/AAAAAAAAAAAAAAAAAAAA/view"));
        // dòng trống ở giữa bị bỏ qua; dòng ngắn (thiếu ô) vẫn đọc được
        assert_eq!(t.rows[1].row, 4);
        assert_eq!(t.rows[1].end, None);
        assert_eq!(t.last_row, 4);
        assert_eq!(t.max_stt, 9);
        assert_eq!(t.cols.status, Some(5));
    }

    #[test]
    fn header_may_be_below_a_title_row() {
        let mut g = vec![vec![c("DANH MỤC HỒ SƠ KỸ THUẬT")]];
        g.extend(sample_grid());
        let t = parse_table(&g).unwrap();
        assert_eq!(t.header_row, 2);
        assert_eq!(t.rows[0].row, 3);
    }

    #[test]
    fn missing_columns_are_named() {
        let mut g = sample_grid();
        g[0][7] = c("Hạn chót khác");
        let e = parse_table(&g).unwrap_err();
        assert_eq!(e, TableError::MissingColumns(vec!["Ngày kết thúc"]));
        assert!(e.message().contains("Ngày kết thúc"));
        assert_eq!(parse_table(&[vec![c("abc")]]).unwrap_err(), TableError::NoHeader);
        assert_eq!(parse_table(&[]).unwrap_err(), TableError::NoHeader);
    }

    #[test]
    fn row_keys_avoid_duplicates() {
        let mut t = parse_table(&sample_grid()).unwrap();
        assert_eq!(row_keys(&t.rows), vec!["8", "9"]);
        t.rows[1].stt = "8".into();
        assert_eq!(row_keys(&t.rows), vec!["r2", "r4"]);
        t.rows[1].stt = String::new();
        assert_eq!(row_keys(&t.rows), vec!["8", "r4"]);
    }

    #[test]
    fn drive_links_are_parsed() {
        let id = "1AbCdEfGhIjKlMnOpQrStUvWxYz012345";
        assert_eq!(drive_file_id(&format!("https://drive.google.com/file/d/{id}/view?usp=drivesdk")).as_deref(), Some(id));
        assert_eq!(drive_file_id(&format!("https://drive.google.com/open?id={id}")).as_deref(), Some(id));
        assert_eq!(drive_file_id("https://example.com/x"), None);
        assert_eq!(parse_folder_input(&format!("https://drive.google.com/drive/folders/{id}?lfhs=2")).unwrap(), id);
        assert_eq!(parse_folder_input(id).unwrap(), id);
        assert!(parse_folder_input("hello world").is_err());
        assert!(parse_folder_input("").is_err());
    }

    #[test]
    fn folders_match_without_case_or_marks() {
        let items = vec![
            Named { id: "1".into(), name: "Hệ thống gaz".into() },
            Named { id: "2".into(), name: "KIỂM ĐỊNH".into() },
        ];
        assert!(matches!(find_by_name(&items, "he thong GAZ"), Found::One(n) if n.id == "1"));
        assert!(matches!(find_by_name(&items, "Kiểm định"), Found::One(n) if n.id == "2"));
        assert!(matches!(find_by_name(&items, "Hệ thống lạnh"), Found::None));
        assert!(matches!(find_by_name(&items, ""), Found::None));
        let dup = vec![Named { id: "1".into(), name: "Gaz".into() }, Named { id: "2".into(), name: "gaz".into() }];
        assert!(matches!(find_by_name(&dup, "GAZ"), Found::Many(v) if v.len() == 2));
    }

    #[test]
    fn names_are_cleaned_and_made_unique() {
        assert_eq!(clean_folder_name("  Hệ  thống   PCCC ").unwrap(), "Hệ thống PCCC");
        assert!(clean_folder_name("").is_err());
        assert!(clean_folder_name("a/b").is_err());
        assert!(clean_folder_name(&"x".repeat(101)).is_err());
        assert_eq!(clean_file_name("C:\\tmp\\Kiem Dinh Gas 2027.PDF").unwrap(), "Kiem Dinh Gas 2027.PDF");
        assert_eq!(clean_file_name("../../etc/passwd.pdf").unwrap(), "passwd.pdf");
        assert!(clean_file_name("virus.exe").is_err());
        assert!(clean_file_name("noext").is_err());
        assert!(clean_file_name(".pdf").is_err());
        let ex = vec!["a.pdf".to_string(), "a (2).pdf".to_string()];
        assert_eq!(unique_name(&ex, "b.pdf"), "b.pdf");
        assert_eq!(unique_name(&ex, "a.pdf"), "a (3).pdf");
        assert_eq!(unique_name(&ex, "A.PDF"), "A (3).PDF");
    }

    #[test]
    fn renew_writes_only_the_four_cells_and_never_status() {
        let t = parse_table(&sample_grid()).unwrap();
        let w = renew_cells(&t.cols, d(2026, 12, 9), d(2027, 12, 9), Some(3_500_000.0), "https://drive.google.com/file/d/X/view");
        let cols: Vec<usize> = w.iter().map(|c| c.col).collect();
        assert_eq!(cols, vec![6, 7, 8, 9]);
        assert!(!cols.contains(&t.cols.status.unwrap()));
        assert_eq!(w[1].value, CellValue::Number(d(2027, 12, 9).serial()));
        assert!(matches!(w[3].value, CellValue::Chip(_)));
        // không nhập đơn giá thì không đụng ô đơn giá
        let w = renew_cells(&t.cols, d(2026, 12, 9), d(2027, 12, 9), None, "u");
        assert_eq!(w.iter().map(|c| c.col).collect::<Vec<_>>(), vec![6, 7, 9]);
    }

    #[test]
    fn new_row_has_next_stt_and_skips_status() {
        let t = parse_table(&sample_grid()).unwrap();
        let it = NewItem {
            name: "Hệ thống PCCC".into(), kind: "Kiểm định".into(), priority: "Không bắt buộc".into(), freq: "1 năm".into(),
            start: d(2026, 12, 15), end: d(2027, 12, 15), price: None, note: String::new(),
        };
        let w = new_row_cells(&t.cols, t.max_stt + 1, &it, "u");
        let cols: Vec<usize> = w.iter().map(|c| c.col).collect();
        assert_eq!(cols, vec![0, 1, 2, 3, 4, 6, 7, 9]);
        assert_eq!(w[0].value, CellValue::Number(10.0));
        assert!(!cols.contains(&5));
    }

    #[test]
    fn money_is_formatted_and_parsed() {
        assert_eq!(money_vn(3_200_000.0), "3.200.000");
        assert_eq!(money_vn(950.0), "950");
        assert_eq!(parse_money("3.200.000 đ").unwrap(), Some(3_200_000.0));
        assert_eq!(parse_money("3,200,000").unwrap(), Some(3_200_000.0));
        assert_eq!(parse_money("  ").unwrap(), None);
        assert!(parse_money("abc").is_err());
        assert!(parse_money("-5").is_err());
    }

    #[test]
    fn only_pdf_and_images_are_shown_inline() {
        assert!(inline_viewable("application/pdf"));
        assert!(inline_viewable("image/png"));
        assert!(!inline_viewable("image/svg+xml"));
        assert!(!inline_viewable("text/html"));
        assert!(!inline_viewable("application/vnd.openxmlformats-officedocument.wordprocessingml.document"));
        assert_eq!(view_kind("a.pdf", "application/pdf"), "pdf");
        assert_eq!(view_kind("Sheet", "application/vnd.google-apps.spreadsheet"), "pdf");
        assert_eq!(view_kind("a.jpg", "image/jpeg"), "anh");
        assert_eq!(view_kind("a.docx", "application/octet-stream"), "word");
        assert_eq!(view_kind("a.XLSX", ""), "bang");
        assert_eq!(view_kind("a.xls", "application/vnd.ms-excel"), "bang");
        assert_eq!(view_kind("a.doc", "application/msword"), "");
        assert_eq!(view_kind("a.svg", "image/svg+xml"), "");
        assert_eq!(mime_for_ext("a.JPG"), "image/jpeg");
    }
}
