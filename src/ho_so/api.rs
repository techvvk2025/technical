//! Kiểu dữ liệu trao đổi và các hàm server (`/api/hoso/...`) của app Hồ sơ kỹ thuật.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

// Trang Hướng dẫn vận hành: kiểu dữ liệu và hàm server ở `huong_dan/api.rs`.
pub use super::huong_dan::api::*;

/// Một dòng trong danh sách hồ sơ (một hạng mục).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemRow {
    /// Khóa trong đường dẫn trang (STT, hoặc `r<dòng>` khi STT trống/trùng).
    pub key: String,
    pub stt: String,
    pub name: String,
    pub kind: String,
    pub priority: String,
    /// Lớp CSS màu của mức độ ưu tiên (`pr-red`...).
    pub priority_class: String,
    pub freq: String,
    /// dd/mm/yyyy hoặc rỗng
    pub start: String,
    pub end: String,
    /// "r" hết hạn · "a" sắp hết hạn · "g" còn hiệu lực · "n" chưa có hạn
    pub status: String,
    pub label: String,
    pub days: i64,
    /// Ô File trong Sheet có file chưa.
    pub has_file: bool,
    pub price: String,
    pub note: String,
}

impl ItemRow {
    /// Bộ lọc của trang danh sách, dùng chung cho màn hình và file xuất. `status` = "all" là mọi tình trạng.
    pub fn matches(&self, status: &str, kind: &str, search: &str) -> bool {
        use crate::ho_so::logic::fold;
        let needle = fold(search);
        (status == "all" || self.status == status)
            && (kind.is_empty() || fold(&self.kind) == fold(kind))
            // tìm theo tên, loại, ghi chú; không tìm theo STT (H2)
            && (needle.is_empty() || fold(&format!("{} {} {}", self.name, self.kind, self.note)).contains(&needle))
    }
}

/// Tham số của nút Xuất: đúng bộ lọc đang xem (máy chủ đọc lại ở `server/xuat_file.rs`).
pub fn export_query(status: &str, kind: &str, search: &str) -> String {
    let status = if status == "all" { "" } else { status };
    crate::api::export::build(&[("tinh_trang", status.to_string()), ("loai", kind.to_string()), ("tim", search.to_string())])
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Counts {
    pub expired: usize,
    pub soon: usize,
    pub valid: usize,
    pub no_date: usize,
    pub total: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListView {
    /// false: chưa khai báo nguồn trong Cài đặt → Nguồn dữ liệu.
    pub configured: bool,
    /// Lý do không đọc được (thiếu quyền, sai tab...), kèm cách sửa.
    pub problem: Option<String>,
    pub today: String,
    pub soon_days: i64,
    pub counts: Counts,
    pub rows: Vec<ItemRow>,
    /// Các Loại hồ sơ theo thứ tự xuất hiện.
    pub kinds: Vec<String>,
    /// Người xem có được thêm/gia hạn file không.
    pub can_add: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileEntry {
    pub id: String,
    pub name: String,
    /// dd/mm/yyyy
    pub modified: String,
    pub size: String,
    /// Xem được trong app không (PDF, ảnh, Word .docx, bảng tính).
    pub viewable: bool,
    /// Trình xem dùng cho file: "pdf", "anh", "word", "bang" hoặc "" (xem `logic::view_kind`).
    pub xem: String,
    /// File đang ghi ở cột File của Sheet ("HIỆN HÀNH").
    pub current: bool,
}

/// Tình trạng thư mục Drive của một hạng mục.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum FolderState {
    Ok,
    /// Chưa cấu hình thư mục gốc.
    NoRoot,
    /// Không thấy thư mục cấp 1 (theo Loại hồ sơ).
    NoKindFolder,
    /// Không thấy thư mục cấp 2 (theo tên hạng mục).
    NoItemFolder,
    /// Có nhiều thư mục trùng tên: không đoán, cần sửa tên.
    Ambiguous,
    /// Không đọc được Drive (thiếu quyền, API tắt, mất mạng).
    Unreachable,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreeItem {
    pub key: String,
    pub name: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreeKind {
    pub kind: String,
    pub items: Vec<TreeItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemDetail {
    pub row: ItemRow,
    pub files: Vec<FileEntry>,
    /// "Kiểm Định / Hệ thống gaz" (tên thật của thư mục khi tìm thấy, ngược lại là tên mong đợi).
    pub folder_path: String,
    pub folder: FolderState,
    /// Câu giải thích khi thư mục thiếu/lỗi, có cách sửa.
    pub notice: Option<String>,
    pub tree: Vec<TreeKind>,
    pub can_add: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PriorityOption {
    pub label: String,
    pub class: String,
}

/// Hạng mục có sẵn để chọn khi gia hạn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemOption {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub freq: String,
    pub end: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddOptions {
    pub items: Vec<ItemOption>,
    /// Danh sách chọn Loại hồ sơ lấy từ Sheet (ô có danh sách chọn), nếu không có thì các giá trị đang dùng.
    pub kinds: Vec<String>,
    pub priorities: Vec<PriorityOption>,
    pub freqs: Vec<String>,
    pub max_mb: usize,
    /// Hôm nay, dd/mm/yyyy (giờ Việt Nam).
    pub today: String,
    /// Được dùng tab "Gia hạn" (`hoso.add`) / "Hạng mục mới" (`hoso.add_new`)
    pub can_renew: bool,
    pub can_new: bool,
}

/// Form cài đặt nguồn (chỉ ADMIN).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsView {
    pub sheet: String,
    pub tab: String,
    pub folder: String,
    pub soon_days: i64,
    /// Email Service Account để chia sẻ Sheet và thư mục.
    pub sa_email: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CheckLine {
    /// "ok" · "warn" · "err"
    pub level: String,
    pub text: String,
}

/// Kết quả thêm/gia hạn (trả về từ `POST /ho-so/them`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AddOutcome {
    pub ok: bool,
    pub message: String,
    /// Khóa dòng để mở lại trang chi tiết.
    pub key: Option<String>,
}

/// Numbers of the home card "Hồ sơ": the same 3 counts as the list page (`counts_of`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RecordsSummary {
    /// false: no Google Sheet declared yet (Cài đặt -> Nguồn dữ liệu)
    pub configured: bool,
    /// true: Google could not be read in time (or at all); the card says "Không tải được"
    pub failed: bool,
    pub expired: usize,
    pub soon: usize,
    pub valid: usize,
    /// "Sắp hết hạn" = within this many days (setting)
    pub soon_days: i64,
}

impl RecordsSummary {
    pub fn unconfigured(soon_days: i64) -> Self {
        Self { soon_days, ..Default::default() }
    }

    pub fn failed(soon_days: i64) -> Self {
        Self { configured: true, failed: true, soon_days, ..Default::default() }
    }

    pub fn counts(c: &Counts, soon_days: i64) -> Self {
        Self { configured: true, failed: false, expired: c.expired, soon: c.soon, valid: c.valid, soon_days }
    }
}

/// Việc cho ô "Cần xử lý hôm nay" ở Trang chủ (chỉ gọi trong server).
#[cfg(feature = "ssr")]
pub use crate::ho_so::server::{store::bong_bong, tong_quan::viec_hom_nay};

/// Trang Tổng quan Hồ sơ: 4 số hiện tại (giống Trang chủ), Cần gia hạn theo kỳ, Theo loại.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RecordsOverview {
    pub configured: bool,
    /// Lý do không đọc được Google Sheet (chỉ Admin thấy)
    pub problem: Option<String>,
    pub counts: Counts,
    pub renew_total: i64,
    /// "hết hạn trước" (kỳ hiện tại) hoặc "hết hạn trong Tháng 1/2027"
    pub renew_note: String,
    /// Hồ sơ · Loại · Ngày hết hạn · Tình trạng
    pub renew: Vec<crate::components::ui::OverviewRow>,
    /// (loại, hết hạn + sắp hết hạn, tổng)
    pub kinds: Vec<(String, i64, i64)>,
}

/// `None` = không được dùng `hoso.overview`. `ky`, `nam` lấy nguyên từ địa chỉ trang.
#[server(name = GetHosoOverview, prefix = "/api/hoso")]
pub async fn hoso_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<RecordsOverview>, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    if !crate::api::auth::feature_allowed(&user, "hoso.overview").await? {
        return Ok(None);
    }
    let list = crate::ho_so::server::service::list_view(&user).await?;
    Ok(Some(crate::ho_so::server::tong_quan::build(&list, crate::components::ui::PeriodQuery::from_raw(ky.as_deref(), nam))))
}

/// Home card "Hồ sơ". `None` = the user may not use `hoso.overview` (card hidden). Never fails because of Google.
#[server(prefix = "/api/hoso")]
pub async fn hoso_summary() -> Result<Option<RecordsSummary>, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !crate::api::auth::feature_allowed(&user, "hoso.overview").await? {
        return Ok(None);
    }
    crate::ho_so::server::service::summary().await.map(Some)
}

/// Danh sách hạng mục kèm trạng thái hạn (tính theo hôm nay và ngưỡng trong Cài đặt).
#[server(prefix = "/api/hoso")]
pub async fn hoso_list() -> Result<ListView, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    crate::ho_so::server::service::list_view(&user).await
}

/// Chi tiết một hạng mục: các file trong thư mục Drive và cây thư mục để chuyển hạng mục.
#[server(prefix = "/api/hoso")]
pub async fn hoso_item(key: String) -> Result<ItemDetail, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    crate::ho_so::server::service::item_detail(&user, &key).await
}

/// Câu báo khi bấm Lưu xong (file lên Google ở phía sau).
#[cfg(feature = "ssr")]
pub const DA_LUU: &str = "Đã lưu. File đang được đưa lên Google Drive và Sheet.";

/// Một file đã lưu trong app, đang chờ đưa lên Google.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChoGhi {
    pub id: String,
    pub ten: String,
    pub ten_file: String,
    /// Lỗi của lần thử gần nhất ("" = chưa lỗi)
    pub loi: String,
    /// Đã thôi tự thử lại, chờ người bấm
    pub dung: bool,
    /// Người đang xem được bấm Thử lại / Bỏ (người đã lưu, hoặc Admin)
    pub xu_ly_duoc: bool,
}

/// File đang chờ đưa lên Google của Hồ sơ (`huong_dan` = false) hoặc Hướng dẫn vận hành.
#[server(prefix = "/api/hoso")]
pub async fn hoso_cho_ghi(huong_dan: bool) -> Result<Vec<ChoGhi>, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    if !user.role.can_edit() {
        return Ok(Vec::new()); // người theo dõi không thêm file được nên không có gì để xem
    }
    crate::ho_so::server::service::cho_ghi(&user, huong_dan).await
}

/// Thử lại ngay, hoặc bỏ (`bo`) một file đang chờ.
#[server(prefix = "/api/hoso")]
pub async fn hoso_cho_ghi_xu_ly(id: String, bo: bool) -> Result<bool, ServerFnError> {
    let user = crate::ho_so::server::auth::editor().await?;
    crate::ho_so::server::service::cho_ghi_xu_ly(&user, &id, bo).await
}

/// Dữ liệu cho cửa sổ "Thêm file / hồ sơ".
#[server(prefix = "/api/hoso")]
pub async fn hoso_add_options() -> Result<AddOptions, ServerFnError> {
    let user = crate::ho_so::server::auth::editor().await?;
    let (renew, new) = crate::ho_so::server::auth::add_rights(&user).await?;
    if !renew && !new {
        return Err(ServerFnError::new(crate::ho_so::server::auth::NO_ADD));
    }
    let o = crate::ho_so::server::service::add_options().await?;
    Ok(AddOptions { can_renew: renew, can_new: new, ..o })
}

#[server(prefix = "/api/hoso")]
pub async fn hoso_settings_get() -> Result<SettingsView, ServerFnError> {
    crate::ho_so::server::auth::admin().await?;
    crate::ho_so::server::service::settings_view().await
}

#[server(prefix = "/api/hoso")]
pub async fn hoso_settings_save(sheet: String, tab: String, folder: String, soon_days: i64) -> Result<SettingsView, ServerFnError> {
    let user = crate::ho_so::server::auth::admin().await?;
    crate::ho_so::server::service::save_settings(&user, sheet, tab, folder, soon_days).await
}

/// Kiểm tra kết nối theo giá trị đang ghi trong ô (chưa cần Lưu): đọc/ghi Sheet, đọc/ghi Drive, hạng mục chưa có thư mục.
#[server(prefix = "/api/hoso")]
pub async fn hoso_check(sheet: String, tab: String, folder: String) -> Result<Vec<CheckLine>, ServerFnError> {
    crate::ho_so::server::auth::admin().await?;
    crate::ho_so::server::service::check_connection(&sheet, &tab, &folder).await
}
