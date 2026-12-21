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

pub fn actor(u: &AuthUser) -> Actor {
    Actor { id: u.id, full_name: u.full_name.clone(), department_id: u.department_id, is_admin: u.role.is_admin(), can_handle: u.role.can_edit() }
}

fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("sua_chua: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

fn outcome(r: Result<(String, String), RepairError>) -> Result<Outcome, ServerFnError> {
    match r {
        Ok((message, code)) => Ok(Outcome { ok: true, message, code }),
        Err(RepairError::Invalid(m)) => Ok(Outcome::failure(m)),
        Err(RepairError::Db(e)) => Err(db_error(e)),
    }
}

fn outcome_msg(r: Result<String, RepairError>) -> Result<Outcome, ServerFnError> {
    outcome(r.map(|m| (m, String::new())))
}

pub async fn list(u: &AuthUser, f: &RepairFilter) -> Result<RepairRows, ServerFnError> {
    repo::list(pool(), &actor(u), f).await.map_err(db_error)
}

pub async fn summary(u: &AuthUser) -> Result<RepairSummary, ServerFnError> {
    repo::summary(pool(), &actor(u)).await.map_err(db_error)
}

pub async fn detail(u: &AuthUser, id: &str) -> Result<Option<RepairDetail>, ServerFnError> {
    repo::detail(pool(), &actor(u), id).await.map_err(db_error)
}

pub async fn options(u: &AuthUser) -> Result<Options, ServerFnError> {
    repo::options(pool(), &actor(u)).await.map_err(db_error)
}

pub async fn search_devices(q: &str) -> Result<Vec<DeviceHit>, ServerFnError> {
    repo::search_devices(pool(), q).await.map_err(db_error)
}

pub async fn badges(ids: &[String]) -> Result<Vec<Badge>, ServerFnError> {
    repo::badges(pool(), ids).await.map_err(db_error)
}

pub async fn report(u: &AuthUser, i: &ReportInput) -> Result<Outcome, ServerFnError> {
    outcome(repo::report(pool(), &actor(u), i).await)
}

pub async fn confirm(u: &AuthUser, id: &str, decision: &str, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::confirm(pool(), &actor(u), id, decision, note).await)
}

pub async fn claim(u: &AuthUser, id: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::claim(pool(), &actor(u), id).await)
}

pub async fn release(u: &AuthUser, id: &str, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::release(pool(), &actor(u), id, note).await)
}

pub async fn record_result(u: &AuthUser, id: &str, i: &ResultInput) -> Result<Outcome, ServerFnError> {
    outcome(repo::record_result(pool(), &actor(u), id, i).await)
}

pub async fn add_note(u: &AuthUser, id: &str, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::add_note(pool(), &actor(u), id, note).await)
}

pub async fn decide_scrap(u: &AuthUser, id: &str, approve: bool, note: &str) -> Result<Outcome, ServerFnError> {
    outcome(repo::decide_scrap(pool(), &actor(u), id, approve, note).await)
}

pub async fn save_category(u: &AuthUser, id: &str, name: &str, requires_location: bool, is_active: bool) -> Result<Outcome, ServerFnError> {
    outcome_msg(repo::save_category(pool(), &actor(u), id, name, requires_location, is_active).await)
}

pub async fn save_area(u: &AuthUser, id: &str, name: &str, is_active: bool) -> Result<Outcome, ServerFnError> {
    outcome_msg(repo::save_area(pool(), &actor(u), id, name, is_active).await)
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
        areas: repo::areas(p).await.map_err(db_error)?,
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
    crate::server::scheduler::wake();
    settings_view().await
}

pub async fn check_connection() -> Result<Vec<CheckLine>, ServerFnError> {
    let p = pool();
    let s = store::load(p).await.map_err(db_error)?;
    let line = |level: &str, text: String| CheckLine { level: level.to_string(), text };
    let mut out = Vec::new();
    let sa = crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua);
    let g = match google::Google::connect().await {
        Ok(g) => g,
        Err(e) => {
            out.push(line("err", e.message(sa.as_deref())));
            return Ok(out);
        }
    };
    out.push(line("ok", format!("Đã có khóa Service Account{}.", sa.as_deref().map(|e| format!(" ({e})")).unwrap_or_default())));

    if !s.sheet_configured() {
        out.push(line("warn", "Chưa đặt Google Sheet và tên tab: dữ liệu chỉ lưu trong app.".to_string()));
    } else {
        match g.resolve_tab(&s.sheet_id, &s.tab_name).await {
            Err(e) => out.push(line("err", e.message(sa.as_deref()))),
            Ok(tab) => match g.read(&s.sheet_id, &tab.title).await {
                Err(e) => out.push(line("err", e.message(sa.as_deref()))),
                Ok(rows) => {
                    let header = rows.first().cloned().unwrap_or_default();
                    let (_, add) = crate::sua_chua::sheet_map::plan_headers(&header);
                    if tab.title != s.tab_name.trim() {
                        out.push(line("warn", format!("Tên tab trong Cài đặt là “{}” nhưng tab thật là “{}”: app dùng tab thật. Nên sửa Cài đặt cho khớp.", s.tab_name, tab.title)));
                    }
                    out.push(line("ok", format!("Đọc được tab “{}” ({} dòng dữ liệu).", tab.title, rows.len().saturating_sub(1))));
                    if add.is_empty() {
                        out.push(line("ok", "Đủ các cột tiêu đề.".to_string()));
                    } else {
                        out.push(line("warn", format!("Sẽ tự thêm {} cột còn thiếu ở cuối hàng tiêu đề: {}.", add.len(), add.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(", "))));
                    }
                }
            },
        }
    }
    if !s.folder_configured() {
        out.push(line("warn", "Chưa đặt thư mục Google Drive: ảnh sẽ giữ tạm trong app (xem được, chưa lưu lên Drive).".to_string()));
    } else {
        match g.meta(&s.folder_id).await {
            Err(e) => out.push(line("err", e.message(sa.as_deref()))),
            Ok(m) if m.mime != google::FOLDER_MIME => out.push(line("err", "ID này không phải thư mục Google Drive.".to_string())),
            Ok(m) if !m.can_add_children => out.push(line("err", format!("Chỉ xem được thư mục “{}”, chưa thêm được file. Chia sẻ lại với quyền Người chỉnh sửa.", m.name))),
            Ok(m) => out.push(line("ok", format!("Thư mục ảnh “{}” ghi được.", m.name))),
        }
    }
    Ok(out)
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
                total.header_added += r.header_added;
                if !r.more {
                    break;
                }
            }
            Err(m) => return Ok(Outcome::failure(m)),
        }
    }
    Ok(Outcome { ok: true, message: format!("Đã đồng bộ: {}", total.summary()), code: String::new() })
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
