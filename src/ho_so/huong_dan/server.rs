//! Phần server của Hướng dẫn vận hành: đọc tab Sheet + Danh sách thiết bị, thêm hướng dẫn / file mới (Drive rồi Sheet),
//! `POST /ho-so/huong-dan/them?meta=<JSON>` (thân yêu cầu là chính file). Dùng lại Google, cài đặt, quyền của Hồ sơ.

use axum::body::Bytes;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use leptos::prelude::ServerFnError;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use super::api::*;
use super::logic::{self, Guides, FOLDER, TAB};
use crate::ho_so::api::AddOutcome;
use crate::ho_so::logic::{clean_file_name, drive_view_link, find_by_name, fold, mime_for_ext, too_large_text, unique_name, view_kind, Found, Named, Ymd, MAX_UPLOAD_BYTES};
use crate::ho_so::server::google::{GErr, Google, FOLDER_MIME};
use crate::ho_so::api::DA_LUU;
use crate::ho_so::server::hang_cho::{self, TrenDrive, ViecCho};
use crate::ho_so::server::service::under_root;
use crate::ho_so::server::store::{self, Settings};
use crate::server::auth::users::AuthUser;

fn sa_email() -> Option<String> {
    crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::HoSo)
}

fn internal(e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("ho_so/huong_dan: lỗi nội bộ: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

fn main_pool() -> PgPool {
    crate::server::db::pool().clone()
}

/// Database đang giữ Danh sách thiết bị (nhóm dữ liệu `thiet_bi`; có thể đã chuyển sang database khác).
fn equipment_pool() -> PgPool {
    crate::server::databases::routing::pool_or(crate::server::databases::lookup::THIET_BI, crate::server::db::pool())
}

async fn require_feature(user: &AuthUser, key: &str) -> Result<(), ServerFnError> {
    if crate::api::auth::feature_allowed(user, key).await? {
        Ok(())
    } else {
        Err(ServerFnError::new("Bạn không có quyền dùng chức năng này."))
    }
}

// ---------------------------------------------------------------- Đọc

/// Đọc và phân tích tab "HUONG DAN VAN HANH". Kèm mã tab (gid) để ghi ô.
pub async fn load(g: &Google, s: &Settings) -> Result<(Guides, i64), String> {
    let grid = g.grid(&s.sheet_id, TAB).await.map_err(|e| match e {
        GErr::BadRange => logic::no_tab_text(),
        e => e.message(sa_email().as_deref()),
    })?;
    Ok((logic::parse(&grid.rows)?, grid.gid))
}

/// Nhóm thiết bị của Danh sách thiết bị (một truy vấn, chỉ cột tên).
pub async fn groups(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM equipment_groups ORDER BY name").fetch_all(pool).await
}

/// Tên thiết bị của các mã có trong hướng dẫn (chỉ đọc đúng các mã đó).
pub async fn device_names(pool: &PgPool, codes: &[String]) -> Result<Vec<(String, String)>, sqlx::Error> {
    if codes.is_empty() {
        return Ok(vec![]);
    }
    let upper: Vec<String> = codes.iter().map(|c| c.to_uppercase()).collect();
    sqlx::query_as("SELECT code, name FROM equipment WHERE deleted_at IS NULL AND upper(code) = ANY($1)").bind(&upper).fetch_all(pool).await
}

pub fn view_of(guides: &Guides, groups: &[String], names: &[(String, String)], can_add: bool) -> HdView {
    let rows = logic::to_rows(guides, groups, names);
    let (counts, other) = logic::group_counts(&rows, groups);
    HdView { configured: true, problem: None, devices: logic::device_options(&rows), groups: counts, other, rows, can_add }
}

fn empty(configured: bool, problem: Option<String>, can_add: bool) -> HdView {
    HdView { configured, problem, rows: vec![], groups: vec![], other: 0, devices: vec![], can_add }
}

pub async fn list(user: &AuthUser) -> Result<HdView, ServerFnError> {
    require_feature(user, "hoso.guide").await?;
    let can_add = user.role.can_edit() && crate::api::auth::feature_allowed(user, "hoso.guide_add").await.unwrap_or(false);
    let s = store::load(&main_pool()).await.map_err(internal)?;
    if !s.has_sheet() {
        return Ok(empty(false, None, can_add));
    }
    let eq = equipment_pool();
    // Google và nhóm thiết bị chạy đồng thời; tên thiết bị đọc sau (cần mã từ Sheet).
    let google = async {
        let g = Google::connect().await.map_err(|e| e.message(sa_email().as_deref()))?;
        load(&g, &s).await
    };
    let (sheet, groups) = tokio::join!(google, groups(&eq));
    let groups = groups.map_err(internal)?;
    let (mut guides, _) = match sheet {
        Ok(x) => x,
        Err(m) => return Ok(empty(true, Some(m), can_add)),
    };
    // Hướng dẫn còn ghi ID cũ của thiết bị đã đổi ID thì hiện theo ID đang dùng
    let ma = crate::server::ma_thiet_bi::BangMa::doc(crate::server::db::pool()).await.map_err(internal)?;
    for r in &mut guides.rows {
        r.device = ma.nay(&r.device);
    }
    let mut codes: Vec<String> = guides.rows.iter().filter(|r| !r.device.is_empty()).map(|r| r.device.clone()).collect();
    codes.sort();
    codes.dedup();
    let names = device_names(&eq, &codes).await.map_err(internal)?;
    Ok(view_of(&guides, &groups, &names, can_add))
}

pub async fn options(user: &AuthUser) -> Result<HdOptions, ServerFnError> {
    require_feature(user, "hoso.guide_add").await?;
    let eq = equipment_pool();
    let devices = sqlx::query_as::<_, (String, String, String)>(
        "SELECT e.code, e.name, g.name FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL ORDER BY g.name, e.code",
    )
    .fetch_all(&eq);
    let (groups, devices) = tokio::try_join!(groups(&eq), devices).map_err(internal)?;
    Ok(HdOptions {
        groups,
        devices: devices.into_iter().map(|(code, name, group)| HdDevice { code, name, group }).collect(),
        max_mb: MAX_UPLOAD_BYTES / 1_048_576,
    })
}

/// Tên + trình xem của file; chỉ file nằm dưới thư mục gốc Hồ sơ (cùng điều kiện với `GET /ho-so/tep/{id}`).
pub async fn file_info(g: &Google, s: &Settings, id: &str) -> Result<HdFile, String> {
    let err = |e: GErr| e.message(sa_email().as_deref());
    if !s.has_folder() {
        return Err("Chưa khai báo thư mục gốc Drive của Hồ sơ.".into());
    }
    let m = g.meta(id).await.map_err(err)?;
    if m.trashed || m.mime == FOLDER_MIME {
        return Err("Không tìm thấy file.".into());
    }
    if !under_root(g, &s.folder_id, &m.parents).await.map_err(err)? {
        return Err("File này không nằm trong thư mục hồ sơ nên không được mở.".into());
    }
    Ok(HdFile { id: id.to_string(), xem: view_kind(&m.name, &m.mime).to_string(), name: m.name })
}

pub async fn file(user: &AuthUser, id: &str) -> Result<HdFile, ServerFnError> {
    require_feature(user, "hoso.guide").await?;
    if !(10..=100).contains(&id.len()) || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return Err(ServerFnError::new("Không tìm thấy file."));
    }
    let s = store::load(&main_pool()).await.map_err(internal)?;
    let g = Google::connect().await.map_err(|e| ServerFnError::new(e.message(sa_email().as_deref())))?;
    file_info(&g, &s, id).await.map_err(ServerFnError::new)
}

// ---------------------------------------------------------------- Thêm hướng dẫn / file mới

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AddRequest {
    /// "new" = hướng dẫn mới · "file" = file (phiên bản) mới cho hướng dẫn có sẵn
    pub mode: String,
    pub file_name: String,
    /// "file": khóa dòng `r<số dòng>` và tên người dùng đang thấy (để phát hiện Sheet đã đổi).
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub note: String,
}

/// Thư mục "Huong dan van hanh" trong thư mục gốc (so tên bỏ dấu); chưa có thì tạo.
pub async fn ensure_folder(g: &Google, root: &str) -> Result<String, String> {
    let err = |e: GErr| e.message(sa_email().as_deref());
    let kids: Vec<Named> = g.children(root, true).await.map_err(err)?.into_iter().map(|i| Named { id: i.id, name: i.name }).collect();
    match find_by_name(&kids, FOLDER) {
        Found::One(n) => Ok(n.id.clone()),
        Found::Many(v) => Err(format!("Có {} thư mục cùng tên \"{FOLDER}\" trong thư mục gốc. Đổi tên để chỉ còn một thư mục.", v.len())),
        Found::None => g.create_folder(root, FOLDER).await.map_err(err),
    }
}

/// Kiểm các ô của form, không cần Google (chạy ngay lúc bấm Lưu). Trả về (tên file, phiên bản).
pub fn check_request(s: &Settings, req: &AddRequest, size: usize) -> Result<(String, String), String> {
    if !s.has_sheet() || !s.has_folder() {
        return Err("Chưa khai báo đủ Sheet và thư mục gốc Drive của Hồ sơ trong Cài đặt → Nguồn dữ liệu.".into());
    }
    if size == 0 {
        return Err("Chưa chọn file hoặc file trống.".into());
    }
    if size > MAX_UPLOAD_BYTES {
        return Err(too_large_text(MAX_UPLOAD_BYTES / 1_048_576));
    }
    let file_name = clean_file_name(&req.file_name)?;
    let version = logic::clean_text("Phiên bản", &req.version, 30)?;
    match req.mode.as_str() {
        "file" => {}
        "new" => {
            if logic::clean_text("Tên hướng dẫn", &req.name, 150)?.is_empty() {
                return Err("Chưa nhập tên hướng dẫn.".into());
            }
            logic::clean_text("Ghi chú", &req.note, 300)?;
        }
        _ => return Err("Yêu cầu không hợp lệ.".into()),
    }
    Ok((file_name, version))
}

/// Thêm hướng dẫn / file. `group`, `device` đã được kiểm với Danh sách thiết bị (tên nhóm, mã thiết bị đúng chữ).
/// `da_tai`: như `service::add_file`.
#[allow(clippy::too_many_arguments)]
pub async fn add(g: &Google, s: &Settings, req: &AddRequest, group: &str, device: &str, data: &[u8], today: Ymd, da_tai: &mut Option<TrenDrive>) -> Result<(String, String), String> {
    let email = sa_email();
    let err = |e: GErr| e.message(email.as_deref());
    let size = if da_tai.is_some() { 1 } else { data.len() };
    let (file_name, version) = check_request(s, req, size)?;
    // Đọc lại Sheet ngay lúc ghi để không ghi nhầm dòng nếu có người vừa chèn/xóa dòng.
    let (guides, gid) = load(g, s).await?;
    let (row0, writes_for, name) = match req.mode.as_str() {
        "new" => {
            let name = logic::clean_text("Tên hướng dẫn", &req.name, 150)?;
            let note = logic::clean_text("Ghi chú", &req.note, 300)?;
            if let Some(r) = guides.rows.iter().find(|r| fold(&r.name) == fold(&name) && fold(&r.group) == fold(group)) {
                // Lần trước Google đã ghi dòng nhưng trả lời bị mất
                if let Some(d) = da_tai.as_ref().filter(|d| r.file_uri.as_deref().is_some_and(|u| u.contains(&d.id))) {
                    return Ok((format!("Dòng {} đã có trong tab {TAB} từ lần trước.", r.row), d.id.clone()));
                }
                return Err(format!("Hướng dẫn \"{name}\" đã có trong nhóm \"{group}\". Dùng nút \"+ File\" ở dòng đó để thêm file mới."));
            }
            (guides.last_row, Some((note, name.clone())), name)
        }
        "file" => {
            let r = guides
                .rows
                .iter()
                .find(|r| logic::key_of(r.row) == req.key)
                .ok_or("Không thấy hướng dẫn này trong Sheet. Tải lại trang rồi thử lại.")?;
            if fold(&r.name) != fold(&req.name) {
                return Err("Dòng này trong Sheet vừa bị đổi (tên khác với lúc bạn mở). Tải lại trang rồi thử lại, chưa có gì bị ghi.".into());
            }
            (r.row - 1, None, r.name.clone())
        }
        _ => return Err("Yêu cầu không hợp lệ.".into()),
    };
    let folder = ensure_folder(g, &s.folder_id).await?;
    let TrenDrive { id: file_id, ten: final_name } = match da_tai.clone() {
        Some(d) => d,
        None => {
            let existing: Vec<String> = g.children(&folder, false).await.map_err(err)?.into_iter().map(|i| i.name).collect();
            let ten = unique_name(&existing, &file_name);
            let id = g.upload(&folder, &ten, mime_for_ext(&ten), data).await.map_err(err)?;
            da_tai.insert(TrenDrive { id, ten }).clone()
        }
    };
    let uri = drive_view_link(&file_id);
    let writes = match &writes_for {
        Some((note, name)) => logic::new_row_cells(&guides.cols, name, group, device, &version, today, note, &uri),
        None => logic::new_file_cells(&guides.cols, &version, today, &uri),
    };
    if let Err(e) = g.write_cells(&s.sheet_id, gid, row0, &writes).await {
        tracing::warn!("ho_so/huong_dan: đã tải file {file_id} lên Drive nhưng ghi Sheet lỗi: {e:?}");
        return Err(format!("File đã được tải lên Drive (thư mục {FOLDER}) nhưng ghi vào Sheet bị lỗi: {} Sheet chưa đổi.", e.message(email.as_deref())));
    }
    let msg = if writes_for.is_some() {
        format!("Đã thêm hướng dẫn \"{name}\" (dòng {} của tab {TAB}).", row0 + 1)
    } else {
        format!("Đã lưu file \"{final_name}\" cho hướng dẫn \"{name}\".")
    };
    Ok((msg, file_id))
}

#[derive(Deserialize)]
pub struct AddQuery {
    meta: String,
}

fn outcome(status: StatusCode, ok: bool, message: String) -> Response {
    (status, Json(AddOutcome { ok, message, key: None })).into_response()
}

/// Nhóm (đúng tên trong Danh sách thiết bị) và mã thiết bị (đúng chữ, hoặc rỗng) của yêu cầu. Chế độ "file" không đổi nhóm.
async fn resolve(pool: &PgPool, req: &AddRequest) -> Result<Result<(String, String), String>, sqlx::Error> {
    if req.mode != "new" {
        return Ok(Ok((String::new(), String::new())));
    }
    let all = groups(pool).await?;
    let Some(group) = logic::match_group(&all, &req.group).cloned() else {
        return Ok(Err("Chưa chọn nhóm, hoặc nhóm không có trong Danh sách thiết bị.".into()));
    };
    let code = req.device.trim();
    if code.is_empty() {
        return Ok(Ok((group, String::new())));
    }
    let found: Option<String> = sqlx::query_scalar("SELECT code FROM equipment WHERE deleted_at IS NULL AND upper(code) = upper($1) LIMIT 1")
        .bind(code)
        .fetch_optional(pool)
        .await?;
    Ok(match found {
        Some(c) => Ok((group, c)),
        None => Err(format!("Mã thiết bị \"{code}\" không có trong Danh sách thiết bị.")),
    })
}

pub async fn add_handler(Query(q): Query<AddQuery>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(user) = crate::ho_so::server::auth::http_user(&headers).await else {
        return outcome(StatusCode::UNAUTHORIZED, false, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.".into());
    };
    if !user.role.can_edit() || !crate::api::auth::feature_allowed(&user, "hoso.guide_add").await.unwrap_or(false) {
        return outcome(StatusCode::FORBIDDEN, false, "Bạn không có quyền thêm hướng dẫn.".into());
    }
    if body.len() > MAX_UPLOAD_BYTES {
        return outcome(StatusCode::PAYLOAD_TOO_LARGE, false, too_large_text(MAX_UPLOAD_BYTES / 1_048_576));
    }
    let Ok(req) = serde_json::from_str::<AddRequest>(&q.meta) else {
        return outcome(StatusCode::BAD_REQUEST, false, "Yêu cầu không hợp lệ.".into());
    };
    let (group, device) = match resolve(&equipment_pool(), &req).await {
        Ok(Ok(x)) => x,
        Ok(Err(m)) => return outcome(StatusCode::UNPROCESSABLE_ENTITY, false, m),
        Err(e) => {
            tracing::error!("ho_so/huong_dan: đọc Danh sách thiết bị: {e}");
            return outcome(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.".into());
        }
    };
    let s = match store::load(&main_pool()).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("ho_so/huong_dan: đọc cài đặt: {e}");
            return outcome(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.".into());
        }
    };
    if let Err(m) = check_request(&s, &req, body.len()) {
        return outcome(StatusCode::UNPROCESSABLE_ENTITY, false, m);
    }
    // Trả lời ngay, KHÔNG chờ Google (L038)
    let viec = ViecCho::HuongDan { yeu_cau: req, nhom: group, thiet_bi: device };
    match hang_cho::them(&main_pool(), user.id, &user.username, &viec, &body).await {
        Ok(_) => outcome(StatusCode::OK, true, DA_LUU.into()),
        Err(e) => {
            tracing::error!("ho_so/huong_dan: ghi hàng chờ: {e}");
            outcome(StatusCode::INTERNAL_SERVER_ERROR, false, "Lỗi hệ thống, vui lòng thử lại.".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ho_so::server::fake::{self, Shared};
    use serde_json::{json, Value};

    fn c(text: &str) -> Value {
        json!({ "formattedValue": text })
    }
    fn chip(id: &str) -> Value {
        json!({ "formattedValue": "file", "chipRuns": [ { "chip": { "richLinkProperties": { "uri": format!("https://drive.google.com/file/d/{id}/view") } } } ] })
    }

    /// Tab "HUONG DAN VAN HANH" giả (gid 555). Dữ liệu tự đặt, không phải dữ liệu thật.
    pub fn guide_tab(rows: Vec<Vec<Value>>) -> Value {
        let mut data = vec![json!({ "values": logic::HEADERS.iter().map(|h| c(h)).collect::<Vec<_>>() })];
        data.extend(rows.into_iter().map(|r| json!({ "values": r })));
        json!({ "sheets": [ { "properties": { "sheetId": 555, "title": TAB }, "data": [ { "rowData": data } ] } ] })
    }

    pub fn sample_rows() -> Vec<Vec<Value>> {
        let d = |y, m, dd| json!({ "formattedValue": "x", "effectiveValue": { "numberValue": Ymd::new(y, m, dd).unwrap().serial() } });
        vec![
            vec![c("Vận hành máy phát dự phòng"), c("Điện"), c("TB-DIEN-01"), c("v3"), d(2026, 12, 2), chip("HDFILE000001"), c("")],
            vec![c("Chuyển nguồn ATS"), c("điện"), c(""), c("v2"), d(2026, 10, 18), chip("HDFILE000002"), c("")],
            vec![c("Vận hành bơm nước sinh hoạt"), c("Nước"), c("TB-NUOC-07"), c("v1"), d(2026, 9, 5), chip("HDFILE000003"), c("ca đêm")],
        ]
    }

    fn settings(root: &str) -> Settings {
        Settings { sheet_id: "SHEETID".into(), tab_name: "DANH MỤC HỒ SƠ".into(), folder_id: root.into(), soon_days: 60 }
    }

    async fn setup(root: &str, with_tab: bool) -> (Google, Shared) {
        let (base, shared) = fake::start().await;
        {
            let mut f = shared.lock().unwrap();
            f.strict_tabs = true;
            f.sheet = json!({ "sheets": [ { "properties": { "sheetId": 777, "title": "DANH MỤC HỒ SƠ" }, "data": [ { "rowData": [] } ] } ] });
            if with_tab {
                f.tabs.insert(TAB.to_string(), guide_tab(sample_rows()));
            }
            f.add_folder(root, "Hồ sơ kỹ thuật", None);
        }
        (Google::with_bases(&base, &base), shared)
    }

    fn day() -> Ymd {
        Ymd::new(2026, 12, 22).unwrap()
    }

    #[tokio::test]
    async fn missing_tab_is_reported_with_the_columns_to_create() {
        let (g, _f) = setup("ROOT_HD_0001", false).await;
        let e = load(&g, &settings("ROOT_HD_0001")).await.unwrap_err();
        assert!(e.contains("Chưa có tab \"HUONG DAN VAN HANH\"") && e.contains("Tên hướng dẫn · Nhóm · Mã thiết bị"), "{e}");
    }

    #[tokio::test]
    async fn list_reads_tab_and_counts_equipment_groups() {
        let (g, _f) = setup("ROOT_HD_0002", true).await;
        let (guides, gid) = load(&g, &settings("ROOT_HD_0002")).await.unwrap();
        assert_eq!(gid, 555);
        let groups = vec!["Bếp".to_string(), "Nước".to_string(), "Điện".to_string()];
        let v = view_of(&guides, &groups, &[("TB-DIEN-01".into(), "Máy phát điện 1000 kVA".into())], false);
        assert_eq!(v.rows.len(), 3);
        assert_eq!(v.groups, vec![("Nước".to_string(), 1), ("Điện".to_string(), 2)]);
        assert_eq!(v.other, 0);
        assert_eq!(v.rows[0].updated, "02/12/2026");
        assert_eq!(v.rows[0].device_name, "Máy phát điện 1000 kVA");
        assert_eq!(v.rows[0].file_id.as_deref(), Some("HDFILE000001"));
        assert_eq!(v.devices.iter().map(|d| d.1.as_str()).collect::<Vec<_>>(), vec!["Máy phát điện 1000 kVA", "TB-NUOC-07"]);
    }

    fn req(mode: &str) -> AddRequest {
        AddRequest { mode: mode.into(), file_name: "HD may phat.pdf".into(), ..Default::default() }
    }

    #[tokio::test]
    async fn new_guide_creates_folder_uploads_and_appends_a_row() {
        let (g, f) = setup("ROOT_HD_0003", true).await;
        let mut r = req("new");
        r.name = "Vận hành chiller".into();
        r.version = "v1".into();
        let (msg, id) = add(&g, &settings("ROOT_HD_0003"), &r, "Điều hòa", "TB-DH-01", b"%PDF-1", day(), &mut None).await.unwrap();
        assert!(msg.contains("dòng 5"), "{msg}");
        let f = f.lock().unwrap();
        let folder = f.files.iter().find(|x| x.name == FOLDER).expect("tạo thư mục Huong dan van hanh");
        assert_eq!(folder.parents, vec!["ROOT_HD_0003".to_string()]);
        let up = f.files.iter().find(|x| x.id == id).unwrap();
        assert_eq!(up.parents, vec![folder.id.clone()]);
        // ghi vào tab hướng dẫn (gid 555), dòng 5 (chỉ số 4): tên, nhóm, mã, phiên bản, ngày, file
        let w: Vec<&Value> = f.writes_by_gid.iter().filter(|(gid, _)| *gid == 555).map(|(_, v)| v).collect();
        assert_eq!(w.len(), 6);
        assert!(w.iter().all(|v| v["updateCells"]["start"]["rowIndex"] == 4));
        assert_eq!(w[1]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["stringValue"], "Điều hòa");
        assert_eq!(w[4]["updateCells"]["rows"][0]["values"][0]["userEnteredValue"]["numberValue"], day().serial());
    }

    #[tokio::test]
    async fn new_file_updates_only_file_date_and_version_and_reuses_folder() {
        let (g, f) = setup("ROOT_HD_0004", true).await;
        f.lock().unwrap().add_folder("HDFOLDER0001", "Hướng dẫn vận hành", Some("ROOT_HD_0004"));
        f.lock().unwrap().add_file("OLDFILE00001", "HD may phat.pdf", "HDFOLDER0001", "2026-01-01T00:00:00Z", b"%PDF-0");
        let mut r = req("file");
        r.key = "r2".into();
        r.name = "VẬN HÀNH MÁY PHÁT DỰ PHÒNG".into();
        r.version = "v4".into();
        add(&g, &settings("ROOT_HD_0004"), &r, "", "", b"%PDF-2", day(), &mut None).await.unwrap();
        let f = f.lock().unwrap();
        assert_eq!(f.files.iter().filter(|x| x.mime == fake::FOLDER && fold(&x.name) == "huong dan van hanh").count(), 1, "không tạo thư mục mới");
        assert!(f.files.iter().any(|x| x.name == "HD may phat (2).pdf"), "trùng tên thì thêm (2)");
        let cols: Vec<i64> = f.writes_by_gid.iter().map(|(_, v)| v["updateCells"]["start"]["columnIndex"].as_i64().unwrap()).collect();
        assert_eq!(cols, vec![3, 4, 5]);
        assert!(f.writes_by_gid.iter().all(|(_, v)| v["updateCells"]["start"]["rowIndex"] == 1));
    }

    #[tokio::test]
    async fn changed_or_duplicate_rows_are_refused_before_upload() {
        let (g, f) = setup("ROOT_HD_0005", true).await;
        let s = settings("ROOT_HD_0005");
        let mut r = req("file");
        r.key = "r2".into();
        r.name = "Tên khác".into();
        assert!(add(&g, &s, &r, "", "", b"x", day(), &mut None).await.unwrap_err().contains("vừa bị đổi"));
        let mut r = req("new");
        r.name = "chuyen nguon ats".into();
        assert!(add(&g, &s, &r, "Điện", "", b"x", day(), &mut None).await.unwrap_err().contains("đã có"));
        let mut r = req("new");
        r.name = "Mới".into();
        r.file_name = "a.exe".into();
        assert!(add(&g, &s, &r, "Điện", "", b"x", day(), &mut None).await.is_err());
        assert!(add(&g, &s, &req("new"), "Điện", "", b"x", day(), &mut None).await.unwrap_err().contains("tên hướng dẫn"));
        let big = vec![0u8; MAX_UPLOAD_BYTES + 1];
        assert!(add(&g, &s, &req("new"), "Điện", "", &big, day(), &mut None).await.unwrap_err().contains("giới hạn tối đa 20 MB"));
        let f = f.lock().unwrap();
        assert!(f.writes_by_gid.is_empty() && !f.files.iter().any(|x| x.mime != fake::FOLDER), "chưa tải gì lên, chưa ghi gì");
    }

    #[tokio::test]
    async fn file_info_only_for_files_under_the_root() {
        let (g, f) = setup("ROOT_HD_0006", true).await;
        {
            let mut f = f.lock().unwrap();
            f.add_folder("HDFOLDER0002", "Huong dan van hanh", Some("ROOT_HD_0006"));
            f.add_file("HDFILE000001", "May phat v3.pdf", "HDFOLDER0002", "2026-12-02T00:00:00Z", b"%PDF");
            f.add_folder("OTHERROOT001", "Khác", None);
            f.add_file("OUTSIDE00001", "x.pdf", "OTHERROOT001", "2026-12-02T00:00:00Z", b"%PDF");
        }
        let s = settings("ROOT_HD_0006");
        let ok = file_info(&g, &s, "HDFILE000001").await.unwrap();
        assert_eq!((ok.name.as_str(), ok.xem.as_str()), ("May phat v3.pdf", "pdf"));
        assert!(file_info(&g, &s, "OUTSIDE00001").await.unwrap_err().contains("không nằm trong"));
    }
}
