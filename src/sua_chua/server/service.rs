//! Lớp mỏng giữa hàm server (`api.rs`) và `repo.rs`/`sync.rs`: đổi người dùng đăng nhập thành `Actor`, đổi lỗi thành kết quả.

use leptos::prelude::ServerFnError;

use super::repo::{self, Actor, RepairError};
use super::{google, store, sync};
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::server::auth::users::AuthUser;

fn pool() -> &'static sqlx::PgPool {
    crate::server::db::pool()
}

/// Người dùng kèm quyền theo bộ phận kỹ thuật đang chọn (đọc database mỗi lần gọi, một câu lệnh).
pub async fn actor(u: &AuthUser) -> Result<Actor, sqlx::Error> {
    let a = repo::load_actor(pool(), u.id, &u.full_name, u.department_id, u.role.is_admin(), u.role.can_edit()).await?;
    Ok(a.limit(&crate::api::auth::allowed_features(u).await?))
}

async fn who(u: &AuthUser) -> Result<Actor, ServerFnError> {
    actor(u).await.map_err(db_error)
}

fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("sua_chua: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

fn outcome(r: Result<(String, String), RepairError>) -> Result<Outcome, ServerFnError> {
    match r {
        Ok((message, code)) => Ok(Outcome { ok: true, message, code, reopened: false }),
        Err(RepairError::Invalid(m)) => Ok(Outcome::failure(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

fn outcome_msg(r: Result<String, RepairError>) -> Result<Outcome, ServerFnError> {
    outcome(r.map(|m| (m, String::new())))
}

pub async fn list(u: &AuthUser, f: &RepairFilter) -> Result<RepairRows, ServerFnError> {
    repo::list(pool(), &who(u).await?, f).await.map_err(db_error)
}

pub async fn summary(u: &AuthUser) -> Result<RepairSummary, ServerFnError> {
    repo::summary(pool(), &who(u).await?).await.map_err(db_error)
}

/// Phiếu đang mở người này được xem (mọi tab trừ Đã đóng), tối đa `limit` phiếu mỗi tab: [Chờ xử lý, Đang sửa, Đang chờ duyệt].
pub async fn open_items(u: &AuthUser, limit: i64) -> Result<[Vec<RepairItem>; 3], ServerFnError> {
    let a = who(u).await?;
    let tab = |t: &str| RepairFilter { tab: t.to_string(), ..Default::default() };
    let (open, doing, waiting) = (tab(TAB_OPEN), tab(TAB_IN_PROGRESS), tab(TAB_WAITING));
    let (x, y, z) = tokio::try_join!(
        repo::export_items(pool(), &a, &open, limit),
        repo::export_items(pool(), &a, &doing, limit),
        repo::export_items(pool(), &a, &waiting, limit),
    )
    .map_err(db_error)?;
    Ok([x, y, z])
}

pub async fn overview(u: &AuthUser, ky: Option<String>, nam: Option<i32>) -> Result<crate::sua_chua::api::RepairOverview, ServerFnError> {
    let f = RepairFilter { ky, nam, ..Default::default() };
    super::tong_quan::load(pool(), &who(u).await?, &f, crate::server::auto_plan::today_vn()).await.map_err(db_error)
}

pub async fn detail(u: &AuthUser, id: &str) -> Result<Option<RepairDetail>, ServerFnError> {
    let a = who(u).await?;
    let d = repo::detail(pool(), &a, id).await.map_err(db_error)?;
    // Không có quyền Chi tiết: chỉ mở được khi phiếu có việc phải làm (các cửa sổ của nút chính cần dữ liệu này)
    match d {
        Some(d) if !a.can_detail && !d.allowed.any_action() => Err(ServerFnError::new("Bạn không được dùng tính năng này.")),
        d => Ok(d),
    }
}

pub async fn options(u: &AuthUser) -> Result<Options, ServerFnError> {
    repo::options(pool(), &who(u).await?).await.map_err(db_error)
}

pub async fn search_devices(u: &AuthUser, q: &str) -> Result<Vec<DeviceHit>, ServerFnError> {
    repo::search_devices(pool(), &who(u).await?, q).await.map_err(db_error)
}

pub async fn badges(u: &AuthUser, ids: &[String]) -> Result<Vec<Badge>, ServerFnError> {
    repo::badges(pool(), &who(u).await?, ids).await.map_err(db_error)
}

pub async fn report(u: &AuthUser, i: &ReportInput) -> Result<Outcome, ServerFnError> {
    let r = repo::report_or_reopen(pool(), &who(u).await?, i).await;
    let reopened = matches!(r, Ok((_, true)));
    Ok(Outcome { reopened, ..outcome(r.map(|(o, _)| o))? })
}

pub async fn supplement(u: &AuthUser, id: &str, i: &ReportInput) -> Result<Outcome, ServerFnError> {
    outcome(repo::supplement(pool(), &who(u).await?, id, i).await)
}

pub async fn claim(u: &AuthUser, id: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::claim(pool(), &who(u).await?, id).await)
}

pub async fn assignees(u: &AuthUser) -> Result<Assignees, ServerFnError> {
    match repo::assignees(pool(), &who(u).await?).await {
        Ok(v) => Ok(v),
        Err(RepairError::Invalid(m)) => Err(ServerFnError::new(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

pub async fn assign(u: &AuthUser, id: &str, user_id: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::assign(pool(), &who(u).await?, id, user_id).await)
}

pub async fn decide_result(u: &AuthUser, id: &str, approve: bool, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::decide_result(pool(), &who(u).await?, id, approve, note).await)
}

pub async fn parts_ready(u: &AuthUser, id: &str, i: &PartsInput) -> Result<Outcome, ServerFnError> {
    outcome(repo::parts_ready(pool(), &who(u).await?, id, i).await)
}

pub async fn vendor_ready(u: &AuthUser, id: &str, reply: &str, date: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::vendor_ready(pool(), &who(u).await?, id, reply, date).await)
}

pub async fn tech_department() -> Result<TechDepartment, ServerFnError> {
    repo::tech_department_view(pool()).await.map_err(db_error)
}

pub async fn save_tech_department(u: &AuthUser, id: &str) -> Result<Outcome, ServerFnError> {
    outcome_msg(repo::save_tech_department(pool(), &who(u).await?, id).await)
}

pub async fn support_department() -> Result<TechDepartment, ServerFnError> {
    repo::support_department_view(pool()).await.map_err(db_error)
}

pub async fn save_support_department(u: &AuthUser, id: &str) -> Result<Outcome, ServerFnError> {
    outcome_msg(repo::save_support_department(pool(), &who(u).await?, id).await)
}

pub async fn release(u: &AuthUser, id: &str, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::release(pool(), &who(u).await?, id, note).await)
}

pub async fn record_result(u: &AuthUser, id: &str, i: &ResultInput) -> Result<Outcome, ServerFnError> {
    outcome(repo::record_result(pool(), &who(u).await?, id, i).await)
}

pub async fn decide_scrap(u: &AuthUser, id: &str, approve: bool, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::decide_scrap(pool(), &who(u).await?, id, approve, note).await)
}

pub async fn save_category(u: &AuthUser, c: &Category) -> Result<Outcome, ServerFnError> {
    outcome_msg(repo::save_category(pool(), &who(u).await?, c).await)
}


fn vn(t: Option<chrono::DateTime<chrono::Utc>>) -> Option<String> {
    t.map(|t| t.with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).unwrap()).format("%d/%m/%Y %H:%M").to_string())
}

pub async fn settings_view() -> Result<SettingsView, ServerFnError> {
    let p = pool();
    let s = store::load(p).await.map_err(db_error)?;
    let data = repo::data(p);
    let dirty: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repairs WHERE sheet_dirty").fetch_one(&data).await.map_err(db_error)?;
    let pending_photos: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repair_photos WHERE drive_file_id IS NULL").fetch_one(&data).await.map_err(db_error)?;
    let next = sync::secs_until_next(p).await.map(|secs| chrono::Utc::now() + chrono::Duration::milliseconds((secs.max(0.0) * 1000.0) as i64));
    Ok(SettingsView {
        sheet: s.sheet_id.clone(),
        tab: s.tab_name.clone(),
        folder: s.folder_id.clone(),
        interval_minutes: s.interval_minutes,
        last_sync_at: vn(s.last_sync_at),
        last_sync_ok: s.last_sync_ok,
        last_sync_message: s.last_sync_message.clone(),
        last_sync_auto: s.last_sync_auto,
        next_sync_at: if s.interval_minutes.is_some() { vn(next) } else { None },
        dirty,
        pending_photos,
        sa_email: crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua),
        categories: repo::categories(p, true).await.map_err(db_error)?,
    })
}

pub async fn save_settings(u: &AuthUser, sheet: &str, tab: &str, folder: &str, interval: Option<i32>) -> Result<SettingsView, ServerFnError> {
    let sheet_id = logic::sheet_id_from_input(sheet).map_err(ServerFnError::new)?;
    let folder_id = logic::folder_id_from_input(folder).map_err(ServerFnError::new)?;
    let tab = tab.trim();
    if tab.chars().count() > 100 {
        return Err(ServerFnError::new("Tên tab dài quá 100 ký tự."));
    }
    if !sheet_id.is_empty() && tab.is_empty() {
        return Err(ServerFnError::new("Nhập tên tab của Google Sheet."));
    }
    let interval = crate::server::sync_schedule::validate_interval(interval).map_err(ServerFnError::new)?;
    let p = pool();
    store::save(p, u.id, &sheet_id, tab, &folder_id, interval).await.map_err(db_error)?;
    repo::audit(p, u.id, format!("Cài đặt Google của Sửa chữa: Sheet {} · tab “{}” · thư mục ảnh {} · tự đồng bộ {}", if sheet_id.is_empty() { "chưa đặt" } else { "đã đặt" }, tab, if folder_id.is_empty() { "chưa đặt" } else { "đã đặt" }, interval.map_or("tắt".to_string(), |m| format!("{m} phút"))))
        .await
        .map_err(db_error)?;
    crate::server::sync_schedule::wake();
    settings_view().await
}

fn line(level: &str, text: String) -> CheckLine {
    CheckLine { level: level.to_string(), text }
}

/// Giá trị đang có trong ba ô của trang Cài đặt, đã tách ID (`Err` = link sai định dạng).
pub struct CheckInput {
    sheet: Result<String, String>,
    tab: String,
    folder: Result<String, String>,
}

impl CheckInput {
    pub fn new(sheet: &str, tab: &str, folder: &str) -> Self {
        Self { sheet: logic::sheet_id_from_input(sheet), tab: tab.trim().to_string(), folder: logic::folder_id_from_input(folder) }
    }

    /// Khác cấu hình đã lưu (so theo ID: dán link của đúng Sheet đang lưu thì không tính là khác).
    pub fn differs(&self, s: &store::Settings) -> bool {
        self.sheet.as_deref() != Ok(s.sheet_id.as_str()) || self.tab != s.tab_name.trim() || self.folder.as_deref() != Ok(s.folder_id.as_str())
    }
}

/// "Kiểm tra kết nối": kiểm đúng cái đang ghi trong ô, không đọc cấu hình đã lưu để kiểm và không tự lưu (L031).
pub async fn check_connection(sheet: &str, tab: &str, folder: &str) -> Result<Vec<CheckLine>, ServerFnError> {
    let i = CheckInput::new(sheet, tab, folder);
    let unsaved = i.differs(&store::load(pool()).await.map_err(db_error)?);
    let sa = crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua);
    let mut out = match google::Google::connect().await {
        Ok(g) => {
            let mut out = vec![line("ok", format!("Đã có khóa Service Account{}.", sa.as_deref().map(|e| format!(" ({e})")).unwrap_or_default()))];
            out.extend(check_lines(&g, &i, sa.as_deref()).await);
            out
        }
        // Chưa có khóa Google: vẫn báo link sai định dạng nếu có
        Err(e) => std::iter::once(e.message(sa.as_deref())).chain(i.sheet.err()).chain(i.folder.err()).map(|m| line("err", m)).collect(),
    };
    if unsaved {
        out.push(line("warn", "Đây là thông tin đang nhập, chưa lưu. Bấm Lưu để app dùng.".to_string()));
    }
    Ok(out)
}

pub async fn check_lines(g: &google::Google, i: &CheckInput, sa: Option<&str>) -> Vec<CheckLine> {
    let mut out = Vec::new();
    let tab_name = i.tab.as_str();
    match &i.sheet {
        Err(m) => out.push(line("err", m.clone())),
        Ok(id) if id.is_empty() => out.push(line("warn", "Chưa đặt Google Sheet và tên tab: dữ liệu chỉ lưu trong app.".to_string())),
        Ok(_) if tab_name.is_empty() => out.push(line("err", "Nhập tên tab của Google Sheet.".to_string())),
        Ok(sheet_id) => match g.resolve_tab(sheet_id, tab_name).await {
            Err(e) => out.push(line("err", e.message(sa))),
            Ok(tab) => match g.read(sheet_id, &tab.title).await {
                Err(e) => out.push(line("err", e.message(sa))),
                Ok(rows) => {
                    let header = rows.first().cloned().unwrap_or_default();
                    let (cols, add) = crate::sua_chua::sheet_map::plan_headers(&header);
                    if tab.title != tab_name {
                        out.push(line("warn", format!("Tên tab trong Cài đặt là “{}” nhưng tab thật là “{}”: app dùng tab thật. Nên sửa Cài đặt cho khớp.", tab_name, tab.title)));
                    }
                    out.push(line("ok", format!("Đọc được tab “{}” ({} dòng dữ liệu).", tab.title, rows.len().saturating_sub(1))));
                    match crate::sua_chua::sheet_map::missing_message(&add) {
                        None if cols.index.contains_key(&crate::sua_chua::sheet_map::Field::Code) => out.push(line("ok", "Đủ các cột tiêu đề.".to_string())),
                        None => out.push(line("ok", "Đủ các cột cần dùng. Sheet không có cột MÃ YÊU CẦU: app nhận dòng theo thời điểm gửi, người yêu cầu, hạng mục và mô tả.".to_string())),
                        Some(m) => out.push(line("err", m)),
                    }
                }
            },
        },
    }
    match &i.folder {
        Err(m) => out.push(line("err", m.clone())),
        Ok(id) if id.is_empty() => out.push(line("warn", "Chưa đặt thư mục Google Drive: ảnh sẽ giữ tạm trong app (xem được, chưa lưu lên Drive).".to_string())),
        Ok(folder_id) => match g.meta(folder_id).await {
            Err(e) => out.push(line("err", e.message(sa))),
            Ok(m) if m.mime != google::FOLDER_MIME => out.push(line("err", "ID này không phải thư mục Google Drive.".to_string())),
            Ok(m) if !m.can_add_children => out.push(line("err", format!("Chỉ xem được thư mục “{}”, chưa thêm được file. Chia sẻ lại với quyền Người chỉnh sửa.", m.name))),
            Ok(m) => out.push(line("ok", format!("Thư mục ảnh “{}” ghi được.", m.name))),
        },
    }
    out
}

pub async fn sync_now(u: &AuthUser, chieu: sync::Chieu) -> Result<Outcome, ServerFnError> {
    let p = pool();
    let s = store::load(p).await.map_err(db_error)?;
    if !s.sheet_configured() && !s.folder_configured() {
        return Ok(Outcome::failure("Chưa đặt Google Sheet hoặc thư mục ảnh trong Cài đặt."));
    }
    let _ = u;
    // Chạy nhiều lượt nếu còn việc (mỗi lượt có giới hạn số dòng/ảnh)
    let mut total = sync::Report::default();
    for _ in 0..5 {
        match sync::run_dir(p, false, chieu).await {
            Ok(r) => {
                total.photos += r.photos;
                total.imported += r.imported;
                total.updated += r.updated;
                total.appended += r.appended;
                if !r.more {
                    break;
                }
            }
            Err(m) => return Ok(Outcome::failure(m)),
        }
    }
    Ok(Outcome { ok: true, message: format!("Đã đồng bộ: {}", total.summary()), code: String::new(), reopened: false })
}

/// "Kiểm tra dữ liệu": đọc Sheet để so với app, không ghi gì.
pub async fn check_data() -> Result<crate::sua_chua::api::DataCheck, ServerFnError> {
    let p = pool();
    let s = store::load(p).await.map_err(db_error)?;
    if !s.sheet_configured() && !s.folder_configured() {
        return Ok(crate::sua_chua::api::DataCheck { ok: false, message: "Chưa đặt Google Sheet hoặc thư mục ảnh trong Cài đặt.".into(), ..Default::default() });
    }
    Ok(match sync::kiem_tra(p).await {
        Ok(k) => crate::sua_chua::api::DataCheck::from_counts(k.sheet_moi, k.app_chua_ghi, k.anh_cho),
        Err(m) => crate::sua_chua::api::DataCheck { ok: false, message: m, ..Default::default() },
    })
}
