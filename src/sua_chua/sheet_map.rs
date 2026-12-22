//! Ánh xạ giữa yêu cầu sửa chữa và dòng Google Sheet (hàm thuần, có test; không gọi mạng, không đụng database).
//!
//! Cột được nhận theo TÊN tiêu đề (không theo vị trí), nên người dùng đổi thứ tự cột hay thêm cột riêng đều không sao.
//! Sheet thiếu tiêu đề bắt buộc thì app dừng đồng bộ và báo tên cột (`missing_message`), KHÔNG tự thêm cột (người dùng: "không được thêm cột ở sheet", 22/12/2026). Ghi bằng `RAW` nên chữ bắt đầu bằng `=` không bị Sheet hiểu thành công thức.

use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    Timestamp,
    Department,
    Requester,
    TargetLocation,
    Description,
    Quantity,
    Priority,
    RequestPhotos,
    Confirm,
    StartDate,
    EndDate,
    Result,
    ResultPhotos,
    TechReply,
    NotDoneReason,
    // Cột thêm vào (chuẩn hóa dữ liệu)
    Code,
    Category,
    Target,
    EquipmentCode,
    Area,
    LocationDetail,
    Status,
}

/// (trường, tiêu đề chuẩn khi tự tạo, các mẫu nhận diện đã bỏ dấu viết thường). Mẫu khớp nếu tiêu đề chuẩn hóa CHỨA mẫu.
/// Thứ tự quan trọng: mẫu cụ thể đứng trước mẫu chung.
pub const SCHEMA: &[(Field, &str, &[&str])] = &[
    (Field::Timestamp, "Timestamp", &["timestamp", "dau thoi gian", "thoi gian gui"]),
    (Field::Department, "BỘ PHẬN YÊU CẦU", &["bo phan yeu cau", "bo phan"]),
    (Field::Requester, "NGƯỜI YÊU CẦU", &["nguoi yeu cau", "nguoi de nghi"]),
    (Field::TargetLocation, "HẠNG MỤC SỬA CHỮA YÊU CẦU - VỊ TRÍ", &["hang muc sua chua yeu cau", "hang muc sua chua"]),
    (Field::Description, "MÔ TẢ CHI TIẾT TÌNH TRẠNG TTB/CCDC", &["mo ta chi tiet", "mo ta tinh trang"]),
    (Field::Quantity, "SỐ LƯỢNG CẦN BẢO TRÌ", &["so luong"]),
    (Field::Priority, "MỨC ĐỘ YÊU CẦU", &["muc do yeu cau", "muc do"]),
    (Field::RequestPhotos, "HÌNH ẢNH TTB", &["hinh anh ttb", "hinh anh thiet bi"]),
    (Field::Confirm, "BP TECH XÁC NHẬN THÔNG TIN", &["xac nhan thong tin", "bp tech xac nhan"]),
    (Field::StartDate, "NGÀY BẮT ĐẦU BẢO TRÌ", &["ngay bat dau"]),
    (Field::EndDate, "NGÀY KẾT THÚC BẢO TRÌ", &["ngay ket thuc"]),
    (Field::ResultPhotos, "HÌNH ẢNH HOÀN THÀNH", &["hinh anh hoan thanh"]),
    (Field::TechReply, "PHẢN HỒI TỪ BP KỸ THUẬT (Mua vật tư, thiết bị)", &["phan hoi tu bp", "phan hoi tu"]),
    (Field::NotDoneReason, "NẾU LÍ DO KHÔNG THỰC HIỆN", &["ly do khong thuc hien", "neu li do", "neu ly do"]),
    (Field::Result, "KẾT QUẢ", &["ket qua"]),
    (Field::Code, "MÃ YÊU CẦU", &["ma yeu cau", "ma phieu"]),
    (Field::Category, "PHÂN LOẠI HẠNG MỤC", &["phan loai hang muc", "phan loai"]),
    (Field::Target, "ĐỐI TƯỢNG", &["doi tuong"]),
    (Field::EquipmentCode, "MÃ THIẾT BỊ", &["ma thiet bi"]),
    (Field::Area, "KHU VỰC", &["khu vuc"]),
    (Field::LocationDetail, "VỊ TRÍ CHI TIẾT", &["vi tri chi tiet"]),
    (Field::Status, "TRẠNG THÁI", &["trang thai"]),
];

/// Cột có cũng được, không có thì app bỏ qua (người dùng chọn 1c, 22/12/2026: không thêm cột nào vào Sheet 15 cột).
/// Không có MÃ YÊU CẦU thì nhận dòng theo nội dung (`match_rows`).
pub const OPTIONAL: [Field; 7] = [Field::Code, Field::Category, Field::Target, Field::EquipmentCode, Field::Area, Field::LocationDetail, Field::Status];

/// Bỏ dấu tiếng Việt, viết thường, gộp mọi ký tự không phải chữ/số thành một dấu cách.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = true;
    for c in s.nfd() {
        if ('\u{0300}'..='\u{036f}').contains(&c) {
            continue;
        }
        let c = match c {
            'đ' | 'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim_end().to_string()
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Columns {
    pub index: HashMap<Field, usize>,
    /// Số cột của hàng tiêu đề (sau khi thêm cột còn thiếu)
    pub width: usize,
}

/// Nhận cột theo tiêu đề. Trả về cột đã nhận và danh sách (chỉ số cột, tiêu đề) bắt buộc còn THIẾU ở hàng tiêu đề.
/// Mỗi cột Sheet chỉ gán cho một trường (trường đứng trước trong SCHEMA thắng).
pub fn plan_headers(header: &[String]) -> (Columns, Vec<(usize, String)>) {
    let folded: Vec<String> = header.iter().map(|h| fold(h)).collect();
    let mut taken = vec![false; header.len()];
    let mut index = HashMap::new();
    // Khớp chính xác trước, rồi mới khớp "chứa", để "KẾT QUẢ" không nuốt "HÌNH ẢNH HOÀN THÀNH"/"…KẾT THÚC…"
    for exact in [true, false] {
        for (field, _, pats) in SCHEMA {
            if index.contains_key(field) {
                continue;
            }
            let hit = folded.iter().enumerate().find(|(i, h)| {
                !taken[*i] && !h.is_empty() && pats.iter().any(|p| if exact { h == p } else { h.contains(p) })
            });
            if let Some((i, _)) = hit {
                taken[i] = true;
                index.insert(*field, i);
            }
        }
    }
    let mut width = header.len();
    // Hàng tiêu đề có thể có ô trống ở cuối: bỏ ô trống cuối khi tính chỗ thêm
    while width > 0 && header[width - 1].trim().is_empty() {
        width -= 1;
    }
    let mut add = Vec::new();
    for (field, title, _) in SCHEMA {
        if !index.contains_key(field) && !OPTIONAL.contains(field) {
            index.insert(*field, width);
            add.push((width, title.to_string()));
            width += 1;
        }
    }
    (Columns { index, width: width.max(header.len()) }, add)
}

/// Câu báo khi Sheet thiếu cột (None = đủ cột). App không tự thêm cột vào Sheet của người dùng.
pub fn missing_message(add: &[(usize, String)]) -> Option<String> {
    (!add.is_empty()).then(|| {
        let names = add.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(", ");
        format!("Sheet thiếu {} cột: {names}. App không tự thêm cột nên chưa đồng bộ; yêu cầu vẫn lưu trong app.", add.len())
    })
}

/// Ký hiệu cột kiểu A, B, ..., Z, AA (chỉ số từ 0).
pub fn col_letter(mut i: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (i % 26) as u8) as char);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s
}

/// Địa chỉ A1 của một dòng (dòng từ 1): `'Tab'!A5:K5`.
pub fn row_range(tab: &str, row1: usize, last_col: usize) -> String {
    format!("{}!A{row1}:{}{row1}", quote_tab(tab), col_letter(last_col))
}

/// Tìm tab thật trong file ứng với tên người dùng nhập: khớp đúng trước, rồi khớp không phân biệt hoa/thường, dấu tiếng Việt,
/// dấu cách thừa và loại gạch nối. `Err` mang danh sách tab hiện có (hoặc rỗng nếu file không có tab nào).
pub fn resolve_tab(wanted: &str, titles: &[String]) -> Result<String, Vec<String>> {
    let w = wanted.trim();
    if let Some(t) = titles.iter().find(|t| t.as_str() == w) {
        return Ok(t.clone());
    }
    let key = fold(w);
    if !key.is_empty() {
        let hits: Vec<&String> = titles.iter().filter(|t| fold(t) == key).collect();
        if hits.len() == 1 {
            return Ok(hits[0].clone());
        }
    }
    Err(titles.to_vec())
}

pub fn quote_tab(tab: &str) -> String {
    format!("'{}'", tab.replace('\'', "''"))
}

/// Dữ liệu của một yêu cầu để ghi ra Sheet (đã là chữ hiển thị, giờ Việt Nam).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SheetRow {
    pub code: String,
    pub timestamp: String,
    pub department: String,
    pub requester: String,
    pub category: String,
    pub target: String,
    pub equipment_code: String,
    pub area: String,
    pub location_detail: String,
    pub description: String,
    pub quantity_text: String,
    pub priority: String,
    pub request_photos: String,
    pub confirm: String,
    pub start_date: String,
    pub end_date: String,
    pub result: String,
    pub result_photos: String,
    pub tech_reply: String,
    pub not_done_reason: String,
    pub status: String,
}

impl SheetRow {
    fn value(&self, f: Field) -> String {
        match f {
            Field::Timestamp => self.timestamp.clone(),
            Field::Department => self.department.clone(),
            Field::Requester => self.requester.clone(),
            Field::TargetLocation => {
                let loc = crate::sua_chua::logic::location_text(&self.area, &self.location_detail);
                match (self.target.trim(), loc.as_str()) {
                    (t, "") => t.to_string(),
                    ("", l) => l.to_string(),
                    (t, l) => format!("{t} - {l}"),
                }
            }
            Field::Description => self.description.clone(),
            Field::Quantity => self.quantity_text.clone(),
            Field::Priority => self.priority.clone(),
            Field::RequestPhotos => self.request_photos.clone(),
            Field::Confirm => self.confirm.clone(),
            Field::StartDate => self.start_date.clone(),
            Field::EndDate => self.end_date.clone(),
            Field::Result => self.result.clone(),
            Field::ResultPhotos => self.result_photos.clone(),
            Field::TechReply => self.tech_reply.clone(),
            Field::NotDoneReason => self.not_done_reason.clone(),
            Field::Code => self.code.clone(),
            Field::Category => self.category.clone(),
            Field::Target => self.target.clone(),
            Field::EquipmentCode => self.equipment_code.clone(),
            Field::Area => self.area.clone(),
            Field::LocationDetail => self.location_detail.clone(),
            Field::Status => self.status.clone(),
        }
    }
}

/// Dòng mới ghi vào Sheet: đủ `cols.width` ô.
pub fn new_row(r: &SheetRow, cols: &Columns) -> Vec<String> {
    let mut v = vec![String::new(); cols.width];
    for (f, i) in &cols.index {
        v[*i] = r.value(*f);
    }
    v
}

/// Cập nhật dòng đã có: chỉ đổi các ô thuộc cột đã nhận, GIỮ NGUYÊN cột riêng của người dùng.
pub fn overlay_row(existing: &[String], r: &SheetRow, cols: &Columns) -> Vec<String> {
    let mut v: Vec<String> = existing.to_vec();
    if v.len() < cols.width {
        v.resize(cols.width, String::new());
    }
    for (f, i) in &cols.index {
        v[*i] = r.value(*f);
    }
    v
}

/// Dòng trong Sheet do người khác nhập (Google Form hay tay) mà app chưa quản lý (cột Mã yêu cầu trống).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportRow {
    /// Dòng 1-based trong Sheet
    pub row1: usize,
    pub reported_at: Option<chrono::NaiveDateTime>,
    pub department: String,
    pub requester: String,
    pub target_location: String,
    pub description: String,
    pub quantity: i64,
    pub priority: &'static str,
    pub photo_links: String,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub result: String,
    pub tech_reply: String,
    pub not_done_reason: String,
    pub fingerprint: String,
}

fn cell<'a>(row: &'a [String], cols: &Columns, f: Field) -> &'a str {
    cols.index.get(&f).and_then(|i| row.get(*i)).map(|s| s.trim()).unwrap_or("")
}

/// Ngày giờ kiểu Việt Nam `dd/MM/yyyy HH:mm:ss` (cũng nhận `dd/MM/yyyy`, `yyyy-MM-dd`, có/không giây).
pub fn parse_datetime(s: &str) -> Option<chrono::NaiveDateTime> {
    use chrono::{NaiveDate, NaiveDateTime};
    let s = s.trim();
    for fmt in ["%d/%m/%Y %H:%M:%S", "%d/%m/%Y %H:%M", "%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%d-%m-%Y %H:%M:%S"] {
        if let Ok(d) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(d);
        }
    }
    for fmt in ["%d/%m/%Y", "%Y-%m-%d", "%d-%m-%Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(s, fmt) {
            return d.and_hms_opt(0, 0, 0);
        }
    }
    None
}

pub fn priority_from_text(s: &str) -> &'static str {
    let f = fold(s);
    if f.contains("cap thiet") || f.contains("gap") || f.contains("khan") {
        "URGENT"
    } else if f.contains("thang") {
        "MONTHLY"
    } else {
        "WEEKLY"
    }
}

/// Số lượng trong ô (lấy số đầu tiên; không có thì 1; giới hạn 1..=100000).
pub fn quantity_from_text(s: &str) -> i64 {
    let digits: String = s.trim().chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<i64>().unwrap_or(1).clamp(1, 100_000)
}

/// Vân tay chống nhập trùng: cùng thời điểm, bộ phận, người yêu cầu, hạng mục và mô tả thì coi là một yêu cầu.
pub fn fingerprint(ts: &str, dept: &str, requester: &str, target: &str, desc: &str) -> String {
    use sha2::{Digest, Sha256};
    let joined = [ts, dept, requester, target, desc].iter().map(|s| fold(s)).collect::<Vec<_>>().join("|");
    hex::encode(Sha256::digest(joined.as_bytes()))
}

/// "Dấu" của một dòng Sheet: như `fingerprint`, thời điểm đưa về một dạng để `8:05:00` và `08:05:00` là một.
pub fn row_key(row: &[String], cols: &Columns) -> String {
    let ts = cell(row, cols, Field::Timestamp);
    let ts = parse_datetime(ts).map_or_else(|| ts.to_string(), |d| d.format("%d/%m/%Y %H:%M:%S").to_string());
    fingerprint(&ts, cell(row, cols, Field::Department), cell(row, cols, Field::Requester), cell(row, cols, Field::TargetLocation), cell(row, cols, Field::Description))
}

/// Phiếu trong app để dò dòng khi Sheet không có cột MÃ YÊU CẦU.
#[derive(Debug, Clone, Default)]
pub struct Known {
    pub code: String,
    /// Thời điểm báo, `dd/MM/yyyy HH:mm:ss`
    pub ts: String,
    pub keys: Vec<String>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Matched {
    /// Mã phiếu -> dòng (1-based)
    pub rows: HashMap<String, usize>,
    /// Dòng chưa có trong app
    pub new: Vec<ImportRow>,
    /// (mã phiếu, dấu mới): dòng bị sửa tay, nhận ra theo thời điểm
    pub learned: Vec<(String, String)>,
}

/// Nhận dòng theo nội dung: đúng dấu đã nhớ trước; không có thì theo thời điểm (đến giây), chỉ khi đúng MỘT dòng lạ và đúng
/// MỘT phiếu chưa có dòng cùng thời điểm đó. Dòng chép lặp y hệt chỉ tính dòng đầu.
pub fn match_rows(data: &[Vec<String>], first_row1: usize, cols: &Columns, known: &[Known]) -> Matched {
    let by_key: HashMap<&str, &Known> = known.iter().flat_map(|k| k.keys.iter().map(move |x| (x.as_str(), k))).collect();
    let mut out = Matched::default();
    let mut unknown = Vec::new();
    for imp in find_imports(data, first_row1, cols) {
        let row = &data[imp.row1 - first_row1];
        let key = row_key(row, cols);
        match by_key.get(key.as_str()) {
            Some(k) => {
                out.rows.entry(k.code.clone()).or_insert(imp.row1);
            }
            None => unknown.push((imp, key)),
        }
    }
    let mut lines_at: HashMap<chrono::NaiveDateTime, usize> = HashMap::new();
    for t in unknown.iter().filter_map(|(i, _)| i.reported_at) {
        *lines_at.entry(t).or_default() += 1;
    }
    let mut free_at: HashMap<chrono::NaiveDateTime, Vec<&Known>> = HashMap::new();
    for k in known.iter().filter(|k| !out.rows.contains_key(&k.code)) {
        if let Some(t) = parse_datetime(&k.ts) {
            free_at.entry(t).or_default().push(k);
        }
    }
    for (imp, key) in unknown {
        // Chỉ có ngày (0 giờ) thì không đủ để nhận ra
        let at = imp.reported_at.filter(|t| t.time() != chrono::NaiveTime::MIN && lines_at[t] == 1);
        match at.and_then(|t| free_at.get(&t)).map(|v| v.as_slice()) {
            Some([k]) => {
                out.rows.insert(k.code.clone(), imp.row1);
                out.learned.push((k.code.clone(), key));
            }
            _ => out.new.push(imp),
        }
    }
    out
}

/// Tìm các dòng cần nhập (cột Mã yêu cầu trống và dòng có nội dung). `data` là các dòng dưới hàng tiêu đề,
/// `first_row1` là số dòng (1-based) của dòng đầu tiên trong `data`.
pub fn find_imports(data: &[Vec<String>], first_row1: usize, cols: &Columns) -> Vec<ImportRow> {
    let mut out = Vec::new();
    for (k, row) in data.iter().enumerate() {
        if !cell(row, cols, Field::Code).is_empty() {
            continue;
        }
        let description = cell(row, cols, Field::Description);
        let target_location = cell(row, cols, Field::TargetLocation);
        // Dòng trống hoặc chưa có nội dung yêu cầu thì bỏ qua
        if description.is_empty() && target_location.is_empty() {
            continue;
        }
        let ts = cell(row, cols, Field::Timestamp);
        let dept = cell(row, cols, Field::Department);
        let requester = cell(row, cols, Field::Requester);
        out.push(ImportRow {
            row1: first_row1 + k,
            reported_at: parse_datetime(ts),
            department: dept.to_string(),
            requester: requester.to_string(),
            target_location: target_location.to_string(),
            description: description.to_string(),
            quantity: quantity_from_text(cell(row, cols, Field::Quantity)),
            priority: priority_from_text(cell(row, cols, Field::Priority)),
            photo_links: cell(row, cols, Field::RequestPhotos).to_string(),
            start_date: parse_datetime(cell(row, cols, Field::StartDate)).map(|d| d.date()),
            end_date: parse_datetime(cell(row, cols, Field::EndDate)).map(|d| d.date()),
            result: cell(row, cols, Field::Result).to_string(),
            tech_reply: cell(row, cols, Field::TechReply).to_string(),
            not_done_reason: cell(row, cols, Field::NotDoneReason).to_string(),
            fingerprint: fingerprint(ts, dept, requester, target_location, description),
        });
    }
    out
}

/// Trạng thái của yêu cầu nhập từ Sheet: dòng có ngày kết thúc hoặc kết quả là đã đóng; có ngày bắt đầu là đang sửa.
pub fn imported_status(r: &ImportRow) -> &'static str {
    let res = fold(&r.result);
    if r.end_date.is_some() || !res.is_empty() {
        if res.contains("khong thuc hien") || res.contains("tu choi") || (!r.not_done_reason.trim().is_empty() && !res.contains("hoan") && !res.contains("binh thuong") && !res.contains("xong")) {
            "NOT_DONE"
        } else {
            "DONE"
        }
    } else if r.start_date.is_some() {
        "IN_PROGRESS"
    } else {
        "OPEN"
    }
}

/// Mã hạng mục trong ô "HẠNG MỤC - VỊ TRÍ" cũ: tách "Tên - vị trí" ở dấu gạch ngang đầu tiên có khoảng trắng hai bên.
pub fn split_target_location(s: &str) -> (String, String) {
    match s.split_once(" - ") {
        Some((t, l)) => (t.trim().to_string(), l.trim().to_string()),
        None => (s.trim().to_string(), String::new()),
    }
}

/// Đọc cột "Mã yêu cầu" của các dòng dữ liệu: mã -> dòng (1-based).
pub fn code_rows(data: &[Vec<String>], first_row1: usize, cols: &Columns) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for (k, row) in data.iter().enumerate() {
        let c = cell(row, cols, Field::Code);
        if !c.is_empty() {
            m.insert(c.to_string(), first_row1 + k);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    const USER_HEADER: [&str; 15] = [
        "Timestamp",
        "BỘ PHẬN YÊU CẦU",
        "NGƯỜI YÊU CẦU",
        "HẠNG MỤC SỬA CHỮA YÊU CẦU - VỊ TRÍ",
        "MÔ TẢ CHI TIẾT TÌNH TRẠNG TTB/CCDC",
        "SỐ LƯỢNG CẦN BẢO TRÌ",
        "MỨC ĐỘ YÊU CẦU",
        "HÌNH ẢNH TTB",
        "BP TECH XÁC NHẬN THÔNG TIN",
        "NGÀY BẮT ĐẦU BẢO TRÌ",
        "NGÀY KẾT THÚC BẢO TRÌ",
        "KẾT QUẢ",
        "HÌNH ẢNH HOÀN THÀNH",
        "PHẢN HỒI TỪ BP KỶ THUẬT (Mua vật tư, thiết bị)",
        "NẾU LÍ DO KHÔNG THỰC HIỆN",
    ];

    fn with_code() -> Vec<String> {
        let mut v = h(&USER_HEADER);
        v.push("MÃ YÊU CẦU".into());
        v
    }

    #[test]
    fn fold_removes_vietnamese_marks() {
        assert_eq!(fold("PHẢN HỒI TỪ BP KỶ THUẬT (Mua vật tư)"), "phan hoi tu bp ky thuat mua vat tu");
        assert_eq!(fold("  Đèn  –  Cửa "), "den cua");
        assert_eq!(fold("NẾU LÍ DO KHÔNG THỰC HIỆN"), "neu li do khong thuc hien");
    }

    #[test]
    fn users_template_needs_no_new_column() {
        let header = h(&USER_HEADER);
        let (cols, add) = plan_headers(&header);
        // 15 cột của người dùng nhận đủ, đúng vị trí
        assert_eq!(cols.index[&Field::Timestamp], 0);
        assert_eq!(cols.index[&Field::TargetLocation], 3);
        assert_eq!(cols.index[&Field::Result], 11, "KẾT QUẢ không nuốt cột khác");
        assert_eq!(cols.index[&Field::ResultPhotos], 12);
        assert_eq!(cols.index[&Field::TechReply], 13, "chấp nhận lỗi chính tả KỶ");
        assert_eq!(cols.index[&Field::NotDoneReason], 14);
        assert_eq!(cols.index[&Field::EndDate], 10);
        // đủ cột bắt buộc; 7 cột kia bỏ qua
        assert_eq!(add, []);
        assert_eq!(cols.width, 15);
        assert!(OPTIONAL.iter().all(|f| !cols.index.contains_key(f)));
    }

    #[test]
    fn reordered_and_extra_columns_are_respected() {
        let header = h(&["Ghi chú riêng", "MÃ YÊU CẦU", "Mức độ yêu cầu", "Timestamp"]);
        let (cols, add) = plan_headers(&header);
        assert_eq!(cols.index[&Field::Code], 1);
        assert_eq!(cols.index[&Field::Priority], 2);
        assert_eq!(cols.index[&Field::Timestamp], 3);
        assert!(add.iter().all(|(i, _)| *i >= 4));
        // cột riêng không bị nhận nhầm
        assert!(!cols.index.values().any(|i| *i == 0));
    }

    #[test]
    fn empty_header_misses_every_required_column() {
        let (cols, add) = plan_headers(&[]);
        assert_eq!(add.len(), SCHEMA.len() - OPTIONAL.len());
        assert_eq!(cols.width, SCHEMA.len() - OPTIONAL.len());
        assert_eq!(add[0], (0, "Timestamp".to_string()));
    }

    #[test]
    fn column_letters() {
        assert_eq!(col_letter(0), "A");
        assert_eq!(col_letter(25), "Z");
        assert_eq!(col_letter(26), "AA");
        assert_eq!(col_letter(27), "AB");
        assert_eq!(col_letter(701), "ZZ");
        assert_eq!(col_letter(702), "AAA");
        assert_eq!(row_range("Phiếu 'SC'", 5, 10), "'Phiếu ''SC'''!A5:K5");
    }

    fn sample() -> SheetRow {
        SheetRow {
            code: "SC-2026-000007".into(),
            timestamp: "11/12/2026 08:30:00".into(),
            department: "Bếp".into(),
            requester: "Nguyễn A".into(),
            category: "Cơ sở vật chất".into(),
            target: "Cửa".into(),
            area: "Sảnh Diamond".into(),
            location_detail: "cửa thoát hiểm trái".into(),
            description: "=HYPERLINK(\"http://x\")".into(),
            quantity_text: "2 cái".into(),
            priority: "Cấp thiết".into(),
            ..Default::default()
        }
    }

    #[test]
    fn new_row_follows_user_columns() {
        let mut header = h(&USER_HEADER);
        header.extend(["KHU VỰC", "MÃ YÊU CẦU"].map(String::from));
        let (cols, _) = plan_headers(&header);
        let row = new_row(&sample(), &cols);
        assert_eq!(row.len(), cols.width);
        assert_eq!(row[0], "11/12/2026 08:30:00");
        assert_eq!(row[3], "Cửa - Sảnh Diamond · cửa thoát hiểm trái");
        assert_eq!(row[6], "Cấp thiết");
        assert_eq!(row[cols.index[&Field::Code]], "SC-2026-000007");
        assert_eq!(row[cols.index[&Field::Area]], "Sảnh Diamond");
    }

    #[test]
    fn overlay_keeps_users_own_columns() {
        let header = h(&["Ghi chú riêng", "MÃ YÊU CẦU", "TRẠNG THÁI"]);
        let (cols, _) = plan_headers(&header);
        let existing = vec!["của tôi".to_string(), "SC-2026-000007".to_string(), "Mới".to_string()];
        let mut r = sample();
        r.status = "Đang sửa".into();
        let v = overlay_row(&existing, &r, &cols);
        assert_eq!(v[0], "của tôi", "cột riêng giữ nguyên");
        assert_eq!(v[cols.index[&Field::Status]], "Đang sửa");
        assert_eq!(v.len(), cols.width);
    }

    #[test]
    fn parses_vietnamese_dates_and_numbers() {
        let d = parse_datetime("11/12/2026 08:30:05").unwrap();
        assert_eq!(d.to_string(), "2026-12-11 08:30:05");
        assert_eq!(parse_datetime("05/01/2026").unwrap().to_string(), "2026-01-05 00:00:00");
        assert!(parse_datetime("không phải ngày").is_none());
        assert_eq!(quantity_from_text("2 cái"), 2);
        assert_eq!(quantity_from_text(""), 1);
        assert_eq!(quantity_from_text("0"), 1);
        assert_eq!(quantity_from_text("999999999"), 100_000);
        assert_eq!(priority_from_text("Cấp thiết"), "URGENT");
        assert_eq!(priority_from_text("Kế hoạch tháng"), "MONTHLY");
        assert_eq!(priority_from_text("Kế hoạch tuần"), "WEEKLY");
        assert_eq!(priority_from_text(""), "WEEKLY");
    }

    #[test]
    fn imports_only_unmanaged_rows_and_dedupes_by_fingerprint() {
        let (cols, _) = plan_headers(&with_code());
        let code_col = cols.index[&Field::Code];
        let mut managed = vec![String::new(); cols.width];
        managed[code_col] = "SC-2026-000001".into();
        managed[4] = "đã quản lý".into();
        let mut form = vec![String::new(); cols.width];
        form[0] = "10/12/2026 09:00:00".into();
        form[1] = "Bếp".into();
        form[2] = "Lan".into();
        form[3] = "Bàn inox - Bếp nóng".into();
        form[4] = "Gãy chân".into();
        form[5] = "3".into();
        form[6] = "Kế hoạch tháng".into();
        form[10] = "12/12/2026".into();
        form[11] = "Hoạt động bình thường".into();
        let blank = vec![String::new(); cols.width];
        let data = vec![managed, form.clone(), blank];
        let imps = find_imports(&data, 2, &cols);
        assert_eq!(imps.len(), 1);
        let i = &imps[0];
        assert_eq!(i.row1, 3);
        assert_eq!(i.quantity, 3);
        assert_eq!(i.priority, "MONTHLY");
        assert_eq!(imported_status(i), "DONE");
        assert_eq!(split_target_location(&i.target_location), ("Bàn inox".to_string(), "Bếp nóng".to_string()));
        // cùng nội dung -> cùng vân tay; đổi chữ hoa/dấu cách vẫn trùng
        let again = find_imports(&[form], 9, &cols);
        assert_eq!(again[0].fingerprint, i.fingerprint);
        assert_eq!(fingerprint("10/12/2026 09:00:00", "BẾP", "lan", "Bàn inox - Bếp nóng", "gãy  chân"), i.fingerprint);
    }

    /// Sheet 15 cột, không có MÃ YÊU CẦU (người dùng chọn 1c)
    #[test]
    fn rows_are_matched_by_content() {
        let (cols, _) = plan_headers(&h(&USER_HEADER));
        let line = |ts: &str, target: &str, desc: &str| {
            let mut v = vec![String::new(); 15];
            (v[0], v[1], v[2], v[3], v[4]) = (ts.into(), "Bếp".into(), "Lan".into(), target.into(), desc.into());
            v
        };
        let known = |code: &str, ts: &str, row: &[String]| Known { code: code.into(), ts: ts.into(), keys: vec![row_key(row, &cols)] };
        let a = line("10/12/2026 08:05:07", "Cửa", "Kẹt");
        let b = line("10/12/2026 09:00:00", "Đèn", "Tắt");
        let k = [known("A", "10/12/2026 08:05:07", &a), known("B", "10/12/2026 09:00:00", &b)];
        let codes = |m: &Matched| (m.rows.get("A").copied(), m.rows.get("B").copied(), m.new.iter().map(|i| i.row1).collect::<Vec<_>>());
        // Đổi thứ tự dòng, cách viết giờ, hoa/thường: vẫn nhận ra; dòng chép lặp không thành dòng mới
        let m = match_rows(&[line("10/12/2026 09:00:00", "ĐÈN", "tắt"), line("10/12/2026 8:05:07", "Cửa", "Kẹt"), a.clone()], 2, &cols, &k);
        assert_eq!((codes(&m), m.learned.len()), ((Some(3), Some(2), vec![]), 0));
        // Sửa tay mô tả: nhận theo thời điểm, nhớ dấu mới; dòng thật sự mới vẫn là mới
        let edited = line("10/12/2026 08:05:07", "Cửa kho", "Kẹt, khó mở");
        let m = match_rows(&[edited.clone(), b.clone(), line("11/12/2026 10:00:00", "Cửa", "Kẹt")], 2, &cols, &k);
        assert_eq!(codes(&m), (Some(2), Some(3), vec![4]));
        assert_eq!(m.learned, [("A".to_string(), row_key(&edited, &cols))]);
        // Không chắc thì không đoán: hai dòng lạ cùng thời điểm; chỉ có ngày; phiếu cùng thời điểm đã có dòng của nó
        let m = match_rows(&[edited.clone(), line("10/12/2026 08:05:07", "Bàn", "Gãy")], 2, &cols, &k);
        assert_eq!(codes(&m), (None, None, vec![2, 3]));
        let day = line("10/12/2026", "Cửa", "Kẹt");
        assert_eq!(codes(&match_rows(&[line("10/12/2026", "Cửa", "Hỏng")], 2, &cols, &[known("A", "10/12/2026 00:00:00", &day)])).2, [2]);
        assert_eq!(codes(&match_rows(&[a.clone(), edited], 2, &cols, &k)), (Some(2), None, vec![3]));
    }

    #[test]
    fn imported_status_rules() {
        let base = ImportRow::default();
        assert_eq!(imported_status(&base), "OPEN");
        let started = ImportRow { start_date: parse_datetime("01/12/2026").map(|d| d.date()), ..Default::default() };
        assert_eq!(imported_status(&started), "IN_PROGRESS");
        let not_done = ImportRow { result: "Không thực hiện".into(), not_done_reason: "Hết ngân sách".into(), ..Default::default() };
        assert_eq!(imported_status(&not_done), "NOT_DONE");
        let done = ImportRow { end_date: parse_datetime("02/12/2026").map(|d| d.date()), ..Default::default() };
        assert_eq!(imported_status(&done), "DONE");
    }

    #[test]
    fn code_lookup() {
        let (cols, _) = plan_headers(&with_code());
        let mut r = vec![String::new(); cols.width];
        r[cols.index[&Field::Code]] = "SC-2026-000002".into();
        let m = code_rows(&[vec![], r], 2, &cols);
        assert_eq!(m.len(), 1);
        assert_eq!(m["SC-2026-000002"], 3);
    }

    #[test]
    fn resolve_tab_matches_loosely_but_never_guesses() {
        let tabs: Vec<String> = ["Trang tính1", "MAINTENANCE REQUIRED - VVK", "Bảng Tổng"].iter().map(|s| s.to_string()).collect();
        assert_eq!(resolve_tab("MAINTENANCE REQUIRED - VVK", &tabs).unwrap(), "MAINTENANCE REQUIRED - VVK");
        assert_eq!(resolve_tab("  maintenance required - vvk ", &tabs).unwrap(), "MAINTENANCE REQUIRED - VVK");
        assert_eq!(resolve_tab("MAINTENANCE  REQUIRED – VVK", &tabs).unwrap(), "MAINTENANCE REQUIRED - VVK", "gạch dài và cách thừa");
        assert_eq!(resolve_tab("bang tong", &tabs).unwrap(), "Bảng Tổng");
        assert_eq!(resolve_tab("MAINTENANCE", &tabs).unwrap_err(), tabs, "chỉ khớp một phần thì KHÔNG đoán");
        assert_eq!(resolve_tab("", &tabs).unwrap_err(), tabs);
        // hai tab chỉ khác hoa/thường: không đoán
        let two: Vec<String> = ["Sheet", "sheet"].iter().map(|s| s.to_string()).collect();
        assert_eq!(resolve_tab("SHEET", &two).unwrap_err(), two);
        assert_eq!(resolve_tab("sheet", &two).unwrap(), "sheet");
    }
}
