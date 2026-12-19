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
    GroupDef { code: "ho_so", app: "Hồ sơ", default_name: "Hồ sơ", tables: &["ho_so_log"] },
    GroupDef { code: "huong_dan_van_hanh", app: "Hồ sơ", default_name: "Hướng dẫn vận hành", tables: &[] },
    GroupDef { code: "so_lieu_nang_luong", app: "Năng Lượng", default_name: "Số liệu năng lượng", tables: &[] },
    GroupDef { code: "bang_dung_chung", app: "Dữ liệu chung", default_name: "Bảng dùng chung", tables: &[] },
    GroupDef {
        code: SYSTEM_GROUP,
        app: "Hệ thống",
        default_name: "Tài khoản, nhật ký, khóa",
        tables: &[
            "users", "sessions", "login_attempts", "departments", "feature_settings", "feature_user_overrides", "app_settings",
            "google_keys", "app_google_keys", "server_settings", "data_databases", "data_groups", "maintenance_history",
            "import_logs", "export_logs", "sheet_sources", "sheet_source_issues", "facility_repair_settings", "ho_so_settings",
            "_sqlx_migrations",
        ],
    },
];

pub fn group(code: &str) -> Option<&'static GroupDef> {
    GROUPS.iter().find(|g| g.code == code)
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
    /// Database holding the group now (phase 2: always "Database chính").
    pub database_name: String,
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
    // chips of the main database: every group that has tables (phase 2: all of them are on the main database)
    let names = crate::server::databases::groups::names(pool).await.map_err(ServerFnError::new)?;
    let main_groups: Vec<String> = GROUPS
        .iter()
        .filter(|g| !g.tables.is_empty())
        .map(|g| if g.code == SYSTEM_GROUP { "Hệ thống".to_string() } else { crate::server::databases::groups::shown_name(g.code, &names) })
        .collect();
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
        groups: Vec::new(),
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

/// Section D: every data group with its name, tables, size and database.
#[server]
pub async fn list_data_groups() -> Result<Vec<DataGroupItem>, ServerFnError> {
    use crate::api::auth::require_root_admin;
    use crate::server::databases::groups;
    use crate::server::db;

    require_root_admin().await?;
    let pool = db::pool();
    let names = groups::names(pool).await.map_err(ServerFnError::new)?;
    let sizes = groups::table_sizes(pool).await.map_err(ServerFnError::new)?;
    Ok(GROUPS
        .iter()
        .map(|g| DataGroupItem {
            code: g.code.to_string(),
            app: g.app.to_string(),
            name: groups::shown_name(g.code, &names),
            default_name: g.default_name.to_string(),
            tables: g.tables.iter().map(|t| t.to_string()).collect(),
            is_system: g.code == SYSTEM_GROUP,
            size_bytes: (!g.tables.is_empty()).then(|| g.tables.iter().map(|t| sizes.get(*t).copied().unwrap_or(0)).sum()),
            database_name: "Database chính".to_string(),
        })
        .collect())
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
