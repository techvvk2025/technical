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
    /// Báo sửa: true = lỗi mới ghi vào phiếu Đang theo dõi (ảnh gửi kèm loại UPDATE)
    #[serde(default)]
    pub reopened: bool,
}

impl Outcome {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), code: String::new(), reopened: false }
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
    /// Chỉ áp cho phiếu Đã đóng (danh sách và số trên tab); không áp dụng khi xem lịch sử một thiết bị (`equipment_id`).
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

/// Tham số của nút Xuất Excel / CSV: đúng tab và bộ lọc đang xem (máy chủ đọc lại ở `server/xuat_file.rs`).
pub fn export_query(f: &RepairFilter) -> String {
    let closed = f.tab == TAB_CLOSED;
    crate::api::export::build(&[
        ("tab", f.tab.clone()),
        ("hang_muc", f.category_id.clone()),
        ("thiet_bi", f.equipment_id.clone()),
        ("tim", f.search.trim().to_string()),
        ("ky", f.ky.clone().filter(|_| closed).unwrap_or_default()),
        ("nam", f.nam.filter(|_| closed).map(|n| n.to_string()).unwrap_or_default()),
    ])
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
    /// "Chờ duyệt · <kết quả>": kết quả đang chờ duyệt (`logic::OUTCOMES`). Trống với người ngoài kỹ thuật khi kết quả là Đang theo dõi
    #[serde(default)]
    pub pending: Option<String>,
    /// Người giao phiếu (`claimer` = người được giao); trống = tự nhận sửa
    #[serde(default)]
    pub assigner: Option<String>,
    /// Dòng phản hồi trên thẻ (bảng nút chính, sua-chua.md mục 2)
    #[serde(default)]
    pub reply: Option<Reply>,
    /// Thao tác người xem được làm (nút chính trên thẻ phiếu), máy chủ tính
    #[serde(default)]
    pub allowed: Allowed,
    /// Có quyền mở cửa sổ Chi tiết
    #[serde(default)]
    pub can_detail: bool,
}

/// Dòng phản hồi trên thẻ phiếu: `head` = "Kỹ thuật · tên · giờ", `text` = nội dung (có thể nhiều dòng).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reply {
    pub head: String,
    pub text: String,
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
    /// the current tab "Đang chờ" group (WAITING_PARTS, WAITING_VENDOR, PROPOSE_SCRAP, MONITORING, PENDING_APPROVAL; C4); shown as "Đang chờ duyệt"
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
    /// Nhận sửa, duyệt kết quả: Admin, Người quản trị thuộc bộ phận kỹ thuật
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
    /// Ảnh kèm lần cập nhật này (vật tư, nhà thầu, lỗi mới)
    #[serde(default)]
    pub photos: Vec<PhotoItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartItem {
    /// "VAT_TU" hoặc "THIET_BI"
    pub kind: String,
    pub name: String,
    pub quantity: i32,
    /// Ô "Đã có" (cửa sổ Thêm vật tư)
    #[serde(default)]
    pub have: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhotoItem {
    pub id: String,
    /// "REQUEST", "RESULT" hoặc "UPDATE"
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
    /// Hạng mục (để điền sẵn form "Bổ sung thông tin")
    pub category_id: String,
    pub area: String,
    pub location_detail: String,
    pub confirm_note: Option<String>,
    pub reason: Option<String>,
    /// dd/mm/yyyy
    pub parts_eta: Option<String>,
    /// Cập nhật nhà thầu: phản hồi và ngày hẹn (dd/mm/yyyy)
    #[serde(default)]
    pub vendor_reply: Option<String>,
    #[serde(default)]
    pub vendor_date: Option<String>,
    /// Theo dõi đến (dd/mm/yyyy), khi phiếu Đang theo dõi
    pub follow_until: Option<String>,
    /// Hôm nay theo giờ Việt Nam (yyyy-mm-dd), để form tính nút thời hạn 3/7/14/30 ngày
    pub today: String,
    pub legacy_links: Option<String>,
    pub events: Vec<EventItem>,
    pub parts: Vec<PartItem>,
    pub photos: Vec<PhotoItem>,
    pub device: Option<DeviceInfo>,
    pub allowed: Allowed,
    /// Các kết quả người xem được ghi (cửa sổ Kết quả sửa chữa chỉ hiện những lựa chọn này)
    #[serde(default)]
    pub outcomes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub requires_location: bool,
    pub is_active: bool,
    /// Nguồn gợi ý của ô "Tên hạng mục / Thiết bị": "" = không gợi ý, `SOURCE_EQUIPMENT` = Danh sách thiết bị
    pub source: String,
    /// "Đúng tên": phải chọn một mục trong nguồn (chỉ có khi có nguồn)
    pub exact_name: bool,
}

pub const SOURCE_EQUIPMENT: &str = "EQUIPMENT";

/// Dữ liệu cho form báo sửa.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Options {
    pub categories: Vec<Category>,
    pub units: Vec<String>,
    pub my_department: String,
    pub my_name: String,
    /// false = Người theo dõi thuộc bộ phận kỹ thuật: không tạo yêu cầu (sua-chua.md mục 2, Phân quyền)
    #[serde(default)]
    pub no_report: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportInput {
    pub category_id: String,
    /// "" = không gắn thiết bị
    pub equipment_id: String,
    pub target: String,
    /// Ô "Vị trí" (ghi vào cột VỊ TRÍ CHI TIẾT; form đã bỏ ô Khu vực, S3)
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
    #[serde(default)]
    pub have: bool,
}

/// Cửa sổ Thêm vật tư ("Đủ vật tư, chuyển sửa").
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartsInput {
    /// Danh sách rỗng không được gửi đi khi mã hóa dạng form, nên phải có mặc định
    #[serde(default)]
    pub parts: Vec<PartInput>,
    /// yyyy-mm-dd hoặc rỗng
    pub eta: String,
    pub note: String,
}

/// Người theo dõi thuộc bộ phận kỹ thuật (ô chọn ở cửa sổ Nhận sửa).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Assignee {
    pub id: String,
    pub name: String,
}

/// Danh sách giao việc; `configured` = false khi chưa chọn bộ phận kỹ thuật ở Cài đặt ứng dụng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Assignees {
    pub configured: bool,
    #[serde(default)]
    pub people: Vec<Assignee>,
}

/// Ô "Bộ phận kỹ thuật" ở Cài đặt ứng dụng › MAINTENANCE REQUIRED.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TechDepartment {
    /// "" = chưa chọn
    pub id: String,
    /// (mã, tên) các bộ phận đang dùng (và bộ phận đang chọn nếu đã ngừng)
    #[serde(default)]
    pub departments: Vec<(String, String)>,
    /// Ô "Bộ phận người hỗ trợ": tên bộ phận dùng khi để mặc định ("" = chưa có)
    #[serde(default)]
    pub default_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultInput {
    pub outcome: String,
    pub reason: String,
    /// Danh sách rỗng không được gửi đi khi mã hóa dạng form, nên phải có mặc định
    #[serde(default)]
    pub parts: Vec<PartInput>,
    /// yyyy-mm-dd hoặc rỗng
    pub eta: String,
    /// Thời hạn theo dõi (kết quả "Đang theo dõi"), yyyy-mm-dd
    #[serde(default)]
    pub follow_until: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceHit {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub out_of_service: bool,
    /// Mã yêu cầu đang xử lý (chỉ khi người xem được phép xem yêu cầu đó) và trạng thái
    pub active_code: Option<String>,
    pub active_label: Option<String>,
    /// Lý do không báo sửa được cho thiết bị này. Trống khi báo được, kể cả khi đang theo dõi (báo = lỗi mới, phiếu cũ quay về Đang sửa)
    #[serde(default)]
    pub blocked: Option<String>,
}

/// Tình trạng sửa chữa của một thiết bị để hiện trong danh sách thiết bị.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Badge {
    pub equipment_id: String,
    /// Yêu cầu đang xử lý ("" nếu chỉ là ngưng sử dụng, hoặc người xem không được xem yêu cầu đó)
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

/// Việc cho ô "Cần xử lý hôm nay" ở Trang chủ (chỉ gọi trong server).
#[cfg(feature = "ssr")]
pub use crate::sua_chua::server::tong_quan::{bong_bong, viec_hom_nay};

/// Trang Tổng quan (`/sua-chua/tong-quan`): số hiện tại giống thẻ ở Trang chủ; "Đã đóng" và "Mới báo" theo kỳ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairOverview {
    pub waiting: i64,
    pub in_progress: i64,
    pub pending_approval: i64,
    /// "Tháng 12" / "Quý 4"
    pub ky: String,
    /// "Tháng 12/2026"
    pub label: String,
    pub closed: i64,
    /// Mã · Nội dung · Vị trí · Người nhận · Trạng thái
    pub pending_rows: Vec<crate::components::ui::OverviewRow>,
    pub new_total: i64,
    /// Mã · Nội dung · Bộ phận báo · Trạng thái · Lúc
    pub new_rows: Vec<crate::components::ui::OverviewRow>,
}

/// `None` = không được dùng `suachua.overview`. `ky`, `nam` lấy nguyên từ địa chỉ trang.
#[server(name = GetSuachuaOverview, prefix = "/api/suachua")]
pub async fn suachua_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<RepairOverview>, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    if !crate::api::auth::feature_allowed(&user, "suachua.overview").await? {
        return Ok(None);
    }
    crate::sua_chua::server::service::overview(&user, ky, nam).await.map(Some)
}

/// Home card MAINTENANCE REQUIRED. `None` = the user may not use `suachua.overview` (card hidden).
#[server(prefix = "/api/suachua")]
pub async fn suachua_summary() -> Result<Option<RepairSummary>, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !crate::api::auth::feature_allowed(&user, "suachua.overview").await? {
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
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::search_devices(&user, &query).await
}

/// Tình trạng sửa chữa của các thiết bị đang hiện trong danh sách thiết bị.
#[server(prefix = "/api/suachua")]
pub async fn suachua_badges(equipment_ids: Vec<String>) -> Result<Vec<Badge>, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::badges(&user, &equipment_ids).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_report(input: ReportInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::report(&user, &input).await
}

/// Người báo gửi "Bổ sung thông tin" (form Báo sửa chữa điền sẵn nội dung cũ) khi kỹ thuật ghi "Cần bổ sung thông tin".
#[server(prefix = "/api/suachua")]
pub async fn suachua_supplement(id: String, input: ReportInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::supplement(&user, &id, &input).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_claim(id: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::claim(&user, &id).await
}

/// Người theo dõi thuộc bộ phận kỹ thuật (cửa sổ Nhận sửa, "Giao cho người theo dõi").
#[server(prefix = "/api/suachua")]
pub async fn suachua_assignees() -> Result<Assignees, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::assignees(&user).await
}

/// Nhận sửa và giao cho một Người theo dõi thuộc bộ phận kỹ thuật (kết quả người đó ghi phải được duyệt).
#[server(prefix = "/api/suachua")]
pub async fn suachua_assign(id: String, user_id: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::assign(&user, &id, &user_id).await
}

/// Duyệt (`approve`) hoặc trả lại (bắt buộc lý do) kết quả của người được giao.
#[server(prefix = "/api/suachua")]
pub async fn suachua_result_decide(id: String, approve: bool, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::editor().await?;
    crate::sua_chua::server::service::decide_result(&user, &id, approve, &note).await
}

/// Cửa sổ Thêm vật tư: "Đủ vật tư, chuyển sửa" (người tạo phiếu, trưởng bộ phận của phiếu, người nhận sửa, Admin).
#[server(prefix = "/api/suachua")]
pub async fn suachua_parts_ready(id: String, input: PartsInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::parts_ready(&user, &id, &input).await
}

/// Cửa sổ Cập nhật nhà thầu: "Nhà thầu đã phản hồi, chuyển sửa" (cùng quyền với Thêm vật tư). `date` = yyyy-mm-dd hoặc rỗng.
#[server(prefix = "/api/suachua")]
pub async fn suachua_vendor_ready(id: String, reply: String, date: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::vendor_ready(&user, &id, &reply, &date).await
}

#[server(prefix = "/api/suachua")]
pub async fn suachua_release(id: String, note: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::worker().await?;
    crate::sua_chua::server::service::release(&user, &id, &note).await
}

/// Ghi kết quả sửa chữa (các lựa chọn ở `logic::OUTCOMES`).
#[server(prefix = "/api/suachua")]
pub async fn suachua_result(id: String, input: ResultInput) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::viewer().await?;
    crate::sua_chua::server::service::record_result(&user, &id, &input).await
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

/// Bộ phận kỹ thuật đang chọn (Cài đặt ứng dụng › MAINTENANCE REQUIRED).
#[server(prefix = "/api/suachua")]
pub async fn suachua_tech_department_get() -> Result<TechDepartment, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::tech_department().await
}

/// Chọn bộ phận kỹ thuật (`id` rỗng = bỏ chọn).
#[server(prefix = "/api/suachua")]
pub async fn suachua_tech_department_save(id: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_tech_department(&user, &id).await
}

/// Bộ phận có người được chọn ở ô "Người hỗ trợ" của form Bảo trì thiết bị (Cài đặt ứng dụng › Bảo trì).
#[server(prefix = "/api/suachua")]
pub async fn suachua_support_department_get() -> Result<TechDepartment, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::support_department().await
}

/// Chọn bộ phận người hỗ trợ (`id` rỗng = theo Bộ phận kỹ thuật).
#[server(prefix = "/api/suachua")]
pub async fn suachua_support_department_save(id: String) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_support_department(&user, &id).await
}

/// Kiểm tra kết nối Sheet và Drive bằng đúng giá trị đang có trong ô (chưa cần Lưu, không tự lưu).
#[server(prefix = "/api/suachua")]
pub async fn suachua_settings_check(sheet: String, tab: String, folder: String) -> Result<Vec<CheckLine>, ServerFnError> {
    crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::check_connection(&sheet, &tab, &folder).await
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
pub async fn suachua_category_save(id: String, name: String, source: String, exact_name: bool, requires_location: bool, is_active: bool) -> Result<Outcome, ServerFnError> {
    let user = crate::sua_chua::server::auth::admin().await?;
    crate::sua_chua::server::service::save_category(&user, &Category { id, name, requires_location, is_active, source, exact_name }).await
}

pub fn event_label(kind: &str) -> &'static str {
    match kind {
        "REPORT" => "Báo sửa",
        "CONFIRM" => "Kỹ thuật xác nhận",
        "NEED_INFO" => "Cần bổ sung thông tin",
        "SUPPLEMENT" => "Bổ sung thông tin",
        "REJECT" => "Từ chối",
        "CLAIM" => "Nhận sửa",
        "RELEASE" => "Trả lại hàng đợi",
        "NOTE" => "Ghi chú",
        "DONE" => "Hoạt động bình thường",
        "PARTS" => "Thiếu vật tư",
        "VENDOR" => "Chờ nhà thầu phản hồi",
        "NOT_DONE" => "Không nhận phiếu này",
        "SCRAP_PROPOSE" => "Đề xuất hủy",
        "SCRAP_APPROVE" => "Admin duyệt hủy",
        "SCRAP_DENY" => "Admin từ chối hủy",
        "MONITOR" => "Đang theo dõi",
        "AUTO_DONE" => "Hết thời hạn theo dõi, tự chuyển Hoàn thành",
        "ASSIGN" => "Giao sửa",
        "PENDING" => "Ghi kết quả, chờ duyệt",
        "APPROVE" => "Duyệt kết quả",
        "RETURN" => "Trả lại kết quả",
        "PARTS_OK" => "Đủ vật tư, chuyển sửa",
        "VENDOR_OK" => "Nhà thầu đã phản hồi, chuyển sửa",
        "REOPEN" => "Phát sinh lỗi mới, quay về Đang sửa",
        // Chỉ gửi cho người ngoài kỹ thuật (thay MONITOR, AUTO_DONE; không lưu trong database)
        "REPAIRING" => "Đang sửa",
        "FINISHED" => "Hoàn thành",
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
        for k in ["REPORT", "SUPPLEMENT", "CONFIRM", "NEED_INFO", "REJECT", "CLAIM", "RELEASE", "NOTE", "DONE", "PARTS", "VENDOR", "NOT_DONE", "SCRAP_PROPOSE", "SCRAP_APPROVE", "SCRAP_DENY", "PHOTO", "IMPORT", "MONITOR", "AUTO_DONE", "ASSIGN", "PENDING", "APPROVE", "RETURN", "PARTS_OK", "VENDOR_OK", "REOPEN"] {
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
        let input = ResultInput { outcome: "DONE".into(), reason: String::new(), parts: Vec::new(), eta: String::new(), follow_until: String::new() };
        let wire = serde_qs::to_string(&input).unwrap();
        let back: ResultInput = serde_qs::from_str(&wire).unwrap_or_else(|e| panic!("{wire:?}: {e}"));
        assert_eq!(back, input);
        let with = ResultInput { outcome: "WAITING_PARTS".into(), reason: "x".into(), parts: vec![PartInput { kind: "VAT_TU".into(), name: "Bản lề".into(), quantity: 2, have: true }], eta: "2026-12-20".into(), follow_until: String::new() };
        let back: ResultInput = serde_qs::from_str(&serde_qs::to_string(&with).unwrap()).unwrap();
        assert_eq!(back, with);
        let empty = PartsInput::default();
        assert_eq!(serde_qs::from_str::<PartsInput>(&serde_qs::to_string(&empty).unwrap()).unwrap(), empty);
    }
}
