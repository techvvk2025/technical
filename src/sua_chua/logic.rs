//! Luật thuần của Sửa chữa cơ sở (không đụng database/Google), dùng chung cho máy chủ và trình duyệt, có test.

use crate::components::ui::day::{days_in_month, parse_iso, Day};

pub const PRIORITIES: [(&str, &str); 3] = [("URGENT", "Cấp thiết"), ("WEEKLY", "Kế hoạch tuần"), ("MONTHLY", "Kế hoạch tháng")];

/// MONITORING = "Đang theo dõi": còn người nhận, chỉ bộ phận kỹ thuật thấy, hết hạn tự chuyển Hoàn thành.
/// PENDING_APPROVAL = "Chờ duyệt · <kết quả>": người được giao đã ghi kết quả, chờ Admin / Người quản trị kỹ thuật duyệt.
pub const ACTIVE: [&str; 7] = ["OPEN", "IN_PROGRESS", "WAITING_PARTS", "WAITING_VENDOR", "PROPOSE_SCRAP", "MONITORING", "PENDING_APPROVAL"];
pub const CLOSED: [&str; 4] = ["DONE", "NOT_DONE", "REJECTED", "SCRAPPED"];

/// Các kết quả kỹ thuật chọn khi ghi kết quả (tên mới hiện trên app; Sheet giữ chữ cũ, xem `result_label`).
/// Đã bỏ "Tiếp tục sửa" (F9). "NOT_DONE" = "Không nhận phiếu này": phiếu về Chờ xử lý, không đóng.
/// "NEED_INFO" = "Cần bổ sung thông tin" (thay bước Xác nhận thông tin): phiếu về Chờ xử lý, chờ người báo bổ sung.
/// "MONITORING" = "Đang theo dõi" (kèm thời hạn theo dõi).
pub const OUTCOMES: [(&str, &str); 7] = [
    ("DONE", "Hoạt động bình thường"),
    ("MONITORING", "Đang theo dõi"),
    ("WAITING_PARTS", "Thiếu vật tư"),
    ("WAITING_VENDOR", "Chờ nhà thầu phản hồi"),
    ("NEED_INFO", "Cần bổ sung thông tin"),
    ("NOT_DONE", "Không nhận phiếu này"),
    ("PROPOSE_SCRAP", "Hư hỏng, không sửa được, đề xuất hủy"),
];

/// Kết quả -> quyền trong Cài đặt ứng dụng (QT14: mỗi kết quả một dòng "Kết quả: …").
pub const OUTCOME_FEATURES: [(&str, &str); 7] = [
    ("DONE", "suachua.result_done"),
    ("MONITORING", "suachua.result_monitoring"),
    ("WAITING_VENDOR", "suachua.result_vendor"),
    ("WAITING_PARTS", "suachua.result_parts"),
    ("NEED_INFO", "suachua.result_need_info"),
    ("NOT_DONE", "suachua.result_not_done"),
    ("PROPOSE_SCRAP", "suachua.result_scrap"),
];

pub const MAX_TEXT: usize = 1000;
pub const MAX_PHOTOS_PER_STAGE: usize = 4;
pub const MAX_PHOTO_BYTES: usize = 10 * 1024 * 1024;
pub const DEFAULT_PAGE_SIZE: i64 = 20;

pub fn priority_label(p: &str) -> &'static str {
    PRIORITIES.iter().find(|(k, _)| *k == p).map(|(_, l)| *l).unwrap_or("Kế hoạch tuần")
}

pub fn status_label(status: &str, confirm: Option<&str>) -> &'static str {
    match (status, confirm) {
        // Đã bỏ bước Xác nhận thông tin: phiếu cũ "Đã xác nhận" hiện như phiếu Mới
        ("OPEN", Some("NEED_INFO")) => "Cần bổ sung",
        ("OPEN", _) => "Mới",
        ("IN_PROGRESS", _) => "Đang sửa",
        ("WAITING_PARTS", _) => "Thiếu vật tư",
        ("WAITING_VENDOR", _) => "Chờ nhà thầu",
        ("PROPOSE_SCRAP", _) => "Đề xuất hủy",
        ("MONITORING", _) => "Đang theo dõi",
        ("PENDING_APPROVAL", _) => "Chờ duyệt",
        ("DONE", _) => "Hoàn thành",
        // Phiếu cũ đã đóng với "Không thực hiện" (kết quả mới này không đóng phiếu nữa)
        ("NOT_DONE", _) => "Không nhận phiếu này",
        ("REJECTED", _) => "Từ chối",
        ("SCRAPPED", _) => "Đã hủy",
        _ => "Không rõ",
    }
}

pub fn outcome_label(outcome: &str) -> &'static str {
    OUTCOMES.iter().find(|(k, _)| *k == outcome).map(|(_, l)| *l).unwrap_or("")
}

/// Nhãn trạng thái trên thẻ và Chi tiết: "Chờ duyệt · <kết quả>" khi biết kết quả đang chờ duyệt.
pub fn status_text(status: &str, confirm: Option<&str>, pending: Option<&str>) -> String {
    let label = status_label(status, confirm);
    match pending.map(outcome_label).filter(|l| !l.is_empty()) {
        Some(p) if status == "PENDING_APPROVAL" => format!("{label} · {p}"),
        _ => label.to_string(),
    }
}

/// Nhãn cho người ngoài bộ phận kỹ thuật (Danh sách thiết bị, tìm thiết bị): "Đang theo dõi" hiện là "Đang sửa".
pub fn outsider_label(status: &str, confirm: Option<&str>) -> &'static str {
    status_label(if status == "MONITORING" { "IN_PROGRESS" } else { status }, confirm)
}

/// Câu ghi vào cột KẾT QUẢ của Google Sheet (rỗng khi chưa có kết quả). Giữ chữ cũ (S8) dù app hiện tên mới.
/// Hai kết quả mới ghi đúng tên mới ("Cần bổ sung thông tin": phiếu OPEN + `confirm` NEED_INFO).
pub fn result_label(status: &str, confirm: Option<&str>) -> &'static str {
    if status == "OPEN" && confirm == Some("NEED_INFO") {
        return "Cần bổ sung thông tin";
    }
    match status {
        "DONE" => "Hoạt động bình thường",
        "WAITING_PARTS" => "Thiếu vật tư",
        "WAITING_VENDOR" => "Chờ nhà thầu ngoài",
        "NOT_DONE" => "Không thực hiện",
        "PROPOSE_SCRAP" => "Đề xuất hủy (không sửa được)",
        "MONITORING" => "Đang theo dõi",
        "SCRAPPED" => "Đã hủy (ngưng sử dụng)",
        "REJECTED" => "Từ chối",
        _ => "",
    }
}

pub fn is_closed(status: &str) -> bool {
    CLOSED.contains(&status)
}

pub fn is_active(status: &str) -> bool {
    ACTIVE.contains(&status)
}

/// Đã có người nhận và chưa xong: người nhận (hoặc Admin) ghi kết quả được.
pub fn is_working(status: &str) -> bool {
    matches!(status, "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR" | "MONITORING")
}

/// Nút gợi ý thời hạn theo dõi (ngày).
pub const FOLLOW_DAYS: [u32; 4] = [3, 7, 14, 30];

/// Thời hạn điền sẵn (người dùng chốt 22/12/2026, câu 6).
pub const FOLLOW_DEFAULT: u32 = 7;

/// Thời hạn theo dõi (`yyyy-mm-dd`): bắt buộc, không trước hôm nay. Hết ngày này (giờ Việt Nam) phiếu tự chuyển Hoàn thành.
pub fn validate_follow(follow_iso: &str, today: Day) -> Result<Day, String> {
    match parse_iso(follow_iso.trim()) {
        None => Err("Chọn thời hạn theo dõi.".to_string()),
        Some(d) if d < today => Err("Thời hạn theo dõi không được trước hôm nay.".to_string()),
        Some(d) => Ok(d),
    }
}

/// Ngày sau `day` `n` ngày (nút gợi ý 3 / 7 / 14 / 30 ngày); không dùng `chrono` để chạy được trên trình duyệt.
pub fn add_days(day: Day, n: u32) -> Day {
    let mut d = day;
    for _ in 0..n {
        if d.day < days_in_month(d.year, d.month) {
            d.day += 1;
        } else if d.month < 12 {
            d = Day { year: d.year, month: d.month + 1, day: 1 };
        } else {
            d = Day { year: d.year + 1, month: 1, day: 1 };
        }
    }
    d
}

/// Thời hạn xử lý theo mức độ (ngày).
pub fn limit_days(priority: &str) -> i64 {
    match priority {
        "URGENT" => 1,
        "MONTHLY" => 30,
        _ => 7,
    }
}

/// Màu cảnh báo theo tuổi yêu cầu: 0 = bình thường, 1 = sắp quá hạn (từ nửa thời hạn), 2 = quá hạn.
/// Thời hạn mong muốn: Cấp thiết 24 giờ, Kế hoạch tuần 7 ngày, Kế hoạch tháng 30 ngày. Yêu cầu đã đóng thì luôn 0.
pub fn age_level(priority: &str, status: &str, age_hours: f64) -> u8 {
    if !is_active(status) {
        return 0;
    }
    let limit = limit_days(priority) as f64 * 24.0;
    if age_hours >= limit {
        2
    } else if age_hours >= limit / 2.0 {
        1
    } else {
        0
    }
}

/// Vị trí bắt buộc khi hạng mục có cờ "Bắt buộc vị trí" hoặc yêu cầu không gắn thiết bị trong danh sách (S4).
/// Form chỉ còn một ô "Vị trí" (S3: đã bỏ ô Khu vực).
pub fn location_required(category_requires: bool, has_equipment: bool) -> bool {
    category_requires || !has_equipment
}

pub fn validate_location(category_requires: bool, has_equipment: bool, target: &str, detail: &str) -> Result<(), String> {
    if location_required(category_requires, has_equipment) && detail.trim().is_empty() {
        let what = if target.trim().is_empty() { "hạng mục này".to_string() } else { target.trim().to_lowercase() };
        return Err(format!("Nhập vị trí của {what}."));
    }
    Ok(())
}

/// Kiểm tra form báo sửa (dùng cả ở trình duyệt để báo lỗi ngay, và ở máy chủ để chặn thật).
pub struct ReportInput<'a> {
    pub category_requires_location: bool,
    /// Hạng mục đặt "Đúng tên": phải chọn một mục trong nguồn (hiện chỉ có Danh sách thiết bị)
    pub category_exact_name: bool,
    pub has_equipment: bool,
    pub target: &'a str,
    pub detail: &'a str,
    pub description: &'a str,
    pub quantity: i64,
    pub priority: &'a str,
}

pub fn validate_report(i: &ReportInput) -> Result<(), String> {
    if !i.has_equipment && i.target.trim().is_empty() {
        return Err("Nhập tên hạng mục / thiết bị.".to_string());
    }
    if i.category_exact_name && !i.has_equipment {
        return Err("Hạng mục này phải chọn đúng tên trong danh sách thiết bị.".to_string());
    }
    if i.target.trim().chars().count() > 120 {
        return Err("Tên hạng mục / thiết bị dài quá 120 ký tự.".to_string());
    }
    validate_location(i.category_requires_location, i.has_equipment, i.target, i.detail)?;
    if i.detail.trim().chars().count() > 200 {
        return Err("Vị trí dài quá 200 ký tự.".to_string());
    }
    if i.description.trim().is_empty() {
        return Err("Nhập mô tả tình trạng.".to_string());
    }
    if i.description.trim().chars().count() > MAX_TEXT {
        return Err(format!("Mô tả dài quá {MAX_TEXT} ký tự."));
    }
    if !(1..=100_000).contains(&i.quantity) {
        return Err("Số lượng phải từ 1 đến 100000.".to_string());
    }
    if !PRIORITIES.iter().any(|(k, _)| *k == i.priority) {
        return Err("Chọn mức độ yêu cầu.".to_string());
    }
    Ok(())
}

/// Kết quả này đưa phiếu về Chờ xử lý (người ghi không còn là người nhận).
pub fn outcome_releases(outcome: &str) -> bool {
    matches!(outcome, "NOT_DONE" | "NEED_INFO")
}

/// Nhãn ô chữ đi kèm từng kết quả (bảng "Kết quả sửa chữa" ở `docs/giao-dien/sua-chua.md`); `*` = bắt buộc.
pub fn reason_label(outcome: &str) -> &'static str {
    match outcome {
        "DONE" => "Cách xử lý *",
        "NOT_DONE" => "Lý do *",
        "PROPOSE_SCRAP" => "Lý do đề xuất hủy *",
        "NEED_INFO" => "Nội dung cần bổ sung *",
        _ => "Ghi chú",
    }
}

/// Kiểm tra khi ghi kết quả: cách xử lý bắt buộc với "Hoạt động bình thường" (S7: ảnh không bắt buộc), lý do bắt buộc với
/// "Không nhận phiếu này" và "Đề xuất hủy"; vật tư bắt buộc với "Thiếu vật tư".
pub fn validate_result(outcome: &str, reason: &str, parts: usize) -> Result<(), String> {
    if !OUTCOMES.iter().any(|(k, _)| *k == outcome) {
        return Err("Chọn kết quả sửa chữa.".to_string());
    }
    if reason.trim().chars().count() > MAX_TEXT {
        return Err(format!("Ghi chú dài quá {MAX_TEXT} ký tự."));
    }
    match outcome {
        "DONE" if reason.trim().is_empty() => Err("Nhập cách xử lý.".to_string()),
        "NOT_DONE" if reason.trim().is_empty() => Err("Nhập lý do.".to_string()),
        "PROPOSE_SCRAP" if reason.trim().is_empty() => Err("Nhập lý do đề xuất hủy.".to_string()),
        "NEED_INFO" if reason.trim().is_empty() => Err("Nhập nội dung cần bổ sung.".to_string()),
        "WAITING_PARTS" if parts == 0 => Err("Nhập ít nhất một vật tư hoặc thiết bị cần mua.".to_string()),
        _ => Ok(()),
    }
}

/// Câu "Vị trí" gộp để hiện và ghi Sheet: "Khu vực · chi tiết".
pub fn location_text(area: &str, detail: &str) -> String {
    match (area.trim(), detail.trim()) {
        ("", "") => String::new(),
        (a, "") => a.to_string(),
        ("", d) => d.to_string(),
        (a, d) => format!("{a} · {d}"),
    }
}

/// Các thao tác người xem được làm với một yêu cầu (máy chủ tính và kiểm lại khi thực hiện; giao diện chỉ dựa vào đây để hiện nút).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Allowed {
    pub claim: bool,
    pub release: bool,
    pub result: bool,
    /// Người báo gửi "Bổ sung thông tin" khi kỹ thuật ghi "Cần bổ sung thông tin"
    pub supplement: bool,
    pub scrap_decide: bool,
    /// Thiếu vật tư: cửa sổ Thêm vật tư ("Đủ vật tư, chuyển sửa")
    #[serde(default)]
    pub parts: bool,
    /// Chờ nhà thầu: cửa sổ Cập nhật nhà thầu
    #[serde(default)]
    pub vendor: bool,
    /// Chờ duyệt: Duyệt / Trả lại kết quả của người được giao
    #[serde(default)]
    pub approve: bool,
    pub attach_request: bool,
    pub attach_result: bool,
}

impl Allowed {
    /// Có nút chính trên thẻ phiếu.
    pub fn any_action(&self) -> bool {
        self.claim || self.result || self.supplement || self.scrap_decide || self.parts || self.vendor || self.approve
    }
}

pub struct Ctx<'a> {
    pub status: &'a str,
    pub confirm: Option<&'a str>,
    pub is_reporter: bool,
    pub is_claimer: bool,
    pub is_done_by: bool,
    pub is_admin: bool,
    /// Trưởng bộ phận của bộ phận ghi trên phiếu
    pub is_head: bool,
    /// Được nhận sửa và duyệt kết quả: Admin, Người quản trị thuộc bộ phận kỹ thuật
    pub can_handle: bool,
    /// Được ghi ít nhất một kết quả (7 quyền "Kết quả: …")
    pub any_result: bool,
    /// Ghi kết quả cho phiếu Đang theo dõi (quyền "Kết quả: Đang theo dõi", E5): Người quản trị kỹ thuật, hoặc người giữ phiếu
    pub can_monitor: bool,
}

pub fn allowed(c: &Ctx) -> Allowed {
    let working = is_working(c.status);
    let open = c.status == "OPEN";
    let need_info = open && c.confirm == Some("NEED_INFO");
    let owner = c.is_claimer || c.is_done_by;
    // Thiếu vật tư / Chờ nhà thầu: người tạo phiếu, trưởng bộ phận của phiếu, người nhận sửa, Admin
    let updater = c.is_reporter || c.is_head || c.is_claimer || c.is_admin;
    Allowed {
        claim: c.can_handle && open && !need_info,
        // "Trả lại hàng đợi" giữ như trước (đang sửa / đang chờ), không áp cho Đang theo dõi
        release: (c.is_claimer || c.is_admin) && matches!(c.status, "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR"),
        result: c.any_result && working && (c.is_admin || if c.status == "MONITORING" { c.can_monitor } else { c.is_claimer }),
        supplement: c.is_reporter && need_info,
        scrap_decide: c.is_admin && c.status == "PROPOSE_SCRAP",
        parts: updater && c.status == "WAITING_PARTS",
        vendor: updater && c.status == "WAITING_VENDOR",
        approve: c.can_handle && c.status == "PENDING_APPROVAL",
        attach_request: can_attach("REQUEST", c.status, c.is_reporter, owner, c.is_admin),
        attach_result: can_attach("RESULT", c.status, c.is_reporter, owner || (c.status == "MONITORING" && c.can_monitor), c.is_admin),
    }
}

/// Lấy ID Google Sheet từ link `https://docs.google.com/spreadsheets/d/<ID>/edit...` hoặc từ chính ID.
pub fn sheet_id_from_input(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(String::new());
    }
    let id = match t.split_once("/spreadsheets/d/") {
        Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or(""),
        None => t,
    };
    if id.len() >= 20 && id.len() <= 100 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        Ok(id.to_string())
    } else {
        Err("Link hoặc ID Google Sheet không đúng.".to_string())
    }
}

/// Lấy ID thư mục Drive từ link `https://drive.google.com/drive/folders/<ID>?...` hoặc từ chính ID.
pub fn folder_id_from_input(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(String::new());
    }
    let id = match t.split_once("/folders/") {
        Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or(""),
        None => t,
    };
    if id.len() >= 10 && id.len() <= 100 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        Ok(id.to_string())
    } else {
        Err("Link hoặc ID thư mục Google Drive không đúng.".to_string())
    }
}

/// Ai được đính kèm ảnh vào yêu cầu ở giai đoạn nào.
/// - Ảnh lúc báo (`REQUEST`): người báo (khi yêu cầu còn đang xử lý) hoặc người xử lý.
/// - Ảnh kết quả (`RESULT`): chỉ người xử lý (người nhận/đã xong yêu cầu hoặc Admin).
pub fn can_attach(stage: &str, status: &str, is_reporter: bool, is_owner: bool, is_admin: bool) -> bool {
    if status == "REJECTED" {
        return false;
    }
    match stage {
        "REQUEST" => (is_reporter && is_active(status)) || is_owner || is_admin,
        "RESULT" => is_owner || is_admin,
        _ => false,
    }
}

/// Tên thư mục/file an toàn trên Drive: bỏ ký tự đường dẫn và dấu nháy, gộp khoảng trắng, tối đa 60 ký tự.
pub fn safe_name(s: &str) -> String {
    let cleaned: String = s.chars().map(|c| if c.is_control() || matches!(c, '/' | '\\' | '\'' | '"' | ':' | '*' | '?' | '<' | '>' | '|') { ' ' } else { c }).collect();
    let joined = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = joined.chars().take(60).collect();
    let cut = cut.trim().trim_matches('.').trim().to_string();
    if cut.is_empty() { "khong-ten".to_string() } else { cut }
}

/// Loại ảnh theo vài byte đầu (không tin tên file hay `Content-Type` do trình duyệt gửi).
pub fn sniff_image(data: &[u8]) -> Option<(&'static str, &'static str)> {
    if data.len() >= 3 && data[..3] == [0xFF, 0xD8, 0xFF] {
        Some(("image/jpeg", "jpg"))
    } else if data.len() >= 8 && data[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        Some(("image/png", "png"))
    } else if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some(("image/webp", "webp"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<'a>() -> ReportInput<'a> {
        ReportInput { category_requires_location: true, category_exact_name: false, has_equipment: false, target: "Cửa", detail: "cửa thoát hiểm trái", description: "Kẹt", quantity: 1, priority: "URGENT" }
    }

    #[test]
    fn door_needs_location() {
        assert!(validate_report(&input()).is_ok());
        let mut i = input();
        i.detail = "  ";
        assert_eq!(validate_report(&i).unwrap_err(), "Nhập vị trí của cửa.");
        // cờ "Bắt buộc vị trí" vẫn bắt nhập khi đã chọn thiết bị
        i.has_equipment = true;
        assert_eq!(validate_report(&i).unwrap_err(), "Nhập vị trí của cửa.");
        let long = "a".repeat(201);
        i.detail = &long;
        assert!(validate_report(&i).unwrap_err().contains("200"));
    }

    #[test]
    fn no_equipment_needs_location_even_if_category_does_not() {
        let mut i = input();
        i.category_requires_location = false;
        i.detail = "";
        assert!(validate_report(&i).unwrap_err().starts_with("Nhập vị trí"));
        i.detail = "Tầng 2";
        assert!(validate_report(&i).is_ok());
        // có thiết bị và hạng mục không bắt buộc thì không bắt nhập
        i.has_equipment = true;
        i.target = "";
        i.detail = "";
        assert!(validate_report(&i).is_ok());
        assert!(location_required(true, true) && location_required(false, false) && !location_required(false, true));
    }

    #[test]
    fn exact_name_needs_a_listed_device() {
        let mut i = input();
        i.category_exact_name = true;
        assert!(validate_report(&i).unwrap_err().contains("đúng tên"));
        i.has_equipment = true;
        assert!(validate_report(&i).is_ok());
    }

    #[test]
    fn report_basic_rules() {
        let mut i = input();
        i.target = " ";
        assert!(validate_report(&i).unwrap_err().contains("tên hạng mục"));
        let mut i = input();
        i.description = "  ";
        assert!(validate_report(&i).unwrap_err().contains("mô tả"));
        let long = "a".repeat(1001);
        let mut i = input();
        i.description = &long;
        assert!(validate_report(&i).unwrap_err().contains("dài quá"));
        let mut i = input();
        i.quantity = 0;
        assert!(validate_report(&i).unwrap_err().contains("Số lượng"));
        i.quantity = 100_001;
        assert!(validate_report(&i).is_err());
        let mut i = input();
        i.priority = "KHAC";
        assert!(validate_report(&i).unwrap_err().contains("mức độ"));
    }

    #[test]
    fn result_rules() {
        assert_eq!(validate_result("DONE", " ", 0).unwrap_err(), "Nhập cách xử lý.");
        assert!(validate_result("DONE", "Thay cầu chì", 0).is_ok());
        assert!(validate_result("IN_PROGRESS", "x", 0).is_err(), "đã bỏ Tiếp tục sửa");
        assert!(validate_result("NOT_DONE", " ", 0).is_err());
        assert!(validate_result("NOT_DONE", "Không đủ ngân sách", 0).is_ok());
        assert!(validate_result("PROPOSE_SCRAP", "", 0).is_err());
        assert!(validate_result("WAITING_PARTS", "", 0).is_err());
        assert!(validate_result("WAITING_PARTS", "", 2).is_ok());
        assert!(validate_result("WAITING_VENDOR", "", 0).is_ok());
        assert!(validate_result("LUNG_TUNG", "x", 0).is_err());
        assert!(validate_result("DONE", &"a".repeat(1001), 0).is_err());
        assert_eq!(reason_label("DONE"), "Cách xử lý *");
        assert_eq!(reason_label("WAITING_VENDOR"), "Ghi chú");
        // S8: Sheet giữ chữ cũ, app hiện tên mới
        assert_eq!(result_label("WAITING_VENDOR", None), "Chờ nhà thầu ngoài");
        assert_eq!(result_label("NOT_DONE", None), "Không thực hiện");
        assert_eq!(result_label("OPEN", Some("NEED_INFO")), "Cần bổ sung thông tin");
        assert_eq!(result_label("OPEN", Some("ACCEPTED")), "");
        assert_eq!(result_label("MONITORING", None), "Đang theo dõi");
        assert_eq!(status_label("MONITORING", None), "Đang theo dõi");
        assert!(validate_result("MONITORING", "", 0).is_ok(), "ghi chú không bắt buộc");
        let d = |y, m, dd| Day { year: y, month: m, day: dd };
        assert!(validate_follow("", d(2026, 12, 22)).is_err());
        assert!(validate_follow("22/12/2026", d(2026, 12, 22)).is_err());
        assert!(validate_follow("2026-12-21", d(2026, 12, 22)).is_err());
        assert_eq!(validate_follow("2026-12-22", d(2026, 12, 22)), Ok(d(2026, 12, 22)));
        assert_eq!(add_days(d(2026, 12, 22), 14), d(2027, 1, 5));
        assert_eq!(add_days(d(2028, 2, 27), 3), d(2028, 3, 1), "năm nhuận");
        assert_eq!(add_days(d(2026, 12, 22), 0), d(2026, 12, 22));
        assert_eq!(validate_result("NEED_INFO", "", 0).unwrap_err(), "Nhập nội dung cần bổ sung.");
        assert!(outcome_releases("NEED_INFO") && outcome_releases("NOT_DONE") && !outcome_releases("DONE"));
        assert!(OUTCOMES.contains(&("WAITING_VENDOR", "Chờ nhà thầu phản hồi")) && OUTCOMES.contains(&("NOT_DONE", "Không nhận phiếu này")));
        assert_eq!(status_label("NOT_DONE", None), "Không nhận phiếu này");
    }

    #[test]
    fn age_colours() {
        assert_eq!(age_level("URGENT", "OPEN", 2.0), 0);
        assert_eq!(age_level("URGENT", "OPEN", 12.0), 1);
        assert_eq!(age_level("URGENT", "IN_PROGRESS", 24.0), 2);
        assert_eq!(age_level("WEEKLY", "OPEN", 24.0 * 3.0), 0);
        assert_eq!(age_level("WEEKLY", "OPEN", 24.0 * 4.0), 1);
        assert_eq!(age_level("WEEKLY", "WAITING_PARTS", 24.0 * 8.0), 2);
        assert_eq!(age_level("MONTHLY", "OPEN", 24.0 * 29.0), 1);
        assert_eq!(age_level("MONTHLY", "OPEN", 24.0 * 31.0), 2);
        assert_eq!(age_level("URGENT", "DONE", 9999.0), 0, "đã đóng thì không cảnh báo");
    }

    #[test]
    fn labels() {
        assert_eq!(status_label("OPEN", None), "Mới");
        assert_eq!(status_label("OPEN", Some("NEED_INFO")), "Cần bổ sung");
        assert_eq!(status_label("OPEN", Some("ACCEPTED")), "Mới", "đã bỏ bước Xác nhận thông tin");
        assert_eq!(status_label("PROPOSE_SCRAP", None), "Đề xuất hủy");
        assert_eq!(priority_label("URGENT"), "Cấp thiết");
        assert_eq!(priority_label("?"), "Kế hoạch tuần");
        assert_eq!(location_text("Sảnh", "cửa trái"), "Sảnh · cửa trái");
        assert_eq!(location_text("", "cửa trái"), "cửa trái");
        assert_eq!(location_text("Sảnh", ""), "Sảnh");
        assert!(ACTIVE.iter().all(|s| is_active(s) && !is_closed(s)));
        assert!(CLOSED.iter().all(|s| is_closed(s) && !is_active(s)));
    }

    #[test]
    fn google_links_are_parsed() {
        let id = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
        assert_eq!(sheet_id_from_input(&format!("https://docs.google.com/spreadsheets/d/{id}/edit?gid=0#gid=0")).unwrap(), id);
        assert_eq!(sheet_id_from_input(id).unwrap(), id);
        assert_eq!(sheet_id_from_input("  ").unwrap(), "");
        assert!(sheet_id_from_input("abc").is_err());
        assert!(sheet_id_from_input("https://evil.example/x y").is_err());
        assert_eq!(folder_id_from_input("https://drive.google.com/drive/folders/1AbCdEfGhIjKl?usp=sharing").unwrap(), "1AbCdEfGhIjKl");
        assert_eq!(folder_id_from_input("https://drive.google.com/drive/u/0/folders/1AbCdEfGhIjKl").unwrap(), "1AbCdEfGhIjKl");
        assert!(folder_id_from_input("../..").is_err());
    }

    #[test]
    fn attach_rules() {
        assert!(can_attach("REQUEST", "OPEN", true, false, false));
        assert!(!can_attach("REQUEST", "DONE", true, false, false), "người báo không thêm ảnh sau khi đóng");
        assert!(!can_attach("RESULT", "IN_PROGRESS", true, false, false), "người báo không đính ảnh kết quả");
        assert!(can_attach("RESULT", "IN_PROGRESS", false, true, false));
        assert!(can_attach("RESULT", "DONE", false, false, true));
        assert!(!can_attach("RESULT", "REJECTED", false, true, true));
        assert!(!can_attach("KHAC", "OPEN", true, true, true));
    }

    #[test]
    fn names_and_images() {
        assert_eq!(safe_name("  Bếp/chính: 'A'  "), "Bếp chính A");
        assert_eq!(safe_name("///"), "khong-ten");
        assert_eq!(safe_name("..").as_str(), "khong-ten");
        assert_eq!(safe_name(&"a".repeat(100)).chars().count(), 60);
        assert_eq!(sniff_image(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]), Some(("image/jpeg", "jpg")));
        assert_eq!(sniff_image(b"\x89PNG\r\n\x1a\nxxxx"), Some(("image/png", "png")));
        assert_eq!(sniff_image(b"RIFF\0\0\0\0WEBPVP8 "), Some(("image/webp", "webp")));
        assert_eq!(sniff_image(b"<svg onload=alert(1)>"), None);
        assert_eq!(sniff_image(b"%PDF-1.4"), None);
    }

    #[test]
    fn permissions_by_role_and_state() {
        let base = Ctx { status: "OPEN", confirm: None, is_reporter: false, is_claimer: false, is_done_by: false, is_admin: false, is_head: false, can_handle: false, any_result: true, can_monitor: false };
        // người xem thường: không làm gì với yêu cầu của người khác
        assert_eq!(allowed(&base), Allowed::default());
        // người báo thêm ảnh lúc báo; không nhận, không ghi kết quả
        let rep = Ctx { is_reporter: true, ..base_ctx() };
        let a = allowed(&rep);
        assert!(a.attach_request && !a.claim && !a.result && !a.supplement);
        // kỹ thuật nhận; cần bổ sung thì chưa nhận được, chỉ người báo bổ sung thông tin
        let tech = Ctx { can_handle: true, ..base_ctx() };
        let a = allowed(&tech);
        assert!(a.claim && !a.result && !a.release);
        let need = Ctx { can_handle: true, confirm: Some("NEED_INFO"), ..base_ctx() };
        assert!(!allowed(&need).claim && !allowed(&need).supplement);
        let need_rep = Ctx { is_reporter: true, confirm: Some("NEED_INFO"), ..base_ctx() };
        assert!(allowed(&need_rep).supplement);
        // phiếu cũ "Đã xác nhận" vẫn nhận được
        assert!(allowed(&Ctx { can_handle: true, confirm: Some("ACCEPTED"), ..base_ctx() }).claim);
        // đang sửa: chỉ người nhận hoặc Admin ghi kết quả/trả lại
        let mine = Ctx { status: "IN_PROGRESS", can_handle: true, is_claimer: true, ..base_ctx() };
        let a = allowed(&mine);
        assert!(a.result && a.release && a.attach_result && !a.claim);
        let other = Ctx { status: "IN_PROGRESS", can_handle: true, ..base_ctx() };
        let a = allowed(&other);
        assert!(!a.result && !a.release && !a.attach_result);
        let admin = Ctx { status: "WAITING_PARTS", can_handle: true, is_admin: true, ..base_ctx() };
        assert!(allowed(&admin).result && allowed(&admin).release);
        // thiếu vật tư / chờ nhà thầu: người tạo phiếu, trưởng bộ phận của phiếu, người nhận, Admin cập nhật; kỹ thuật khác và người cùng bộ phận chỉ xem
        for (st, parts) in [("WAITING_PARTS", true), ("WAITING_VENDOR", false)] {
            for c in [Ctx { status: st, is_reporter: true, ..base_ctx() }, Ctx { status: st, is_head: true, ..base_ctx() }, Ctx { status: st, is_claimer: true, ..base_ctx() }, Ctx { status: st, is_admin: true, ..base_ctx() }] {
                assert_eq!((allowed(&c).parts, allowed(&c).vendor), (parts, !parts), "{st}");
            }
            for c in [Ctx { status: st, ..base_ctx() }, Ctx { status: st, can_handle: true, ..base_ctx() }] {
                assert!(!allowed(&c).parts && !allowed(&c).vendor);
            }
        }
        assert!(!allowed(&Ctx { status: "IN_PROGRESS", is_head: true, ..base_ctx() }).parts);
        // chờ duyệt: Admin / Người quản trị kỹ thuật duyệt; người được giao không ghi tiếp
        let pend = allowed(&Ctx { status: "PENDING_APPROVAL", can_handle: true, ..base_ctx() });
        assert!(pend.approve && !pend.result && !pend.release && !pend.claim);
        let mine = allowed(&Ctx { status: "PENDING_APPROVAL", is_claimer: true, ..base_ctx() });
        assert!(!mine.approve && !mine.result);
        assert_eq!(status_text("PENDING_APPROVAL", None, Some("WAITING_PARTS")), "Chờ duyệt · Thiếu vật tư");
        assert_eq!(status_text("PENDING_APPROVAL", None, None), "Chờ duyệt");
        assert_eq!(outsider_label("MONITORING", None), "Đang sửa");
        // đang theo dõi: người nhận ghi kết quả; không trả lại hàng đợi
        let mon = Ctx { status: "MONITORING", can_handle: true, is_claimer: true, ..base_ctx() };
        assert!(!allowed(&mon).result, "người nhận sửa không có quyền Kết quả: Đang theo dõi");
        let mon = Ctx { can_monitor: true, ..mon };
        assert!(allowed(&mon).result && !allowed(&mon).release);
        // E5: Người quản trị kỹ thuật có quyền này ghi được phiếu Đang theo dõi của người khác, kèm ảnh
        let other = allowed(&Ctx { status: "MONITORING", can_monitor: true, ..base_ctx() });
        assert!(other.result && other.attach_result && !other.release);
        assert!(!allowed(&Ctx { status: "IN_PROGRESS", can_monitor: true, ..base_ctx() }).result);
        // mất cả 7 quyền Kết quả thì không còn nút
        assert!(!allowed(&Ctx { status: "IN_PROGRESS", is_claimer: true, any_result: false, ..base_ctx() }).result);
        // đề xuất hủy: chỉ Admin duyệt; người nhận không ghi kết quả nữa
        let prop = Ctx { status: "PROPOSE_SCRAP", can_handle: true, is_claimer: true, ..base_ctx() };
        assert!(!allowed(&prop).scrap_decide && !allowed(&prop).result);
        let prop_admin = Ctx { status: "PROPOSE_SCRAP", can_handle: true, is_admin: true, ..base_ctx() };
        assert!(allowed(&prop_admin).scrap_decide);
        // đã đóng: không thao tác gì (ảnh kết quả cho người đã xong thì còn)
        let done = Ctx { status: "DONE", can_handle: true, is_done_by: true, ..base_ctx() };
        let a = allowed(&done);
        assert!(!a.result && !a.claim && a.attach_result);
        let rejected = Ctx { status: "REJECTED", can_handle: true, is_admin: true, ..base_ctx() };
        assert_eq!(allowed(&rejected), Allowed::default());
    }

    #[test]
    fn moi_ket_qua_co_mot_quyen_rieng() {
        for (o, _) in OUTCOMES {
            let key = OUTCOME_FEATURES.iter().find(|(k, _)| *k == o).expect(o).1;
            assert!(crate::apps::FEATURES.iter().any(|f| f.key == key), "{key}");
        }
    }

    fn base_ctx() -> Ctx<'static> {
        Ctx { status: "OPEN", confirm: None, is_reporter: false, is_claimer: false, is_done_by: false, is_admin: false, is_head: false, can_handle: false, any_result: true, can_monitor: false }
    }
}
