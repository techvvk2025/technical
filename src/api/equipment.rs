use leptos::prelude::*;
use serde::{Deserialize, Serialize};

pub const DEFAULT_PAGE_SIZE: i64 = 30;

/// Bộ lọc, sắp xếp và phân trang của danh sách thiết bị.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EquipmentFilter {
    pub search: String,
    /// Tên nhóm; rỗng = tất cả
    pub group: String,
    /// Loại thiết bị (`equipment.type_label`); rỗng = tất cả
    pub type_label: String,
    pub location: String,
    pub frequency: String,
    /// "code" | "name" | "group" | "type" | "location" | "frequency"
    pub sort: String,
    pub desc: bool,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for EquipmentFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: String::new(),
            type_label: String::new(),
            location: String::new(),
            frequency: String::new(),
            sort: "code".to_string(),
            desc: false,
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

/// URL keys of the equipment list (Vietnamese, no accents - like `ky`/`nam` of the period boxes).
pub const Q_GROUP: &str = "nhom";
pub const Q_TYPE: &str = "loai";
pub const Q_LOCATION: &str = "vi_tri";
pub const Q_FREQUENCY: &str = "tan_suat";
pub const Q_SORT: &str = "sap_xep";
pub const Q_DESC: &str = "giam";
pub const Q_PAGE: &str = "trang";

/// (URL value, internal sort key) of the sortable columns.
const SORT_KEYS: [(&str, &str); 6] = [
    ("ma", "code"),
    ("ten", "name"),
    ("nhom", "group"),
    ("loai", "type"),
    ("vi_tri", "location"),
    ("tan_suat", "frequency"),
];

const MAX_FILTER_LEN: usize = 200;
const MAX_PAGE: i64 = 100_000;

impl EquipmentFilter {
    /// Builds the filter from decoded URL values (`get(key)`); bad values fall back to defaults.
    pub fn from_params(get: impl Fn(&str) -> Option<String>) -> Self {
        let text = |key: &str| {
            let v = get(key).unwrap_or_default();
            let v = v.trim();
            if v.chars().count() > MAX_FILTER_LEN {
                String::new()
            } else {
                v.to_string()
            }
        };
        let sort = get(Q_SORT)
            .and_then(|v| SORT_KEYS.iter().find(|(url, _)| *url == v.trim()).map(|(_, key)| (*key).to_string()))
            .unwrap_or_else(|| "code".to_string());
        let page = get(Q_PAGE)
            .and_then(|v| v.trim().parse::<i64>().ok())
            .filter(|p| (1..=MAX_PAGE).contains(p))
            .unwrap_or(1);
        Self {
            search: String::new(),
            group: text(Q_GROUP),
            type_label: text(Q_TYPE),
            location: text(Q_LOCATION),
            frequency: text(Q_FREQUENCY),
            sort,
            desc: get(Q_DESC).as_deref() == Some("1"),
            page,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }

    /// Query string for this filter: "" when everything is default, otherwise "?a=b&..." (values percent-encoded).
    pub fn to_search(&self) -> String {
        let sort = SORT_KEYS.iter().find(|(_, key)| *key == self.sort).map_or("ma", |(url, _)| *url);
        let pairs = [
            (Q_GROUP, self.group.clone()),
            (Q_TYPE, self.type_label.clone()),
            (Q_LOCATION, self.location.clone()),
            (Q_FREQUENCY, self.frequency.clone()),
            (Q_SORT, if sort == "ma" { String::new() } else { sort.to_string() }),
            (Q_DESC, if self.desc { "1".to_string() } else { String::new() }),
            (Q_PAGE, if self.page > 1 { self.page.to_string() } else { String::new() }),
        ];
        let query = pairs
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{k}={}", crate::api::export::urlencode(v)))
            .collect::<Vec<_>>()
            .join("&");
        if query.is_empty() {
            String::new()
        } else {
            format!("?{query}")
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EquipmentItem {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub type_label: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency_label: String,
    /// Id ảnh thiết bị (`/equipment/anh/<id>`)
    pub anh: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EquipmentRows {
    pub items: Vec<EquipmentItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Bộ lọc máy chủ đã dùng (trang và cỡ trang đã được kẹp): bảng dựng URL sắp xếp/trang từ giá trị thuần này.
    pub filter: EquipmentFilter,
    /// Values of the four filter boxes that still have rows, given the search box and the other three boxes (TASK-211).
    pub facets: FilterOptions,
}

impl EquipmentRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }

    /// Thứ tự (từ, đến) của các dòng đang hiển thị; (0, 0) nếu rỗng.
    pub fn range(&self) -> (i64, i64) {
        if self.items.is_empty() {
            (0, 0)
        } else {
            let first = (self.page - 1) * self.page_size + 1;
            (first, first + self.items.len() as i64 - 1)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FilterOptions {
    pub groups: Vec<String>,
    /// Các Loại đang có ở thiết bị chưa ẩn, xếp chữ cái
    pub types: Vec<String>,
    pub locations: Vec<String>,
    pub frequencies: Vec<String>,
}

/// Dữ liệu người dùng nhập khi thêm hoặc sửa thiết bị. Chuỗi rỗng = không có (với các trường tùy chọn).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EquipmentInput {
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: String,
    pub location: String,
    pub model_code: String,
    pub frequency_label: String,
}

impl From<&EquipmentDetail> for EquipmentInput {
    /// Nội dung ban đầu của form Sửa.
    fn from(d: &EquipmentDetail) -> Self {
        EquipmentInput {
            code: d.code.clone(),
            name: d.name.clone(),
            group: d.group_name.clone(),
            type_label: d.type_label.clone().unwrap_or_default(),
            location: d.location.clone().unwrap_or_default(),
            model_code: d.model_code.clone().unwrap_or_default(),
            frequency_label: d.frequency_label.clone(),
        }
    }
}

/// Kết quả của thao tác ghi. Lỗi nghiệp vụ (trùng mã, thiếu quyền...) là `ok = false`,
/// chỉ lỗi hệ thống mới là `Err`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MutationResult {
    pub ok: bool,
    pub message: String,
    pub code: String,
}

impl MutationResult {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), code: String::new() }
    }
}

/// Kế hoạch bảo trì TỰ TÍNH của một thiết bị cho năm hiện tại (xem `server/auto_plan.rs`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DevicePlan {
    pub year: i32,
    /// Thiết bị có tần suất bảo trì (số tháng) không? Không có thì không lên kế hoạch.
    pub has_frequency: bool,
    /// Ngày bảo trì gần nhất (dd/mm/yyyy) trong Lịch sử bảo trì; None = chưa có dòng nào.
    pub last_done: Option<String>,
    /// Kỳ đến hạn tiếp theo sau lần gần nhất (dd/mm/yyyy), kèm `overdue` nếu đã qua.
    pub next_due: Option<String>,
    pub overdue: bool,
    /// 12 ô tháng của `year` (rỗng nếu không có tần suất).
    pub cells: Vec<crate::api::plan::PlanCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub action: String,
    pub summary: Option<String>,
    /// Readable line shown in the block (one entry per changed field, TASK-198).
    pub text: String,
    pub when: String,
    pub who: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EquipmentDetail {
    pub id: String,
    /// Phiên bản bản ghi (để phát hiện có người khác vừa sửa).
    pub version: i64,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub type_label: Option<String>,
    pub frequency_label: String,
    pub anh: Option<String>,
    pub plan: DevicePlan,
    pub history: Vec<HistoryEntry>,
}

/// Nguồn của một dòng kế hoạch/lịch, viết bằng tiếng Việt.
pub fn source_label(source: &str) -> &'static str {
    match source {
        "IMPORT" => "Nhập từ CSV",
        "MANUAL" => "Nhập tay",
        "COPIED" => "Sao chép từ năm trước",
        "FROM_ANNUAL" => "Sinh từ kế hoạch năm",
        _ => "Không rõ nguồn",
    }
}

impl EquipmentRows {
    #[doc(hidden)]
    pub const fn empty_page_size() -> i64 {
        DEFAULT_PAGE_SIZE
    }
}

// ---------------------------------------------------------------------------
// Chỉ chạy phía server
// ---------------------------------------------------------------------------

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Bạn không có quyền thực hiện thao tác này, hoặc phiên đăng nhập đã hết hạn.";

/// Escape ký tự đặc biệt của ILIKE để chuỗi người dùng gõ được hiểu theo nghĩa đen.
#[cfg(feature = "ssr")]
pub(crate) fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Cột sắp xếp chỉ lấy từ danh sách cố định này, không bao giờ ghép từ dữ liệu người dùng.
#[cfg(feature = "ssr")]
pub fn sort_column(key: &str) -> &'static str {
    match key {
        "name" => "lower(e.name)",
        "group" => "g.name",
        "type" => "lower(coalesce(e.type_label, ''))",
        "location" => "lower(coalesce(e.location, ''))",
        "frequency" => "e.frequency_months",
        _ => "e.code",
    }
}

/// A filter box that can be left out when building the WHERE clause of its own list of values.
#[cfg(feature = "ssr")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Facet {
    Group,
    Type,
    Location,
    Frequency,
}

#[cfg(feature = "ssr")]
pub(crate) fn push_filters(qb: &mut sqlx::QueryBuilder<'_, sqlx::Postgres>, f: &EquipmentFilter) {
    push_filters_except(qb, f, None)
}

/// Same WHERE as the table query, minus the box `skip` (the search text always applies).
#[cfg(feature = "ssr")]
pub(crate) fn push_filters_except(
    qb: &mut sqlx::QueryBuilder<'_, sqlx::Postgres>,
    f: &EquipmentFilter,
    skip: Option<Facet>,
) {
    qb.push(" WHERE e.deleted_at IS NULL");

    let search = crate::server::import::text::clean(&f.search);
    if !search.is_empty() {
        let pattern = format!("%{}%", escape_like(&search));
        qb.push(" AND (e.code ILIKE ").push_bind(pattern.clone());
        qb.push(" OR e.name ILIKE ").push_bind(pattern.clone());
        qb.push(" OR coalesce(e.location, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR coalesce(e.model_code, '') ILIKE ").push_bind(pattern);
        qb.push(")");
    }
    if !f.group.is_empty() && skip != Some(Facet::Group) {
        qb.push(" AND g.name = ").push_bind(f.group.clone());
    }
    if !f.type_label.is_empty() && skip != Some(Facet::Type) {
        qb.push(" AND e.type_label = ").push_bind(f.type_label.clone());
    }
    if !f.location.is_empty() && skip != Some(Facet::Location) {
        qb.push(" AND e.location = ").push_bind(f.location.clone());
    }
    if !f.frequency.is_empty() && skip != Some(Facet::Frequency) {
        qb.push(" AND e.frequency_label = ").push_bind(f.frequency.clone());
    }
}

#[cfg(feature = "ssr")]
pub const FROM_CLAUSE: &str = " FROM equipment e JOIN equipment_groups g ON g.id = e.group_id";

/// Danh sách thiết bị đã lọc, sắp xếp, phân trang. Mọi vai trò đã đăng nhập đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn list_equipment(filter: EquipmentFilter) -> Result<EquipmentRows, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    crate::server::equipment::list(db::pool(), &filter).await.map_err(db_error)
}

/// Các giá trị có thể chọn trong ô lọc (và danh sách nhóm, Loại cho form thêm/sửa).
#[server(prefix = "/api/maintenance")]
pub async fn equipment_filter_options() -> Result<FilterOptions, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    crate::server::equipment::filter_options(db::pool()).await.map_err(db_error)
}

/// Chi tiết một thiết bị theo mã: thông tin, kế hoạch năm, lịch tuần, lịch sử thay đổi.
/// Trả về `None` nếu không có thiết bị đó (hoặc đã bị ẩn).
#[server(prefix = "/api/maintenance")]
pub async fn get_equipment_detail(code: String) -> Result<Option<EquipmentDetail>, ServerFnError> {
    use sqlx::types::Uuid;

    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    let pool = db::pool();

    let code = code.trim().to_string();
    if code.is_empty() || code.len() > 64 {
        return Ok(None);
    }
    // Đường dẫn còn ghi ID cũ vẫn mở đúng thiết bị
    let code = crate::server::ma_thiet_bi::ma_nay(pool, &code).await.map_err(db_error)?.unwrap_or(code);

    type Row = (Uuid, String, String, String, Option<String>, Option<String>, Option<String>, String, i64);
    let row: Option<Row> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, g.name, e.location, e.model_code, e.type_label, e.frequency_label, \
                (extract(epoch from e.updated_at) * 1000000)::bigint \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE upper(e.code) = upper($1) AND e.deleted_at IS NULL",
    )
    .bind(&code)
    // Phần 2: thiết bị đọc ở database của nhóm Danh sách thiết bị
    .fetch_optional(&crate::server::databases::routing::pool_or(crate::server::databases::lookup::THIET_BI, pool))
    .await
    .map_err(db_error)?;
    let Some((id, code, name, group_name, location, model_code, type_label, frequency_label, version)) = row
    else {
        return Ok(None);
    };

    // Kế hoạch tự tính cho năm hiện tại (giờ Việt Nam)
    let today = crate::server::auto_plan::today(pool).await.map_err(db_error)?;
    let plan = {
        use crate::server::auto_plan as auto;
        let year = chrono::Datelike::year(&today);
        let (from, to) = auto::year_bounds(year).unwrap_or((today, today));
        match auto::load_one(pool, &code, from, to).await.map_err(db_error)? {
            None => DevicePlan {
                year,
                has_frequency: false,
                last_done: None,
                next_due: None,
                overdue: false,
                cells: Vec::new(),
            },
            Some(device) => {
                let next = device.last.and_then(|l| auto::next_due(l, device.frequency_months));
                DevicePlan {
                    year,
                    has_frequency: true,
                    last_done: device.last.map(auto::fmt_full),
                    next_due: next.map(auto::fmt_full),
                    overdue: next.is_some_and(|d| d <= today),
                    cells: auto::compute_cells(&device, &auto::month_ranges(year), today),
                }
            }
        }
    };

    #[allow(clippy::type_complexity)]
    let history_rows: Vec<(
        String,
        Option<String>,
        String,
        Option<String>,
        Option<serde_json::Value>,
        Option<serde_json::Value>,
    )> = sqlx::query_as(
        "SELECT h.action, h.summary, \
                to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name, h.before_data, h.after_data \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
         WHERE h.entity_type = 'equipment' AND h.entity_id = $1 \
         ORDER BY h.created_at DESC LIMIT 20",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .map_err(db_error)?;
    let history = history_rows
        .into_iter()
        .flat_map(|(action, summary, when, who, before, after)| {
            crate::server::equipment_changes::change_texts(&action, summary.as_deref(), before.as_ref(), after.as_ref())
                .into_iter()
                .map(|text| HistoryEntry {
                    action: action.clone(),
                    summary: summary.clone(),
                    text,
                    when: when.clone(),
                    who: who.clone(),
                })
                .collect::<Vec<_>>()
        })
        .collect();

    let anh = crate::server::anh_thiet_bi::cua(pool, std::slice::from_ref(&code)).await.map_err(db_error)?.into_values().next();

    Ok(Some(EquipmentDetail {
        anh,
        id: id.to_string(),
        version,
        code,
        name,
        group_name,
        location,
        model_code,
        type_label,
        frequency_label,
        plan,
        history,
    }))
}

/// Thêm thiết bị. Chỉ Editor và Admin.
#[server(prefix = "/api/maintenance")]
pub async fn create_equipment(input: EquipmentInput) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::db;
    use crate::server::equipment as service;
    use crate::server::equipment::ServiceError;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match service::create(db::pool(), user.id, &input).await {
        Ok(code) => {
            crate::server::ghi_sheet::ghi_nen(db::pool(), crate::server::ghi_sheet::THIET_BI);
            Ok(MutationResult { ok: true, message: format!("Đã thêm thiết bị {code}"), code })
        }
        Err(ServiceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Sửa thiết bị. Chỉ Editor và Admin. `version` là phiên bản lúc mở form.
#[server(prefix = "/api/maintenance")]
pub async fn update_equipment(
    id: String,
    version: i64,
    input: EquipmentInput,
) -> Result<MutationResult, ServerFnError> {
    use sqlx::types::Uuid;

    use crate::api::auth::require_editor;
    use crate::server::db;
    use crate::server::equipment as service;
    use crate::server::equipment::ServiceError;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let Ok(id) = id.parse::<Uuid>() else {
        return Ok(MutationResult::failure("Mã nội bộ của thiết bị không hợp lệ."));
    };
    match service::update(db::pool(), user.id, id, version, &input).await {
        Ok(code) => {
            use crate::server::ghi_sheet::{hang_cho, THIET_BI};
            let cho = hang_cho::dang_cho_duyet(db::pool(), THIET_BI, &code).await.unwrap_or(false);
            let them = if cho { ". Chờ Admin duyệt ghi lên Google Sheet" } else { "" };
            Ok(MutationResult { ok: true, message: format!("Đã lưu thay đổi của thiết bị {code}{them}"), code })
        }
        Err(ServiceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Bỏ ảnh của thiết bị (gửi ảnh: `POST /equipment/anh`). Chỉ Editor và Admin.
#[server(prefix = "/api/maintenance")]
pub async fn remove_equipment_photo(code: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match crate::server::anh_thiet_bi::dat(crate::server::db::pool(), user.id, &code, None).await.map_err(db_error)? {
        Some(()) => Ok(MutationResult { ok: true, message: "Đã bỏ ảnh.".to_string(), code }),
        None => Ok(MutationResult::failure("Không tìm thấy thiết bị.")),
    }
}

/// Ẩn thiết bị (không xóa). Chỉ Editor và Admin.
#[server(prefix = "/api/maintenance")]
pub async fn hide_equipment(id: String, version: i64) -> Result<MutationResult, ServerFnError> {
    use sqlx::types::Uuid;

    use crate::api::auth::require_editor;
    use crate::server::db;
    use crate::server::equipment as service;
    use crate::server::equipment::ServiceError;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let Ok(id) = id.parse::<Uuid>() else {
        return Ok(MutationResult::failure("Mã nội bộ của thiết bị không hợp lệ."));
    };
    match service::hide(db::pool(), user.id, id, version).await {
        Ok(code) => Ok(MutationResult {
            ok: true,
            message: format!("Đã ẩn thiết bị {code}"),
            code,
        }),
        Err(ServiceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(total: i64, page: i64, items: usize) -> EquipmentRows {
        let item = EquipmentItem {
            id: String::new(),
            code: String::new(),
            name: String::new(),
            group_name: String::new(),
            type_label: None,
            location: None,
            model_code: None,
            frequency_label: String::new(),
            anh: None,
        };
        EquipmentRows { items: vec![item; items], total, page, page_size: 25, filter: EquipmentFilter::default(), facets: FilterOptions { groups: vec![], types: vec![], locations: vec![], frequencies: vec![] } }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn push_filters_except_leaves_out_only_the_skipped_box() {
        let f = EquipmentFilter {
            search: "bom".into(),
            group: "G".into(),
            type_label: "T".into(),
            location: "L".into(),
            frequency: "6 tháng".into(),
            ..Default::default()
        };
        let sql = |skip| {
            let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new("");
            push_filters_except(&mut qb, &f, skip);
            qb.sql().to_string()
        };
        let none = sql(None);
        assert!(none.contains("g.name =") && none.contains("e.type_label =") && none.contains("e.location =") && none.contains("e.frequency_label ="));
        let no_group = sql(Some(Facet::Group));
        assert!(!no_group.contains("g.name =") && no_group.contains("ILIKE") && no_group.contains("e.type_label ="));
        assert!(!sql(Some(Facet::Type)).contains("e.type_label ="));
        assert!(!sql(Some(Facet::Location)).contains("e.location ="));
        assert!(!sql(Some(Facet::Frequency)).contains("e.frequency_label ="));
        assert_eq!(none, {
            let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new("");
            push_filters(&mut qb, &f);
            qb.sql().to_string()
        });
    }

    #[test]
    fn pages_and_ranges() {
        assert_eq!(rows(494, 1, 25).total_pages(), 20);
        assert_eq!(rows(494, 20, 19).range(), (476, 494));
        assert_eq!(rows(0, 1, 0).total_pages(), 1);
        assert_eq!(rows(0, 1, 0).range(), (0, 0));
        assert_eq!(rows(25, 1, 25).total_pages(), 1);
    }

    #[test]
    fn source_labels() {
        assert_eq!(source_label("IMPORT"), "Nhập từ CSV");
        assert_eq!(source_label("FROM_ANNUAL"), "Sinh từ kế hoạch năm");
        assert_eq!(source_label("khác"), "Không rõ nguồn");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn like_patterns_are_escaped() {
        assert_eq!(escape_like("50%_a\\b"), "50\\%\\_a\\\\b");
        assert_eq!(escape_like("bình thường"), "bình thường");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn sort_columns_come_from_whitelist() {
        assert_eq!(sort_column("name"), "lower(e.name)");
        assert_eq!(sort_column("type"), "lower(coalesce(e.type_label, ''))");
        // Giá trị lạ (kể cả mã độc) luôn rơi về cột mặc định
        assert_eq!(sort_column("code; DROP TABLE users"), "e.code");
    }

    fn params(pairs: &'static [(&'static str, &'static str)]) -> EquipmentFilter {
        EquipmentFilter::from_params(|k| pairs.iter().find(|(key, _)| *key == k).map(|(_, v)| (*v).to_string()))
    }

    #[test]
    fn url_round_trip() {
        for group in ["", "ÂM THANH", "a&b=c", "100%", "x#y", "  "] {
            let f = EquipmentFilter {
                group: group.trim().to_string(),
                type_label: "LOA FULL".to_string(),
                location: "Tầng 3".to_string(),
                frequency: "6 tháng".to_string(),
                sort: "type".to_string(),
                desc: true,
                page: 2,
                ..EquipmentFilter::default()
            };
            let search = f.to_search();
            // Decode the way the router does, then rebuild the filter.
            let decoded: Vec<(String, String)> = search
                .trim_start_matches('?')
                .split('&')
                .filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| (k.to_string(), percent_decode(v)))
                .collect();
            let back = EquipmentFilter::from_params(|k| decoded.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()));
            assert_eq!(back, f, "round trip of {search}");
        }
    }

    fn percent_decode(v: &str) -> String {
        let bytes = v.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                out.push(u8::from_str_radix(&v[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn url_bad_values_fall_back() {
        let d = EquipmentFilter::default();
        for bad in ["0", "-1", "abc", "100001", ""] {
            let f = EquipmentFilter::from_params(|k| (k == Q_PAGE).then(|| bad.to_string()));
            assert_eq!(f.page, 1, "trang={bad}");
        }
        assert_eq!(params(&[("sap_xep", "xyz")]).sort, d.sort);
        assert_eq!(params(&[("sap_xep", "loai")]).sort, "type");
        for bad in ["true", "2", "0", ""] {
            let f = EquipmentFilter::from_params(|k| (k == Q_DESC).then(|| bad.to_string()));
            assert!(!f.desc, "giam={bad}");
        }
        assert!(EquipmentFilter::from_params(|k| (k == Q_DESC).then(|| "1".to_string())).desc);
        let long = "x".repeat(201);
        assert_eq!(EquipmentFilter::from_params(|k| (k == Q_TYPE).then(|| long.clone())).type_label, "");
        let ok = "x".repeat(200);
        assert_eq!(EquipmentFilter::from_params(|k| (k == Q_TYPE).then(|| ok.clone())).type_label, ok);
        assert_eq!(params(&[("loai", "  AMPLY  ")]).type_label, "AMPLY");
        assert_eq!(params(&[]), d);
    }

    #[test]
    fn url_defaults_are_omitted() {
        assert_eq!(EquipmentFilter::default().to_search(), "");
        let p2 = EquipmentFilter { page: 2, ..EquipmentFilter::default() };
        assert_eq!(p2.to_search(), "?trang=2");
        let f = EquipmentFilter {
            type_label: "AMPLY".into(),
            location: "Tầng 3".into(),
            sort: "type".into(),
            desc: true,
            page: 2,
            ..EquipmentFilter::default()
        };
        assert_eq!(f.to_search(), "?loai=AMPLY&vi_tri=T%E1%BA%A7ng%203&sap_xep=loai&giam=1&trang=2");
    }
}
