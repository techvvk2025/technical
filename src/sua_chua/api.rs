//! Kiểu dữ liệu trao đổi và các hàm server (`/api/suachua/...`) của app Sửa chữa.
//! Máy chủ kiểm quyền ở hai lớp: công tắc theo tính năng (`apps.rs`) và vai trò/người nhận trong `server/service.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

pub use super::logic::Allowed;

pub const TAB_OPEN: &str = "OPEN";
pub const TAB_IN_PROGRESS: &str = "IN_PROGRESS";
pub const TAB_WAITING: &str = "WAITING";
pub const TAB_CLOSED: &str = "CLOSED";

/// Kết quả một thao tác: sai do người dùng (thiếu dữ liệu, đã có người nhận...) là `ok = false` kèm lời nhắn;
/// chỉ lỗi hệ thống mới là `Err`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub ok: bool,
    pub message: String,
    /// id yêu cầu (khi tạo mới) để gửi ảnh kèm theo
    pub code: String,
}

impl Outcome {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), code: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairFilter {
    /// `TAB_OPEN`, `TAB_IN_PROGRESS`, `TAB_WAITING` hoặc `TAB_CLOSED`
    pub tab: String,
    /// "" = mọi hạng mục
    pub category_id: String,
    /// "" = mọi thiết bị; có giá trị = lịch sử sửa chữa của một thiết bị (mọi trạng thái)
    pub equipment_id: String,
    pub search: String,
    pub page: i64,
    pub page_size: i64,
    /// Kỳ lọc theo ngày báo sửa, lấy nguyên từ địa chỉ trang (`?ky=t12&nam=2026`); thiếu/sai = tháng/năm hiện tại.
    /// Không áp dụng khi xem lịch sử một thiết bị (`equipment_id`).
    #[serde(default)]
    pub ky: Option<String>,
    #[serde(default)]
    pub nam: Option<i32>,
}

impl Default for RepairFilter {
    fn default() -> Self {
        Self { tab: TAB_OPEN.to_string(), category_id: String::new(), equipment_id: String::new(), search: String::new(), page: 1, page_size: super::logic::DEFAULT_PAGE_SIZE, ky: None, nam: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairItem {
    pub id: String,
    pub code: String,
    pub target: String,
    pub equipment_code: Option<String>,
    pub category: String,
    /// "Khu vực · chi tiết"
    pub location: String,
    pub description: String,
    pub quantity: i32,
    pub unit: String,
    pub priority: String,
    pub status: String,
    pub confirm_status: Option<String>,
    pub department: String,
    pub requester: String,
    /// "dd/mm HH:MM" giờ Việt Nam
    pub reported_at: String,
    pub claimer: Option<String>,
    pub claimed_at: Option<String>,
    pub closed_at: Option<String>,
    /// 0 bình thường · 1 sắp quá hạn · 2 quá hạn
    pub age_level: u8,
    pub photos: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairCounts {
    pub open: i64,
    pub in_progress: i64,
    pub waiting: i64,
    pub closed: i64,
}

/// Numbers of the home card MAINTENANCE REQUIRED (only tickets the user may see).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairSummary {
    /// status OPEN (tab "Mới")
    pub waiting: i64,
    /// status IN_PROGRESS
    pub in_progress: i64,
    /// the current tab "Đang chờ" group (WAITING_PARTS, WAITING_VENDOR, PROPOSE_SCRAP); shown as "Đang chờ duyệt"
    pub pending_approval: i64,
    /// closed (any status of the tab "Đã đóng") since the 1st of this month, Vietnam time
    pub closed_this_month: i64,
    /// current month number (1..=12), Vietnam time
    pub month: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Me {
    pub id: String,
    pub is_admin: bool,
    /// EDITOR trở lên: xác nhận, nhận sửa, ghi kết quả
    pub can_handle: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairRows {
    pub items: Vec<RepairItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub counts: RepairCounts,
    pub me: Me,
}

impl RepairRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventItem {
    pub kind: String,
    pub user: String,
    pub note: Option<String>,
    /// dd/mm/yyyy HH:MM
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartItem {
    /// "VAT_TU" hoặc "THIET_BI"
    pub kind: String,
    pub name: String,
    pub quantity: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhotoItem {
    pub id: String,
    /// "REQUEST" hoặc "RESULT"
    pub stage: String,
    pub name: String,
    /// true = chưa tải lên Google Drive (đang chờ)
    pub pending: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub out_of_service: bool,
    pub last_maintenance: Option<String>,
    pub last_repair: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairDetail {
    pub item: RepairItem,
    pub area: String,
    pub location_detail: String,
    pub confirm_note: Option<String>,
    pub reason: Option<String>,
    /// dd/mm/yyyy
    pub parts_eta: Option<String>,
    pub legacy_links: Option<String>,
    pub events: Vec<EventItem>,
    pub parts: Vec<PartItem>,
    pub photos: Vec<PhotoItem>,
    pub device: Option<DeviceInfo>,
    pub allowed: Allowed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub requires_location: bool,
    pub is_active: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AreaItem {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

/// Dữ liệu cho form báo sửa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Options {
    pub categories: Vec<Category>,
    pub areas: Vec<String>,
    pub units: Vec<String>,
    pub my_department: String,
    pub my_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportInput {
    pub category_id: String,
    /// "" = không gắn thiết bị
    pub equipment_id: String,
    pub target: String,
    pub area: String,
    pub detail: String,
    pub description: String,
    pub quantity: i64,
    pub unit: String,
    pub priority: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartInput {
    pub kind: String,
    pub name: String,
    pub quantity: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResultInput {
    pub outcome: String,
    pub reason: String,
    /// Danh sách rỗng không được gửi đi khi mã hóa dạng form, nên phải có mặc định
    #[serde(default)]
    pub parts: Vec<PartInput>,
    /// yyyy-mm-dd hoặc rỗng
    pub eta: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceHit {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub out_of_service: bool,
    /// Mã và trạng thái của yêu cầu đang xử lý (nếu có)
    pub active_code: Option<String>,
    pub active_label: Option<String>,
}

/// Tình trạng sửa chữa của một thiết bị để hiện trong danh sách thiết bị.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Badge {
    pub equipment_id: String,
    /// Yêu cầu đang xử lý ("" nếu chỉ là ngưng sử dụng)
    pub repair_id: String,
    pub label: String,
    /// true = Ngưng sử dụng (đã duyệt hủy)
    pub out_of_service: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsView {
    pub sheet: String,
    pub tab: String,
    pub folder: String,
    pub interval_minutes: Option<i32>,
    pub last_sync_at: Option<String>,
    pub last_sync_ok: Option<bool>,
    pub last_sync_message: Option<String>,
    pub last_sync_auto: bool,
    pub next_sync_at: Option<String>,
    /// Số yêu cầu có thay đổi chưa ghi lên Sheet
    pub dirty: i64,
    /// Số ảnh chưa tải lên Drive
    pub pending_photos: i64,
    pub sa_email: Option<String>,
    pub categories: Vec<Category>,
    pub areas: Vec<AreaItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckLine {
    /// "ok" · "warn" · "err"
    pub level: String,
    pub text: String,
}

// ------------------------------------------------------------------ hàm server

#[server(prefix = "/api/suachua")]
pub async fn suachua_list(filter: RepairFilter) -> Result<RepairRows, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::list(&user, &filter).await
}

/// Home card MAINTENANCE REQUIRED. `None` = the user may not use `suachua.view` (card hidden).
#[server(prefix = "/api/suachua")]
pub async fn suachua_summary() -> Result<Option<RepairSummary>, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !crate::api::auth::feature_allowed(&user, "suachua.view").await? {
        return Ok(None);
    }
    crate::sua_chua::server::service::summary(&user).await.map(Some)
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_detail(id: String) -> Result<Option<RepairDetail>, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::detail(&user, &id).await
}

/// Danh mục cho form báo sửa.
#[server(prefix = "/api/suachua")]
pub async fn suachua_options() -> Result<Options, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::options(&user).await
}

/// Tìm thiết bị theo mã/tên khi báo sửa (tối đa 15 kết quả).
#[server(prefix = "/api/suachua")]
pub async fn suachua_search_devices(query: String) -> Result<Vec<DeviceHit>, ServerFnError> {
    crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::search_devices(&query).await
}

/// Tình trạng sửa chữa của các thiết bị đang hiện trong danh sách thiết bị.
#[server(prefix = "/api/suachua")]
pub async fn suachua_badges(equipment_ids: Vec<String>) -> Result<Vec<Badge>, ServerFnError> {
    crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::badges(&equipment_ids).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_report(input: ReportInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::report(&user, &input).await
}

/// Kỹ thuật xác nhận thông tin: `decision` = "ACCEPTED" | "NEED_INFO" | "REJECTED".
#[server(prefix = "/api/suachua")]
pub async fn suachua_confirm(id: String, decision: String, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::confirm(&user, &id, &decision, &note).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_claim(id: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::claim(&user, &id).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_release(id: String, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::release(&user, &id, &note).await
}

/// Ghi kết quả sửa chữa (hoạt động bình thường, thiếu vật tư, chờ nhà thầu, không thực hiện, đề xuất hủy, tiếp tục sửa).
#[server(prefix = "/api/suachua")]
pub async fn suachua_result(id: String, input: ResultInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::record_result(&user, &id, &input).await
}

/// Ghi chú: người báo (khi yêu cầu còn mới) hoặc người xử lý.
#[server(prefix = "/api/suachua")]
pub async fn suachua_note(id: String, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::add_note(&user, &id, &note).await
}

/// Admin duyệt hoặc từ chối đề xuất hủy thiết bị.
#[server(prefix = "/api/suachua")]
pub async fn suachua_scrap_decide(id: String, approve: bool, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::decide_scrap(&user, &id, approve, &note).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_settings_get() -> Result<SettingsView, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::settings_view().await
}

/// Lưu Google Sheet, thư mục ảnh và chu kỳ tự đồng bộ (phút; None = chỉ ghi khi có thay đổi).
#[server(prefix = "/api/suachua")]
pub async fn suachua_settings_save(sheet: String, tab: String, folder: String, interval_minutes: Option<i32>) -> Result<SettingsView, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_settings(&user, &sheet, &tab, &folder, interval_minutes).await
}

/// Kiểm tra kết nối Sheet và Drive.
#[server(prefix = "/api/suachua")]
pub async fn suachua_settings_check() -> Result<Vec<CheckLine>, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::check_connection().await
}

/// Kết quả "Kiểm tra dữ liệu" (người dùng chọn 2c, 21/12/2026): `sheet_new` > 0 thì "Đồng bộ app" sáng; `app_pending` > 0
/// (yêu cầu chưa ghi lên Sheet + ảnh chờ tải lên Drive) thì "Đồng bộ sheet" sáng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DataCheck {
    pub ok: bool,
    pub message: String,
    pub sheet_new: usize,
    pub app_pending: i64,
}

impl DataCheck {
    pub fn from_counts(sheet_new: usize, dirty: i64, photos: i64) -> Self {
        let mut parts = Vec::new();
        parts.push(if sheet_new > 0 { format!("Sheet có {sheet_new} dòng mới chưa có trong app") } else { "Sheet không có dòng mới".to_string() });
        if dirty > 0 || photos > 0 {
            parts.push(format!("app có {dirty} yêu cầu chưa ghi lên Sheet, {photos} ảnh chờ tải lên Drive"));
        } else {
            parts.push("app không có thay đổi chưa ghi".to_string());
        }
        DataCheck { ok: true, message: format!("{}.", parts.join("; ")), sheet_new, app_pending: dirty + photos }
    }
}

/// Kiểm tra dữ liệu: đọc Sheet để so với app (không ghi gì).
#[server(prefix = "/api/suachua")]
pub async fn suachua_check_data() -> Result<DataCheck, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::check_data().await
}

/// Đồng bộ app (Sheet → app): nhập dòng mới do người khác nhập vào Sheet (ghi mã yêu cầu vào dòng đó).
#[server(prefix = "/api/suachua")]
pub async fn suachua_sync_app() -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::sync_now(&user, crate::sua_chua::server::sync::Chieu::APP).await
}

/// Đồng bộ sheet (app → Sheet): ghi các yêu cầu có thay đổi lên Sheet, tải ảnh đang chờ lên Drive.
#[server(prefix = "/api/suachua")]
pub async fn suachua_sync_sheet() -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::sync_now(&user, crate::sua_chua::server::sync::Chieu::SHEET).await
}

/// Thêm/sửa/ẩn một hạng mục (`id` rỗng = thêm mới).
#[server(prefix = "/api/suachua")]
pub async fn suachua_category_save(id: String, name: String, requires_location: bool, is_active: bool) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_category(&user, &id, &name, requires_location, is_active).await
}

/// Thêm/đổi tên/ẩn một khu vực (`id` rỗng = thêm mới).
#[server(prefix = "/api/suachua")]
pub async fn suachua_area_save(id: String, name: String, is_active: bool) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_area(&user, &id, &name, is_active).await
}

pub fn event_label(kind: &str) -> &'static str {
    match kind {
        "REPORT" => "Báo sửa",
        "CONFIRM" => "Kỹ thuật xác nhận",
        "NEED_INFO" => "Yêu cầu bổ sung thông tin",
        "REJECT" => "Từ chối",
        "CLAIM" => "Nhận sửa",
        "RELEASE" => "Trả lại hàng đợi",
        "NOTE" => "Ghi chú",
        "DONE" => "Hoạt động bình thường",
        "PARTS" => "Thiếu vật tư",
        "VENDOR" => "Chờ nhà thầu ngoài",
        "NOT_DONE" => "Không thực hiện",
        "SCRAP_PROPOSE" => "Đề xuất hủy",
        "SCRAP_APPROVE" => "Admin duyệt hủy",
        "SCRAP_DENY" => "Admin từ chối hủy",
        "PHOTO" => "Thêm ảnh",
        "IMPORT" => "Nhập từ Google Sheet",
        _ => "Không rõ",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_kind_has_a_label() {
        for k in ["REPORT", "CONFIRM", "NEED_INFO", "REJECT", "CLAIM", "RELEASE", "NOTE", "DONE", "PARTS", "VENDOR", "NOT_DONE", "SCRAP_PROPOSE", "SCRAP_APPROVE", "SCRAP_DENY", "PHOTO", "IMPORT"] {
            assert_ne!(event_label(k), "Không rõ", "{k}");
        }
    }

    #[test]
    fn page_count() {
        let rows = |total, size| RepairRows { items: vec![], total, page: 1, page_size: size, counts: RepairCounts::default(), me: Me::default() };
        assert_eq!(rows(0, 20).total_pages(), 1);
        assert_eq!(rows(41, 20).total_pages(), 3);
    }
}

#[cfg(test)]
mod wire_tests {
    use super::*;

    /// Hàm server gửi tham số dạng form (serde_qs): danh sách rỗng KHÔNG được gửi đi,
    /// nên mọi danh sách trong dữ liệu vào phải có `#[serde(default)]` (lỗi thật: ghi "Hoạt động bình thường" báo không kết nối được máy chủ).
    #[test]
    fn inputs_survive_the_form_encoding_with_empty_lists() {
        let input = ResultInput { outcome: "DONE".into(), reason: String::new(), parts: Vec::new(), eta: String::new() };
        let wire = serde_qs::to_string(&input).unwrap();
        let back: ResultInput = serde_qs::from_str(&wire).unwrap_or_else(|e| panic!("{wire:?}: {e}"));
        assert_eq!(back, input);
        let with = ResultInput { outcome: "WAITING_PARTS".into(), reason: "x".into(), parts: vec![PartInput { kind: "VAT_TU".into(), name: "Bản lề".into(), quantity: 2 }], eta: "2026-12-20".into() };
        let back: ResultInput = serde_qs::from_str(&serde_qs::to_string(&with).unwrap()).unwrap();
        assert_eq!(back, with);
    }
}
