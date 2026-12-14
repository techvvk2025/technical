//! Luật thuần của Sửa chữa cơ sở (không đụng database/Google), dùng chung cho máy chủ và trình duyệt, có test.

pub const PRIORITIES: [(&str, &str); 3] = [("URGENT", "Cấp thiết"), ("WEEKLY", "Kế hoạch tuần"), ("MONTHLY", "Kế hoạch tháng")];

pub const ACTIVE: [&str; 5] = ["OPEN", "IN_PROGRESS", "WAITING_PARTS", "WAITING_VENDOR", "PROPOSE_SCRAP"];
pub const CLOSED: [&str; 4] = ["DONE", "NOT_DONE", "REJECTED", "SCRAPPED"];

/// Các kết quả kỹ thuật chọn khi ghi kết quả. "IN_PROGRESS" = tiếp tục sửa (từ trạng thái chờ).
pub const OUTCOMES: [(&str, &str); 6] = [
    ("DONE", "Hoạt động bình thường"),
    ("WAITING_PARTS", "Thiếu vật tư"),
    ("WAITING_VENDOR", "Chờ nhà thầu ngoài"),
    ("NOT_DONE", "Không thực hiện"),
    ("PROPOSE_SCRAP", "Hư hỏng, không sửa được, đề xuất hủy"),
    ("IN_PROGRESS", "Tiếp tục sửa"),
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
        ("OPEN", Some("ACCEPTED")) => "Đã xác nhận",
        ("OPEN", Some("NEED_INFO")) => "Cần bổ sung",
        ("OPEN", _) => "Mới",
        ("IN_PROGRESS", _) => "Đang sửa",
        ("WAITING_PARTS", _) => "Thiếu vật tư",
        ("WAITING_VENDOR", _) => "Chờ nhà thầu",
        ("PROPOSE_SCRAP", _) => "Đề xuất hủy",
        ("DONE", _) => "Hoàn thành",
        ("NOT_DONE", _) => "Không thực hiện",
        ("REJECTED", _) => "Từ chối",
        ("SCRAPPED", _) => "Đã hủy",
        _ => "Không rõ",
    }
}

/// Câu ghi vào cột KẾT QUẢ của Google Sheet (rỗng khi chưa có kết quả).
pub fn result_label(status: &str) -> &'static str {
    match status {
        "DONE" => "Hoạt động bình thường",
        "WAITING_PARTS" => "Thiếu vật tư",
        "WAITING_VENDOR" => "Chờ nhà thầu ngoài",
        "NOT_DONE" => "Không thực hiện",
        "PROPOSE_SCRAP" => "Đề xuất hủy (không sửa được)",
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

/// Màu cảnh báo theo tuổi yêu cầu: 0 = bình thường, 1 = sắp quá hạn (từ nửa thời hạn), 2 = quá hạn.
/// Thời hạn mong muốn: Cấp thiết 24 giờ, Kế hoạch tuần 7 ngày, Kế hoạch tháng 30 ngày. Yêu cầu đã đóng thì luôn 0.
pub fn age_level(priority: &str, status: &str, age_hours: f64) -> u8 {
    if !is_active(status) {
        return 0;
    }
    let limit = match priority {
        "URGENT" => 24.0,
        "MONTHLY" => 30.0 * 24.0,
        _ => 7.0 * 24.0,
    };
    if age_hours >= limit {
        2
    } else if age_hours >= limit / 2.0 {
        1
    } else {
        0
    }
}

/// Vị trí bắt buộc khi: hạng mục yêu cầu, hoặc yêu cầu không gắn thiết bị (không có chỗ nào khác để biết ở đâu).
/// Hạng mục yêu cầu thì cần đủ cả khu vực lẫn chi tiết; không gắn thiết bị mà hạng mục không yêu cầu thì cần ít nhất một trong hai.
pub fn validate_location(category_requires: bool, has_equipment: bool, target: &str, area: &str, detail: &str) -> Result<(), String> {
    let (area, detail) = (area.trim(), detail.trim());
    let what = if target.trim().is_empty() { "hạng mục này".to_string() } else { target.trim().to_lowercase() };
    if category_requires {
        if area.is_empty() {
            return Err(format!("Chọn khu vực của {what}."));
        }
        if detail.is_empty() {
            return Err(format!("Nhập vị trí cụ thể của {what}."));
        }
    } else if !has_equipment && area.is_empty() && detail.is_empty() {
        return Err(format!("Nhập vị trí của {what}."));
    }
    Ok(())
}

/// Kiểm tra form báo sửa (dùng cả ở trình duyệt để báo lỗi ngay, và ở máy chủ để chặn thật).
pub struct ReportInput<'a> {
    pub category_requires_location: bool,
    pub has_equipment: bool,
    pub target: &'a str,
    pub area: &'a str,
    pub detail: &'a str,
    pub description: &'a str,
    pub quantity: i64,
    pub priority: &'a str,
}

pub fn validate_report(i: &ReportInput) -> Result<(), String> {
    if !i.has_equipment && i.target.trim().is_empty() {
        return Err("Nhập đối tượng cần sửa (ví dụ: Cửa, Bàn) hoặc chọn thiết bị.".to_string());
    }
    if i.target.trim().chars().count() > 120 {
        return Err("Đối tượng dài quá 120 ký tự.".to_string());
    }
    validate_location(i.category_requires_location, i.has_equipment, i.target, i.area, i.detail)?;
    if i.area.trim().chars().count() > 80 || i.detail.trim().chars().count() > 200 {
        return Err("Vị trí dài quá (khu vực tối đa 80, chi tiết tối đa 200 ký tự).".to_string());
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

/// Kiểm tra khi ghi kết quả: lý do bắt buộc với "Không thực hiện" và "Đề xuất hủy"; vật tư bắt buộc với "Thiếu vật tư".
pub fn validate_result(outcome: &str, reason: &str, parts: usize) -> Result<(), String> {
    if !OUTCOMES.iter().any(|(k, _)| *k == outcome) {
        return Err("Chọn kết quả sửa chữa.".to_string());
    }
    if reason.trim().chars().count() > MAX_TEXT {
        return Err(format!("Ghi chú dài quá {MAX_TEXT} ký tự."));
    }
    match outcome {
        "NOT_DONE" | "PROPOSE_SCRAP" if reason.trim().is_empty() => Err("Nhập lý do (bắt buộc với kết quả này).".to_string()),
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
    pub confirm: bool,
    pub claim: bool,
    pub release: bool,
    pub result: bool,
    pub note: bool,
    pub scrap_decide: bool,
    pub attach_request: bool,
    pub attach_result: bool,
}

pub struct Ctx<'a> {
    pub status: &'a str,
    pub confirm: Option<&'a str>,
    pub is_reporter: bool,
    pub is_claimer: bool,
    pub is_done_by: bool,
    pub is_admin: bool,
    /// EDITOR trở lên
    pub can_handle: bool,
}

pub fn allowed(c: &Ctx) -> Allowed {
    let working = matches!(c.status, "IN_PROGRESS" | "WAITING_PARTS" | "WAITING_VENDOR");
    let open = c.status == "OPEN";
    let owner = c.is_claimer || c.is_done_by;
    Allowed {
        confirm: c.can_handle && open,
        claim: c.can_handle && open && c.confirm != Some("NEED_INFO"),
        release: (c.is_claimer || c.is_admin) && working,
        result: (c.is_claimer || c.is_admin) && working,
        note: if open {
            c.can_handle || c.is_reporter
        } else {
            (working || c.status == "PROPOSE_SCRAP") && (c.is_claimer || c.is_admin)
        },
        scrap_decide: c.is_admin && c.status == "PROPOSE_SCRAP",
        attach_request: can_attach("REQUEST", c.status, c.is_reporter, owner, c.is_admin),
        attach_result: can_attach("RESULT", c.status, c.is_reporter, owner, c.is_admin),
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
        ReportInput { category_requires_location: true, has_equipment: false, target: "Cửa", area: "Sảnh Diamond", detail: "cửa thoát hiểm trái", description: "Kẹt", quantity: 1, priority: "URGENT" }
    }

    #[test]
    fn door_needs_exact_location() {
        assert!(validate_report(&input()).is_ok());
        let mut i = input();
        i.detail = "  ";
        assert_eq!(validate_report(&i).unwrap_err(), "Nhập vị trí cụ thể của cửa.");
        i.detail = "x";
        i.area = "";
        assert_eq!(validate_report(&i).unwrap_err(), "Chọn khu vực của cửa.");
    }

    #[test]
    fn no_equipment_needs_some_location_even_if_category_does_not() {
        let mut i = input();
        i.category_requires_location = false;
        i.area = "";
        i.detail = "";
        assert!(validate_report(&i).unwrap_err().starts_with("Nhập vị trí"));
        i.detail = "Tầng 2";
        assert!(validate_report(&i).is_ok());
        // có thiết bị thì vị trí lấy từ thiết bị, không bắt nhập
        i.has_equipment = true;
        i.target = "";
        i.detail = "";
        assert!(validate_report(&i).is_ok());
    }

    #[test]
    fn report_basic_rules() {
        let mut i = input();
        i.target = " ";
        assert!(validate_report(&i).unwrap_err().contains("đối tượng"));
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
        assert!(validate_result("DONE", "", 0).is_ok());
        assert!(validate_result("NOT_DONE", " ", 0).is_err());
        assert!(validate_result("NOT_DONE", "Không đủ ngân sách", 0).is_ok());
        assert!(validate_result("PROPOSE_SCRAP", "", 0).is_err());
        assert!(validate_result("WAITING_PARTS", "", 0).is_err());
        assert!(validate_result("WAITING_PARTS", "", 2).is_ok());
        assert!(validate_result("WAITING_VENDOR", "", 0).is_ok());
        assert!(validate_result("LUNG_TUNG", "x", 0).is_err());
        assert!(validate_result("DONE", &"a".repeat(1001), 0).is_err());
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
        let base = Ctx { status: "OPEN", confirm: None, is_reporter: false, is_claimer: false, is_done_by: false, is_admin: false, can_handle: false };
        // người xem thường: không làm gì với yêu cầu của người khác
        assert_eq!(allowed(&base), Allowed::default());
        // người báo ghi chú được khi yêu cầu còn mới và thêm ảnh lúc báo
        let rep = Ctx { is_reporter: true, ..Ctx { status: "OPEN", ..base_ctx() } };
        let a = allowed(&rep);
        assert!(a.note && a.attach_request && !a.claim && !a.confirm && !a.result);
        // kỹ thuật xác nhận và nhận; cần bổ sung thì chưa nhận được
        let tech = Ctx { can_handle: true, ..base_ctx() };
        let a = allowed(&tech);
        assert!(a.confirm && a.claim && a.note && !a.result && !a.release);
        let need = Ctx { can_handle: true, confirm: Some("NEED_INFO"), ..base_ctx() };
        assert!(allowed(&need).confirm && !allowed(&need).claim);
        // đang sửa: chỉ người nhận hoặc Admin ghi kết quả/trả lại/ghi chú
        let mine = Ctx { status: "IN_PROGRESS", can_handle: true, is_claimer: true, ..base_ctx() };
        let a = allowed(&mine);
        assert!(a.result && a.release && a.note && a.attach_result && !a.claim && !a.confirm);
        let other = Ctx { status: "IN_PROGRESS", can_handle: true, ..base_ctx() };
        let a = allowed(&other);
        assert!(!a.result && !a.release && !a.note && !a.attach_result);
        let admin = Ctx { status: "WAITING_PARTS", can_handle: true, is_admin: true, ..base_ctx() };
        assert!(allowed(&admin).result && allowed(&admin).release);
        // đề xuất hủy: chỉ Admin duyệt; người nhận không ghi kết quả nữa
        let prop = Ctx { status: "PROPOSE_SCRAP", can_handle: true, is_claimer: true, ..base_ctx() };
        assert!(!allowed(&prop).scrap_decide && !allowed(&prop).result && allowed(&prop).note);
        let prop_admin = Ctx { status: "PROPOSE_SCRAP", can_handle: true, is_admin: true, ..base_ctx() };
        assert!(allowed(&prop_admin).scrap_decide);
        // đã đóng: không thao tác gì (ảnh kết quả cho người đã xong thì còn)
        let done = Ctx { status: "DONE", can_handle: true, is_done_by: true, ..base_ctx() };
        let a = allowed(&done);
        assert!(!a.note && !a.result && !a.claim && a.attach_result);
        let rejected = Ctx { status: "REJECTED", can_handle: true, is_admin: true, ..base_ctx() };
        assert_eq!(allowed(&rejected), Allowed::default());
    }

    fn base_ctx() -> Ctx<'static> {
        Ctx { status: "OPEN", confirm: None, is_reporter: false, is_claimer: false, is_done_by: false, is_admin: false, can_handle: false }
    }
}
