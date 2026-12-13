//! Sửa chữa cơ sở: hàng đợi yêu cầu sửa thiết bị. Báo hỏng, Nhận sửa, Hoàn tất, Trả lại hàng đợi và Ghi chú đều được lưu
//! (ai làm, lúc nào) và ghi nhật ký thay đổi. Người xem (VIEWER) chỉ xem; người ghi là EDITOR trở lên.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

pub const DEFAULT_PAGE_SIZE: i64 = 20;

/// Trạng thái yêu cầu (mã lưu trong database).
pub const STATUS_OPEN: &str = "OPEN";
pub const STATUS_IN_PROGRESS: &str = "IN_PROGRESS";
pub const STATUS_DONE: &str = "DONE";
/// Chỉ dùng để lọc: các yêu cầu đã xong trong ngày hôm nay.
pub const FILTER_DONE_TODAY: &str = "DONE_TODAY";

pub const SEVERITY_USABLE: &str = "USABLE";
pub const SEVERITY_STOPPED: &str = "STOPPED";

pub fn status_label(code: &str) -> &'static str {
    match code {
        STATUS_OPEN => "Đang hỏng",
        STATUS_IN_PROGRESS => "Đang sửa",
        STATUS_DONE => "Đã xong",
        _ => "Không rõ",
    }
}

pub fn severity_label(code: &str) -> &'static str {
    match code {
        SEVERITY_USABLE => "Vẫn dùng được",
        SEVERITY_STOPPED => "Ngưng hoạt động",
        _ => "Không rõ",
    }
}

pub fn event_label(kind: &str) -> &'static str {
    match kind {
        "REPORT" => "Báo hỏng",
        "CLAIM" => "Nhận sửa",
        "RELEASE" => "Trả lại hàng đợi",
        "NOTE" => "Ghi chú",
        "DONE" => "Hoàn tất sửa",
        _ => "Không rõ",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairFilter {
    /// `STATUS_OPEN`, `STATUS_IN_PROGRESS` hoặc `FILTER_DONE_TODAY`
    pub status: String,
    /// Tên nhóm thiết bị; "" = mọi nhóm
    pub group: String,
    pub search: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for RepairFilter {
    fn default() -> Self {
        Self { status: STATUS_OPEN.to_string(), group: String::new(), search: String::new(), page: 1, page_size: DEFAULT_PAGE_SIZE }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairItem {
    pub id: String,
    pub equipment_id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub description: String,
    pub severity: String,
    pub status: String,
    pub reported_by_name: String,
    /// "dd/mm HH:MM" giờ Việt Nam
    pub reported_at: String,
    pub claimed_by_id: Option<String>,
    pub claimed_by_name: Option<String>,
    pub claimed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairCounts {
    pub open: i64,
    pub in_progress: i64,
    pub done_today: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairRows {
    pub items: Vec<RepairItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub counts: RepairCounts,
    /// Người đang xem (để biết nút nào hiện): id, có phải Admin, có ghi được không (EDITOR trở lên)
    pub me_id: String,
    pub me_is_admin: bool,
    pub me_can_edit: bool,
}

impl RepairRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairEvent {
    pub kind: String,
    pub user_name: String,
    pub note: Option<String>,
    pub at: String,
}

/// Thông số thiết bị và dòng thời gian của một yêu cầu (mở rộng dòng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepairDetail {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub type_label: Option<String>,
    pub device_code: Option<String>,
    pub frequency_label: String,
    /// "dd/mm/yyyy · hình thức" từ lịch sử bảo trì; None = chưa có dữ liệu
    pub last_maintenance: Option<String>,
    /// "dd/mm/yyyy · mô tả" từ nhật ký sửa chữa đồng bộ; None = chưa có dữ liệu
    pub last_repair: Option<String>,
    pub resolution: Option<String>,
    pub events: Vec<RepairEvent>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceHit {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

#[cfg(feature = "ssr")]
fn denied(action: &str) -> MutationResult {
    MutationResult::failure(format!("Bạn không có quyền {action}, hoặc phiên đăng nhập đã hết hạn."))
}

#[cfg(feature = "ssr")]
fn outcome(r: Result<(String, String), crate::server::facility_repairs::RepairError>) -> Result<MutationResult, ServerFnError> {
    use crate::server::facility_repairs::RepairError;
    match r {
        Ok((message, code)) => Ok(MutationResult { ok: true, message, code }),
        Err(RepairError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

/// Hàng đợi sửa chữa (lọc, tìm, phân trang ở máy chủ). Mọi người đã đăng nhập đều xem được.
#[server(prefix = "/api/maintenance")]
pub async fn list_facility_repairs(filter: RepairFilter) -> Result<RepairRows, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::{db, facility_repairs};

    let me = require_user().await?;
    let mut rows = facility_repairs::list(db::pool(), &filter).await.map_err(db_error)?;
    rows.me_id = me.id.to_string();
    rows.me_is_admin = me.role.as_str() == "ADMIN";
    rows.me_can_edit = matches!(me.role.as_str(), "ADMIN" | "EDITOR");
    Ok(rows)
}

/// Thông số thiết bị và dòng thời gian của một yêu cầu.
#[server(prefix = "/api/maintenance")]
pub async fn facility_repair_detail(id: String) -> Result<Option<RepairDetail>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::{db, facility_repairs};

    require_user().await?;
    facility_repairs::detail(db::pool(), &id).await.map_err(db_error)
}

/// Tên các nhóm thiết bị (để lọc).
#[server(prefix = "/api/maintenance")]
pub async fn facility_repair_groups() -> Result<Vec<String>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::{db, facility_repairs};

    require_user().await?;
    facility_repairs::groups(db::pool()).await.map_err(db_error)
}

/// Tìm thiết bị theo mã hoặc tên khi báo hỏng (tối đa 15 kết quả, không tải cả danh sách).
#[server(prefix = "/api/maintenance")]
pub async fn search_repair_devices(query: String) -> Result<Vec<DeviceHit>, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    require_editor().await?;
    facility_repairs::search_devices(db::pool(), &query).await.map_err(db_error)
}

/// Báo hỏng một thiết bị. `severity`: "USABLE" hoặc "STOPPED". Trả về id yêu cầu trong `code`.
#[server(prefix = "/api/maintenance")]
pub async fn report_facility_repair(equipment_id: String, description: String, severity: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    let Ok(me) = require_editor().await else { return Ok(denied("báo hỏng thiết bị")) };
    outcome(facility_repairs::report(db::pool(), me.id, &equipment_id, &description, &severity).await)
}

/// Nhận sửa: lưu người nhận và giờ nhận. Chỉ một người nhận được; người đến sau nhận thông báo đã có người nhận.
#[server(prefix = "/api/maintenance")]
pub async fn claim_facility_repair(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    let Ok(me) = require_editor().await else { return Ok(denied("nhận sửa")) };
    outcome(facility_repairs::claim(db::pool(), me.id, &id).await)
}

/// Trả lại hàng đợi: chỉ người đã nhận hoặc Admin.
#[server(prefix = "/api/maintenance")]
pub async fn release_facility_repair(id: String, note: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    let Ok(me) = require_editor().await else { return Ok(denied("trả lại hàng đợi")) };
    outcome(facility_repairs::release(db::pool(), me.id, me.role.as_str() == "ADMIN", &id, &note).await)
}

/// Hoàn tất sửa: chỉ người đã nhận hoặc Admin. `resolution` là cách xử lý (không bắt buộc).
#[server(prefix = "/api/maintenance")]
pub async fn complete_facility_repair(id: String, resolution: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    let Ok(me) = require_editor().await else { return Ok(denied("hoàn tất sửa")) };
    outcome(facility_repairs::complete(db::pool(), me.id, me.role.as_str() == "ADMIN", &id, &resolution).await)
}

/// Ghi chú xử lý: yêu cầu đang chờ thì EDITOR nào cũng ghi được; đang sửa thì chỉ người đã nhận hoặc Admin.
#[server(prefix = "/api/maintenance")]
pub async fn note_facility_repair(id: String, note: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, facility_repairs};

    let Ok(me) = require_editor().await else { return Ok(denied("ghi chú")) };
    outcome(facility_repairs::add_note(db::pool(), me.id, me.role.as_str() == "ADMIN", &id, &note).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_cover_all_codes() {
        for s in [STATUS_OPEN, STATUS_IN_PROGRESS, STATUS_DONE] {
            assert_ne!(status_label(s), "Không rõ");
        }
        for s in [SEVERITY_USABLE, SEVERITY_STOPPED] {
            assert_ne!(severity_label(s), "Không rõ");
        }
        for k in ["REPORT", "CLAIM", "RELEASE", "NOTE", "DONE"] {
            assert_ne!(event_label(k), "Không rõ");
        }
    }

    #[test]
    fn page_count() {
        let rows = |total, size| RepairRows {
            items: vec![],
            total,
            page: 1,
            page_size: size,
            counts: RepairCounts::default(),
            me_id: String::new(),
            me_is_admin: false,
            me_can_edit: false,
        };
        assert_eq!(rows(0, 20).total_pages(), 1);
        assert_eq!(rows(41, 20).total_pages(), 3);
    }
}
