//! Server functions (ADMIN only) for Cài đặt › C. Database. No function here returns a connection address:
//! only name, host, provider, status and size. The shared helpers (mask, size text) run in the browser too.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// One data group of section D. `code` is fixed (shown in the rename dialog, searched in code and in read.md);
/// `default_name` is the name before any rename; `tables` are the Postgres tables of the group (empty = the app does
/// not exist yet: "Chưa có dữ liệu"). Every table of the app belongs to exactly one group (test `every_table_has_a_group`).
pub struct GroupDef {
    pub code: &'static str,
    pub app: &'static str,
    pub default_name: &'static str,
    pub tables: &'static [&'static str],
}

/// Code of the group that always stays on the main database (accounts, logs, keys, list of databases).
pub const SYSTEM_GROUP: &str = "he_thong";

/// THE list of data groups (one place for screen, code and docs). Order = order on screen.
pub const GROUPS: &[GroupDef] = &[
    GroupDef { code: "thiet_bi", app: "Bảo trì", default_name: "Danh sách thiết bị", tables: &["equipment", "equipment_groups"] },
    GroupDef {
        code: "lich_su_bao_tri",
        app: "Bảo trì",
        default_name: "Lịch sử bảo trì",
        tables: &["maintenance_log_entries", "maintenance_executions", "maintenance_plans", "plan_months", "maintenance_schedules"],
    },
    GroupDef { code: "lich_su_sua_chua", app: "Bảo trì", default_name: "Lịch sử sửa chữa", tables: &["repair_log_entries"] },
    GroupDef {
        code: "phieu_yeu_cau",
        app: "MAINTENANCE REQUIRED",
        default_name: "Phiếu yêu cầu",
        tables: &["facility_repairs", "facility_repair_parts", "facility_repair_photos", "facility_repair_events", "repair_areas", "repair_categories"],
    },
    GroupDef {
        code: "tiec",
        app: "Lịch tiệc",
        default_name: "Tiệc",
        tables: &["events", "event_layouts", "banquet_events", "banquet_event_links", "processed_mails"],
    },
    GroupDef {
        code: "kho_cc_dc",
        app: "Lịch tiệc",
        default_name: "Kho CC-DC cho sự kiện",
        tables: &["ccdc_thiet_bi", "ccdc_tieu_chuan", "ccdc_tieu_chuan_so_luong", "ccdc_sanh", "ccdc_loai_su_kien", "ccdc_bo_phan_cach_tinh", "ccdc_he_so", "ccdc_tu_khoa", "ccdc_tu_khoa_dung_cu", "ccdc_nhom"],
    },
    GroupDef { code: "ho_so", app: "Hồ sơ", default_name: "Hồ sơ", tables: &["ho_so_log"] },
    GroupDef { code: "huong_dan_van_hanh", app: "Hồ sơ", default_name: "Hướng dẫn vận hành", tables: &[] },
    GroupDef { code: "so_lieu_nang_luong", app: "Năng Lượng", default_name: "Số liệu năng lượng", tables: &["nang_luong_ngay"] },
    GroupDef { code: "bang_dung_chung", app: "Dữ liệu chung", default_name: "Bảng dùng chung", tables: &["dlc_muc", "dlc_lan", "dlc_cu"] },
    GroupDef {
        code: SYSTEM_GROUP,
        app: "Hệ thống",
        default_name: "Tài khoản, nhật ký, khóa",
        tables: &[
            "users", "sessions", "login_attempts", "departments", "feature_settings", "feature_user_overrides", "app_settings",
            "google_keys", "app_google_keys", "server_settings", "data_databases", "data_groups", "data_group_locations",
            "data_transfers", "_nhom_migrations", "maintenance_history", "ccdc_nguoi_sua", "home_todo_settings", "mua_trang_tri", "bong_bong_nhan",
            "import_logs", "export_logs", "sheet_sources", "sheet_source_issues", "sheet_cho_ghi", "facility_repair_settings", "ho_so_settings", "ho_so_cho_ghi", "dlc_danh_sach", "dlc_nguon",
            "cd_phien", "cd_nguon", "cd_bang", "cd_bang_dong", "cd_mau", "cd_lan", "cd_doi",
            "anh_thiet_bi", "bong_bong_tin",
            "qr_mau", "qr_ban", "qr_ma", "qr_quet", "qr_in",
            "ma_thiet_bi", "doi_ma_lan", "doi_ma_dong", "doi_ma_nhap",
            "_sqlx_migrations",
        ],
    },
];

pub fn group(code: &str) -> Option<&'static GroupDef> {
    GROUPS.iter().find(|g| g.code == code)
}

/// Why "Chuyển dữ liệu" is refused for a group (`None` = it can move). Phần 2 (20/12/2026): bốn nhóm Bảo trì,
/// MAINTENANCE REQUIRED chuyển được (khóa ngoại giữa nhóm đã gỡ, đọc chéo qua bản sao tra cứu). H1 (a): câu ngắn.
pub fn move_block(code: &str) -> Option<&'static str> {
    match code {
        SYSTEM_GROUP => Some("Luôn ở database chính"),
        "tiec" | "ho_so" | "kho_cc_dc" | "so_lieu_nang_luong" | "bang_dung_chung" | "thiet_bi" | "lich_su_bao_tri" | "lich_su_sua_chua" | "phieu_yeu_cau" => None,
        c if group(c).is_some_and(|g| !g.tables.is_empty()) => Some(NOT_MOVABLE_YET),
        _ => Some("Chưa có bảng để chuyển."),
    }
}

/// H1 (a): dòng dưới nút "Chuyển dữ liệu" mờ của nhóm có bảng mà chưa chuyển được.
pub const NOT_MOVABLE_YET: &str = "Nhóm này chưa chuyển được sang database khác.";

/// Bảng phụ của app không thuộc nhóm nào: bản sao tra cứu thiết bị (`server/databases/lookup.rs`), tạo lại trên
/// database cần đến, không chép khi chuyển (G1 b).
pub const AUX_TABLES: &[&str] = &["equipment_lookup"];

/// What the app may not do while the group is moving (dialog "Chuyển dữ liệu").
pub fn read_only_phrase(code: &str) -> &'static str {
    match code {
        "tiec" => "không thêm, sửa, xóa tiệc được",
        "ho_so" => "không thêm, gia hạn file hồ sơ được",
        "kho_cc_dc" => "không sửa danh mục, thông số CHECKS-CC-DC được",
        "thiet_bi" => "không thêm, sửa, ẩn thiết bị và không đồng bộ Sheet Danh sách thiết bị được; Lịch sử, Phiếu vẫn ghi được",
        "lich_su_bao_tri" => "không thêm, xóa, nhập, đồng bộ lịch sử bảo trì được",
        "lich_su_sua_chua" => "không đồng bộ lịch sử sửa chữa được",
        "so_lieu_nang_luong" => "không đồng bộ số liệu năng lượng được",
        "phieu_yeu_cau" => "không báo, nhận, cập nhật phiếu yêu cầu được",
        _ => "không thêm, sửa, xóa dữ liệu được",
    }
}

/// What the app may do again after a failed move (error box).
pub fn reopen_phrase(code: &str) -> &'static str {
    match code {
        "tiec" => "thêm, sửa, xóa tiệc được như cũ",
        "ho_so" => "thêm, gia hạn file hồ sơ được như cũ",
        "kho_cc_dc" => "sửa danh mục, thông số CHECKS-CC-DC được như cũ",
        "thiet_bi" => "thêm, sửa, ẩn thiết bị được như cũ",
        "lich_su_bao_tri" => "thêm, xóa, nhập lịch sử bảo trì được như cũ",
        "lich_su_sua_chua" => "đồng bộ lịch sử sửa chữa được như cũ",
        "so_lieu_nang_luong" => "đồng bộ số liệu năng lượng được như cũ",
        "phieu_yeu_cau" => "báo, nhận, cập nhật phiếu yêu cầu được như cũ",
        _ => "thêm, sửa, xóa dữ liệu được như cũ",
    }
}

/// One "Chuyển dữ liệu" (running, failed or done). Times `dd/mm/yyyy HH:MM` (VN time).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransferView {
    pub id: String,
    pub from_name: String,
    pub to_name: String,
    /// "running" | "done" | "failed"
    pub status: String,
    /// "copy" | "verify" | "switch" | "end"
    pub step: String,
    pub attempt: i32,
    pub rows_total: i64,
    pub rows_done: i64,
    pub bytes: i64,
    /// Rows missing per attempt (negative = extra rows).
    pub missing: Vec<i64>,
    pub error_code: String,
    pub error_text: String,
    pub started_at: String,
    pub finished_at: String,
    /// The target was prepared (tables made or found empty), i.e. something may have been copied.
    pub target_ready: bool,
    /// The partial copy of a failed move was removed.
    pub cleaned: bool,
}

impl TransferView {
    /// Progress bar: copy 0–45 %, count check 45–90 %, switch 95 %, done 100 %.
    pub fn percent(&self) -> u8 {
        let part = |done: i64| if self.rows_total > 0 { (done.clamp(0, self.rows_total) as f64 / self.rows_total as f64 * 45.0) as u8 } else { 45 };
        match (self.status.as_str(), self.step.as_str()) {
            ("done", _) => 100,
            (_, "copy") => part(self.rows_done),
            (_, "verify") => 45 + part(self.rows_done),
            _ => 95,
        }
    }
}

/// The old copy kept after a move (until "Đã kiểm tra, xóa bản cũ").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldCopyBrief {
    pub database_name: String,
    /// `None` = that database did not answer.
    pub size_bytes: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransferRoom {
    pub group_bytes: i64,
    pub from_name: String,
    pub to_name: String,
    pub target_used: i64,
    pub target_limit: Option<i64>,
    pub fits: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OldCopyDetails {
    pub old_name: String,
    pub old_bytes: i64,
    pub old_rows: i64,
    pub new_name: String,
    pub new_rows: i64,
    pub moved_at: String,
    pub used_after: Option<i64>,
    pub limit: Option<i64>,
}

/// "12.480" (Vietnamese thousands dot).
pub fn count_text(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// One row of section D.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataGroupItem {
    pub code: String,
    pub app: String,
    /// Name shown now (renamed or default).
    pub name: String,
    pub default_name: String,
    pub tables: Vec<String>,
    pub is_system: bool,
    /// Sum of the tables' size; `None` = no table yet ("Chưa có dữ liệu").
    pub size_bytes: Option<i64>,
    /// Database holding the group now.
    pub database_name: String,
    /// Empty = the main database.
    pub database_id: String,
    /// Why "Chuyển dữ liệu" is refused (see `move_block`).
    pub move_block: Option<String>,
    /// The database holding the group did not answer (size not read).
    pub size_unknown: bool,
    pub old: Option<OldCopyBrief>,
    /// Last move of the group, if any.
    pub transfer: Option<TransferView>,
    /// The group's structure update failed at startup: the group is read-only (`migrations_nhom/`, khung 1).
    pub update_error: Option<UpdateErrorView>,
    /// H4 (a): "Bản sao tra cứu thiết bị chờ cập nhật…" (C3 a).
    pub lookup_pending: Option<String>,
    /// B8 (a): dòng trỏ tới dữ liệu không còn (báo, không tự sửa), mỗi phần tử một câu.
    pub mismatches: Vec<String>,
    /// E3 (a): lần tự sinh kế hoạch / tự đánh dấu bị bỏ qua vì một database không trả lời.
    pub skipped_job: Option<String>,
    /// Bước sửa dữ liệu chạy sau bản cập nhật nhóm không làm được (ví dụ L025: không tìm thấy đúng một bộ phận
    /// "Kỹ thuật" để đổi mã "KT" của kho CC-DC).
    #[serde(default)]
    pub update_note: Option<String>,
}

/// Line "✖ Chưa cập nhật được cấu trúc dữ liệu" of section D.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpdateErrorView {
    /// Lookup code `U-YYYYMMDD-HHMM-XXXX` (also in the server log).
    pub code: String,
    /// Cause (no database address).
    pub text: String,
}

/// Longest group name (rename dialog and server).
pub const GROUP_NAME_MAX: usize = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseItem {
    /// Empty for the main database.
    pub id: String,
    pub name: String,
    pub is_main: bool,
    pub host: String,
    pub provider: String,
    /// `Some(true)` connected, `Some(false)` error, `None` not checked yet.
    pub ok: Option<bool>,
    /// `dd/mm/yyyy HH:MM` (VN time); empty = never.
    pub last_ok_at: String,
    pub last_error: String,
    pub error_since: String,
    pub used_bytes: Option<i64>,
    /// `None` = "Không rõ giới hạn".
    pub limit_bytes: Option<i64>,
    pub scanned_at: String,
    pub groups: Vec<String>,
    pub added_at: String,
    pub added_by_name: String,
    /// Longest wait for "Kiểm tra" and the size scan, in seconds (⋯ → "Sửa thời gian chờ").
    pub timeout_secs: i32,
}

/// Range of the wait the user may set (same as the server check).
pub const MIN_TIMEOUT_SECS: i32 = 5;
pub const MAX_TIMEOUT_SECS: i32 = 120;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabasePreview {
    pub host: String,
    pub provider: String,
    pub used_bytes: i64,
    pub limit_bytes: Option<i64>,
}

/// Address with the password replaced by `••••••••` (for showing the field when it is not being typed in).
pub fn mask_url(raw: &str) -> String {
    let Some(start) = raw.find("://").map(|i| i + 3) else { return raw.to_string() };
    let rest = &raw[start..];
    let auth_end = rest.find(['/', '?']).unwrap_or(rest.len());
    let Some(at) = rest[..auth_end].rfind('@') else { return raw.to_string() };
    let Some(colon) = rest[..at].find(':') else { return raw.to_string() };
    format!("{}{}••••••••{}", &raw[..start], &rest[..=colon], &rest[at..])
}

/// "820 KB", "186 MB", "1,2 GB" (Vietnamese decimal comma).
pub fn size_text(bytes: i64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes.max(0) as f64;
    if b < MB {
        format!("{} KB", (b / KB).round() as i64)
    } else if b < GB {
        format!("{} MB", (b / MB).round() as i64)
    } else {
        format!("{:.1} GB", b / GB).replace('.', ",")
    }
}

/// Whole percent used, capped at 100; `None` when the limit is unknown.
pub fn percent(used: i64, limit: Option<i64>) -> Option<u8> {
    let limit = limit.filter(|l| *l > 0)?;
    Some(((used.max(0) as f64 / limit as f64 * 100.0).round().min(100.0)) as u8)
}

#[cfg(feature = "ssr")]
fn parse_id(s: &str) -> Result<sqlx::types::Uuid, String> {
    sqlx::types::Uuid::parse_str(s.trim()).map_err(|_| "Mã database không hợp lệ".to_string())
}

#[cfg(feature = "ssr")]
fn done(r: Result<String, String>) -> MutationResult {
    match r {
        Ok(message) => MutationResult { ok: true, message, code: String::new() },
        Err(message) => MutationResult { ok: false, message, code: String::new() },
    }
}

#[server]
pub async fn list_databases() -> Result<Vec<DatabaseItem>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::{probe, store};
    use crate::server::db;

    require_root_admin().await?;
    let pool = db::pool();

    // old numbers are shown now; the next load shows the fresh ones
    let bg = pool.clone();
    tokio::spawn(async move { store::refresh_stale(&bg).await });

    let main_secs = store::main_timeout(pool).await;
    let main = probe::probe_pool(pool, probe::timeout(main_secs)).await;
    let now: String = sqlx::query_scalar("SELECT to_char(now() AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI')")
        .fetch_one(pool)
        .await
        .unwrap_or_default();
    let target = store::main_target();
    // chips: the groups each database holds, and "(bản cũ)" for an old copy kept there
    let names = crate::server::databases::groups::names(pool).await.map_err(ServerFnError::new)?;
    let locs = crate::server::databases::transfer::locations(pool).await.map_err(ServerFnError::new)?;
    let chips_of = |db: Option<sqlx::types::Uuid>| -> Vec<String> {
        let mut out = Vec::new();
        for g in GROUPS.iter().filter(|g| !g.tables.is_empty()) {
            let name = if g.code == SYSTEM_GROUP { "Hệ thống".to_string() } else { crate::server::databases::groups::shown_name(g.code, &names) };
            let loc = locs.get(g.code).cloned().unwrap_or_default();
            if loc.database_id == db {
                out.push(name.clone());
            }
            if loc.old_kept && loc.old_database_id == db {
                out.push(format!("{name} (bản cũ)"));
            }
        }
        out
    };
    let main_groups = chips_of(None);
    let mut out = vec![DatabaseItem {
        id: String::new(),
        name: "Database chính".to_string(),
        is_main: true,
        host: target.as_ref().map(|t| t.host.clone()).unwrap_or_default(),
        provider: target.as_ref().map(|t| t.provider.to_string()).unwrap_or_default(),
        ok: Some(main.is_ok()),
        last_ok_at: if main.is_ok() { now.clone() } else { String::new() },
        last_error: main.as_ref().err().cloned().unwrap_or_default(),
        error_since: String::new(),
        used_bytes: main.as_ref().ok().map(|p| p.used_bytes),
        limit_bytes: main.as_ref().ok().and_then(|p| p.limit_bytes),
        scanned_at: now,
        groups: main_groups,
        added_at: String::new(),
        added_by_name: String::new(),
        timeout_secs: main_secs,
    }];

    let rows = store::list(pool).await.map_err(ServerFnError::new)?;
    out.extend(rows.into_iter().map(|r| DatabaseItem {
        ok: if !r.last_error.is_empty() {
            Some(false)
        } else if !r.last_ok_at.is_empty() {
            Some(true)
        } else {
            None
        },
        id: r.id.to_string(),
        name: r.name,
        is_main: false,
        host: r.host,
        provider: r.provider,
        last_ok_at: r.last_ok_at,
        last_error: r.last_error,
        error_since: r.error_since,
        used_bytes: r.used_bytes,
        limit_bytes: r.limit_bytes,
        scanned_at: r.scanned_at,
        groups: chips_of(Some(r.id)),
        added_at: r.added_at,
        added_by_name: r.added_by_name,
        timeout_secs: r.timeout_secs,
    }));
    Ok(out)
}

/// Try an address before saving (box "Kết quả kiểm tra"). Err = sentence for the user.
#[server]
pub async fn preview_database(raw: String) -> Result<Result<DatabasePreview, String>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    require_root_admin().await?;
    Ok(store::preview(db::pool(), &raw).await.map(|(t, p)| DatabasePreview {
        host: t.host,
        provider: t.provider.to_string(),
        used_bytes: p.used_bytes,
        limit_bytes: p.limit_bytes,
    }))
}

#[server]
pub async fn add_database(name: String, raw: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    Ok(done(store::add(db::pool(), Some(user.id), &name, &raw).await))
}

#[server]
pub async fn rename_database(id: String, name: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::rename(db::pool(), Some(user.id), id, &name).await))
}

#[server]
pub async fn delete_database(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::delete(db::pool(), Some(user.id), id).await))
}

/// "Kiểm tra" button. Empty id = the main database.
#[server]
pub async fn check_database(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::{probe, store};
    use crate::server::db;

    require_root_admin().await?;
    if id.trim().is_empty() {
        let pool = db::pool();
        let wait = probe::timeout(store::main_timeout(pool).await);
        return Ok(done(probe::probe_pool(pool, wait).await.map(|_| "Database chính: kết nối được.".to_string())));
    }
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(done(store::check(db::pool(), id).await))
}

/// Section D: every data group with its name, tables, size, database, old copy and last move.
#[server]
pub async fn list_data_groups() -> Result<Vec<DataGroupItem>, ServerFnError> {
    use std::collections::HashMap;

    use crate::api::auth::require_root_admin;
    use crate::server::databases::{groups, store, transfer};
    use crate::server::db;

    require_root_admin().await?;
    let pool = db::pool();
    let names = groups::names(pool).await.map_err(ServerFnError::new)?;
    let locs = transfer::locations(pool).await.map_err(ServerFnError::new)?;
    let last = transfer::last_transfers(pool).await.map_err(ServerFnError::new)?;
    let db_names: HashMap<_, _> = store::list(pool).await.map_err(ServerFnError::new)?.into_iter().map(|r| (r.id, r.name)).collect();
    // sizes per database that holds a group or an old copy (an extra database that does not answer = unknown)
    let mut sizes: HashMap<Option<sqlx::types::Uuid>, Option<HashMap<String, i64>>> = HashMap::new();
    sizes.insert(None, Some(groups::table_sizes(pool).await.map_err(ServerFnError::new)?));
    for l in locs.values() {
        for id in [l.database_id, if l.old_kept { l.old_database_id } else { None }].into_iter().flatten() {
            if sizes.contains_key(&Some(id)) {
                continue;
            }
            let read = async {
                let ep = transfer::endpoint(pool, Some(id)).await?;
                groups::table_sizes(&ep.pool).await
            };
            let got = tokio::time::timeout(std::time::Duration::from_secs(20), read).await.ok().and_then(|r| r.ok());
            sizes.insert(Some(id), got);
        }
    }
    let name_of = |id: Option<sqlx::types::Uuid>| match id {
        None => transfer::MAIN_NAME.to_string(),
        Some(id) => db_names.get(&id).cloned().unwrap_or_else(|| "(database đã xóa)".to_string()),
    };
    let sum = |id: Option<sqlx::types::Uuid>, g: &GroupDef| -> Option<i64> {
        sizes.get(&id).cloned().flatten().map(|m| g.tables.iter().map(|t| m.get(*t).copied().unwrap_or(0)).sum())
    };
    Ok(GROUPS
        .iter()
        .map(|g| {
            let loc = locs.get(g.code).cloned().unwrap_or_default();
            let size = sum(loc.database_id, g);
            DataGroupItem {
                code: g.code.to_string(),
                app: g.app.to_string(),
                name: groups::shown_name(g.code, &names),
                default_name: g.default_name.to_string(),
                tables: g.tables.iter().map(|t| t.to_string()).collect(),
                is_system: g.code == SYSTEM_GROUP,
                size_bytes: (!g.tables.is_empty()).then(|| size.unwrap_or(0)),
                size_unknown: !g.tables.is_empty() && size.is_none(),
                database_name: name_of(loc.database_id),
                database_id: loc.database_id.map(|i| i.to_string()).unwrap_or_default(),
                move_block: move_block(g.code).map(str::to_string),
                old: loc.old_kept.then(|| OldCopyBrief { database_name: name_of(loc.old_database_id), size_bytes: sum(loc.old_database_id, g) }),
                transfer: last.get(g.code).map(transfer_view),
                update_error: crate::server::databases::routing::blocked(g.code).map(|(code, text)| UpdateErrorView { code, text }),
                lookup_pending: crate::server::databases::lookup::pending_text(g.code),
                mismatches: crate::server::databases::checks::mismatches(g.code),
                skipped_job: crate::server::databases::checks::skipped(g.code),
                update_note: crate::server::databases::checks::note(g.code),
            }
        })
        .collect())
}

#[cfg(feature = "ssr")]
fn transfer_view(t: &crate::server::databases::transfer::TransferRow) -> TransferView {
    TransferView {
        id: t.id.to_string(),
        from_name: t.from_name.clone(),
        to_name: t.to_name.clone(),
        status: t.status.clone(),
        step: t.step.clone(),
        attempt: t.attempt,
        rows_total: t.rows_total,
        rows_done: t.rows_done,
        bytes: t.bytes,
        missing: t.missing.clone(),
        error_code: t.error_code.clone(),
        error_text: t.error_text.clone(),
        started_at: t.started_at.clone(),
        finished_at: t.finished_at.clone(),
        target_ready: t.target_ready,
        cleaned: t.cleaned,
    }
}

#[cfg(feature = "ssr")]
fn parse_target(s: &str) -> Result<Option<sqlx::types::Uuid>, String> {
    if s.trim().is_empty() { Ok(None) } else { parse_id(s).map(Some) }
}

/// Last move of a group (the "Đang chuyển dữ liệu" box asks every 2 s).
#[server]
pub async fn data_transfer_status(code: String) -> Result<Option<TransferView>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    require_root_admin().await?;
    Ok(transfer::last_transfer(db::pool(), code.trim()).await.map_err(ServerFnError::new)?.as_ref().map(transfer_view))
}

/// "Chuyển sang": room on the chosen database (`to` empty = the main database). Err = sentence for the user.
#[server]
pub async fn transfer_preview(code: String, to: String) -> Result<Result<TransferRoom, String>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    require_root_admin().await?;
    let to = match parse_target(&to) {
        Ok(t) => t,
        Err(e) => return Ok(Err(e)),
    };
    Ok(transfer::preview(db::pool(), code.trim(), to).await.map(|p| TransferRoom {
        group_bytes: p.group_bytes,
        from_name: p.from_name,
        to_name: p.to_name,
        target_used: p.target_used,
        target_limit: p.target_limit,
        fits: p.fits,
    }))
}

/// "Bắt đầu chuyển". Ok: `code` of the result = id of the move.
#[server]
pub async fn start_data_transfer(code: String, to: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    let user = require_root_admin().await?;
    let to = match parse_target(&to) {
        Ok(t) => t,
        Err(e) => return Ok(done(Err(e))),
    };
    Ok(match transfer::start(db::pool(), Some(user.id), code.trim(), to).await {
        Ok(id) => MutationResult { ok: true, message: "Đã bắt đầu chuyển dữ liệu.".to_string(), code: id.to_string() },
        Err(e) => done(Err(e)),
    })
}

/// "Thử lại" of the error box: copies again from the start to the same database.
#[server]
pub async fn retry_data_transfer(code: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    let user = require_root_admin().await?;
    Ok(match transfer::retry(db::pool(), Some(user.id), code.trim()).await {
        Ok(id) => MutationResult { ok: true, message: "Đã bắt đầu chuyển lại.".to_string(), code: id.to_string() },
        Err(e) => done(Err(e)),
    })
}

/// "Đã kiểm tra, xóa bản cũ": numbers for the confirmation box.
#[server]
pub async fn old_copy_info(code: String) -> Result<Result<OldCopyDetails, String>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    require_root_admin().await?;
    Ok(transfer::old_copy(db::pool(), code.trim()).await.map(|o| OldCopyDetails {
        old_name: o.old_name,
        old_bytes: o.old_bytes,
        old_rows: o.old_rows,
        new_name: o.new_name,
        new_rows: o.new_rows,
        moved_at: o.moved_at,
        used_after: o.used_after,
        limit: o.limit,
    }))
}

/// "Xóa bản cũ" (`checked` = the box "Tôi đã kiểm tra…" is ticked). Cannot be undone; written to the change log.
#[server]
pub async fn delete_old_copy(code: String, checked: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::transfer;
    use crate::server::db;

    let user = require_root_admin().await?;
    Ok(done(transfer::delete_old(db::pool(), Some(user.id), code.trim(), checked).await))
}

/// ✎ of section D: new name for group `code`; its default name = "Về tên gốc".
#[server]
pub async fn rename_data_group(code: String, name: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::groups;
    use crate::server::db;

    let user = require_root_admin().await?;
    Ok(done(groups::rename(db::pool(), Some(user.id), code.trim(), &name).await))
}

/// "Sửa thời gian chờ". Empty id = the main database.
#[server]
pub async fn set_database_timeout(id: String, secs: i32) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::store;
    use crate::server::db;

    let user = require_root_admin().await?;
    let id = if id.trim().is_empty() {
        None
    } else {
        match parse_id(&id) {
            Ok(id) => Some(id),
            Err(e) => return Ok(done(Err(e))),
        }
    };
    Ok(done(store::set_timeout(db::pool(), Some(user.id), id, secs).await))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_only_the_password() {
        assert_eq!(
            mask_url("postgresql://chu:matkhau@ep-mau-123.ap-southeast-1.aws.neon.tech/neondb?sslmode=require"),
            "postgresql://chu:••••••••@ep-mau-123.ap-southeast-1.aws.neon.tech/neondb?sslmode=require"
        );
        assert_eq!(mask_url("postgres://chu@db.may-chu-mau.example/app"), "postgres://chu@db.may-chu-mau.example/app");
        assert_eq!(mask_url("postgres://chu:p@ss@db.may-chu-mau.example/app"), "postgres://chu:••••••••@db.may-chu-mau.example/app");
        assert_eq!(mask_url("dang go do"), "dang go do");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn timeout_range_matches_server() {
        use crate::server::databases::probe;
        assert_eq!((MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS), (probe::MIN_TIMEOUT_SECS, probe::MAX_TIMEOUT_SECS));
    }

    #[test]
    fn sizes() {
        assert_eq!(size_text(820 * 1024), "820 KB");
        assert_eq!(size_text(186 * 1024 * 1024), "186 MB");
        assert_eq!(size_text(1288490189), "1,2 GB");
        assert_eq!(percent(186, Some(512)), Some(36));
        assert_eq!(percent(600, Some(512)), Some(100));
        assert_eq!(percent(1, None), None);
    }
}
