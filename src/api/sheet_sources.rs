//! Server functions (ADMIN only) to manage Google Sheet sources for maintenance data.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

pub const KINDS: [&str; 9] = [
    "equipment",
    "maintenance_log",
    "repair_log",
    "banquet",
    "energy_dien",
    "energy_nuoc_cap",
    "energy_w_cafe",
    "energy_nuoc_thai",
    crate::api::du_lieu_chung::KIND,
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SheetSourceItem {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub sheet_id: String,
    pub sheet_range: String,
    pub header_row: i32,
    pub is_active: bool,
    /// `dd/mm/yyyy HH:MM` (VN time); empty = never checked.
    pub last_check_at: String,
    pub last_check_ok: Option<bool>,
    pub last_check_message: String,
    /// Chu kỳ tự đồng bộ (phút); `None` = tắt.
    pub sync_interval_minutes: Option<i32>,
    /// `dd/mm/yyyy HH:MM` (giờ VN); rỗng = chưa đồng bộ lần nào.
    pub last_sync_at: String,
    pub last_sync_ok: Option<bool>,
    pub last_sync_message: String,
    /// Lần gần nhất do bộ lập lịch tự chạy (không phải bấm tay).
    pub last_sync_auto: bool,
    /// Lần tự đồng bộ kế tiếp (rỗng nếu tắt hoặc nguồn đang tắt).
    pub next_sync_at: String,
    /// Kết quả khớp cột của lượt đồng bộ/kiểm tra gần nhất (TASK-182); `None` = chưa có hoặc không đọc được sheet.
    #[serde(default)]
    pub header_expected: Option<usize>,
    #[serde(default)]
    pub header_matched: Option<usize>,
    #[serde(default)]
    pub missing_required: Vec<String>,
    /// Lượt gần nhất không đọc được sheet (không có báo cáo khớp cột).
    #[serde(default)]
    pub header_unreadable: bool,
    /// Số lượt đồng bộ lỗi liên tiếp (0 = lần gần nhất tốt).
    #[serde(default)]
    pub fail_streak: i32,
    /// Thời điểm lượt lỗi đầu của chuỗi (`dd/mm/yyyy HH:MM`, giờ VN); rỗng nếu không có chuỗi lỗi.
    #[serde(default)]
    pub fail_since: String,
    /// gid của tab (để mở đúng ô trong sheet); `None` = chưa biết.
    #[serde(default)]
    pub sheet_gid: Option<i64>,
    /// Số dòng lỗi/cảnh báo đã lưu (cả hai loại lượt).
    #[serde(default)]
    pub issue_count: i64,
    /// Lỗi / cảnh báo từng dòng của lần đồng bộ gần nhất (không tính lỗi cả nguồn).
    #[serde(default)]
    pub row_errors: i64,
    #[serde(default)]
    pub row_warnings: i64,
}

/// Cột bắt buộc/tuỳ chọn của sheet đối chiếu với hàng tiêu đề đọc được (TASK-182).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HeaderReport {
    pub expected: usize,
    pub matched: usize,
    pub missing_required: Vec<String>,
    pub missing_optional: Vec<String>,
    /// (chữ cột, tiêu đề đọc được)
    pub read: Vec<(String, String)>,
    /// (cột thiếu, chữ cột, tiêu đề) — cột trong sheet trông giống cột thiếu.
    pub near: Vec<(String, String, String)>,
}

/// Một dòng lỗi/cảnh báo đã lưu của lượt gần nhất.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StoredIssue {
    /// "ERROR" | "WARNING"
    pub level: String,
    /// 0 = cả nguồn
    pub row_no: i32,
    pub cell: String,
    pub content: String,
    pub message: String,
    pub code: String,
    pub hint: String,
}

/// Lỗi của một loại lượt (`sync` hoặc `check`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunIssues {
    /// `dd/mm/yyyy HH:MM` giờ VN; rỗng = chưa có lượt nào ghi lỗi.
    pub run_at: String,
    /// Lượt tự động (không phải bấm tay).
    pub auto: bool,
    pub issues: Vec<StoredIssue>,
}

/// Dữ liệu cho "Chi tiết lỗi" của một nguồn (TASK-182).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SourceIssues {
    pub sync: RunIssues,
    pub check: RunIssues,
    pub header: Option<HeaderReport>,
    /// "sync" | "check": lượt đã tạo `header`.
    pub header_run: String,
    pub header_at: String,
    pub fail_streak: i32,
    pub fail_since: String,
    pub sheet_gid: Option<i64>,
    pub sheet_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetSourceInput {
    pub kind: String,
    pub label: String,
    /// Link or bare Sheet ID.
    pub sheet_input: String,
    pub sheet_range: String,
    pub header_row: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetCheckResult {
    pub ok: bool,
    pub message: String,
    pub total_rows: usize,
    /// (column letter, header text)
    pub headers: Vec<(String, String)>,
    pub sample: Vec<Vec<String>>,
}

impl SheetCheckResult {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), total_rows: 0, headers: vec![], sample: vec![] }
    }
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
fn parse_id(s: &str) -> Result<sqlx::types::Uuid, String> {
    sqlx::types::Uuid::parse_str(s.trim()).map_err(|_| "Mã nguồn không hợp lệ".to_string())
}

#[cfg(feature = "ssr")]
fn ok_result(message: String) -> MutationResult {
    MutationResult { ok: true, message, code: String::new() }
}

/// Pure: split fetched rows into column headers (letter, text) and up to 3 sample rows.
#[cfg(feature = "ssr")]
pub fn split_preview(
    rows: &[Vec<String>],
    header_row: i32,
) -> (Vec<(String, String)>, Vec<Vec<String>>) {
    use crate::server::sheets::column_letter;
    let cut = |s: &String| -> String { s.chars().take(80).collect() };
    let is_blank = |r: &Vec<String>| r.iter().all(|c| c.trim().is_empty());
    let (header, rest): (Vec<String>, &[Vec<String>]) = if header_row >= 1 {
        let n = header_row as usize;
        match rows.get(n - 1) {
            Some(h) => (h.clone(), &rows[n..]),
            None => (vec![], &[]),
        }
    } else {
        (vec![], rows)
    };
    let sample: Vec<Vec<String>> = rest
        .iter()
        .filter(|r| !is_blank(r))
        .take(3)
        .map(|r| r.iter().map(cut).collect())
        .collect();
    let width = if header_row >= 1 {
        header.len()
    } else {
        rest.iter().map(|r| r.len()).max().unwrap_or(0)
    };
    let headers = (0..width)
        .map(|i| {
            let text = if header_row >= 1 { header.get(i).map(cut).unwrap_or_default() } else { String::new() };
            (column_letter(i), text)
        })
        .collect();
    (headers, sample)
}

#[server]
pub async fn list_sheet_sources() -> Result<Vec<SheetSourceItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, sheet_sources};

    require_admin().await?;
    let rows = sheet_sources::list(db::pool()).await.map_err(db_error)?;
    let infos = crate::server::sync_schedule::info(db::pool()).await.map_err(db_error)?;
    let mut extras = crate::server::source_issues::summaries(db::pool()).await.map_err(db_error)?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let si = infos.get(&r.id).cloned().unwrap_or_default();
            let ex = extras.remove(&r.id).unwrap_or_default();
            SheetSourceItem {
            id: r.id.to_string(),
            kind: r.kind,
            label: r.label,
            sheet_id: r.sheet_id,
            sheet_range: r.sheet_range,
            header_row: r.header_row,
            is_active: r.is_active,
            last_check_at: r.last_check_at.unwrap_or_default(),
            last_check_ok: r.last_check_ok,
            last_check_message: r.last_check_message.unwrap_or_default(),
            sync_interval_minutes: si.interval,
            last_sync_at: si.last_at,
            last_sync_ok: si.last_ok,
            last_sync_message: si.last_message,
            last_sync_auto: si.last_auto,
            next_sync_at: si.next_at,
            header_expected: ex.header.as_ref().map(|h| h.expected),
            header_matched: ex.header.as_ref().map(|h| h.matched),
            missing_required: ex.header.map(|h| h.missing_required).unwrap_or_default(),
            header_unreadable: ex.unreadable,
            fail_streak: ex.fail_streak,
            fail_since: ex.fail_since,
            sheet_gid: ex.sheet_gid,
            issue_count: ex.issue_count,
            row_errors: ex.row_errors,
            row_warnings: ex.row_warnings,
            }
        })
        .collect())
}

/// Đặt chu kỳ tự đồng bộ cho một nguồn (phút; `None` hoặc 0 = tắt). Từ 5 phút đến 7 ngày.
#[server]
pub async fn set_sheet_source_interval(id: String, minutes: Option<i32>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::db;
    use crate::server::sync_schedule;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sync_schedule::set_interval(db::pool(), me.id, id, minutes).await {
        Ok(()) => Ok(ok_result(match sync_schedule::validate_interval(minutes) {
            Ok(m) => format!("Đã đặt chu kỳ tự đồng bộ: {}", sync_schedule::describe(m)),
            Err(_) => "Đã lưu".to_string(),
        })),
        Err(m) => Ok(MutationResult::failure(m)),
    }
}

#[server]
pub async fn create_sheet_source(input: SheetSourceInput) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match sheet_sources::create(db::pool(), me.id, &input).await {
        Ok(id) => Ok(MutationResult { ok: true, message: "Đã thêm nguồn Google Sheet".to_string(), code: id.to_string() }),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn update_sheet_source(id: String, input: SheetSourceInput) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sheet_sources::update(db::pool(), me.id, id, &input).await {
        Ok(()) => Ok(ok_result("Đã lưu nguồn Google Sheet".to_string())),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn set_sheet_source_active(id: String, active: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sheet_sources::set_active(db::pool(), me.id, id, active).await {
        Ok(label) => Ok(ok_result(if active { format!("Đã bật nguồn {label}") } else { format!("Đã tắt nguồn {label}") })),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn delete_sheet_source(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    // Nguồn Dữ liệu chung: mục của nguồn chuyển sang "Ngừng" trước khi mất khai báo
    if sheet_sources::get(db::pool(), id).await.map_err(db_error)?.is_some_and(|s| s.kind == crate::api::du_lieu_chung::KIND) {
        use crate::server::sheet_sync::db::SyncError;
        match crate::server::du_lieu_chung::dong_bo::nguon_sap_go(db::pool(), me.id, id).await {
            Ok(()) => {}
            Err(SyncError::Db(e)) => return Err(db_error(e)),
            Err(e) => return Ok(MutationResult::failure(e.to_string())),
        }
    }
    match sheet_sources::delete(db::pool(), me.id, id).await {
        Ok(label) => Ok(ok_result(format!("Đã xóa nguồn {label}"))),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Check the connection of a saved source (`id`) or of the data being typed (`input`).
/// Only a saved source gets its `last_check_*` updated.
#[server]
pub async fn test_sheet_source(
    id: Option<String>,
    input: Option<SheetSourceInput>,
) -> Result<SheetCheckResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, clean_input};
    use crate::server::sheets::{self, GoogleApp, SheetError};
    use crate::server::db;

    if require_admin().await.is_err() {
        return Ok(SheetCheckResult::failure(DENIED));
    }
    let pool = db::pool();
    let (saved_id, saved_kind, sheet_id, range, header_row, app) = if let Some(id) = id.as_deref().filter(|s| !s.trim().is_empty()) {
        let uid = match parse_id(id) {
            Ok(v) => v,
            Err(m) => return Ok(SheetCheckResult::failure(m)),
        };
        match sheet_sources::get(pool, uid).await.map_err(db_error)? {
            Some(r) => (Some(uid), r.kind.clone(), r.sheet_id, r.sheet_range, r.header_row, GoogleApp::from_source_kind(&r.kind)),
            None => return Ok(SheetCheckResult::failure("Không tìm thấy nguồn")),
        }
    } else if let Some(input) = input {
        match clean_input(&input) {
            Ok(c) => (None, String::new(), c.sheet_id, c.sheet_range, c.header_row, GoogleApp::from_source_kind(&c.kind)),
            Err(m) => return Ok(SheetCheckResult::failure(m)),
        }
    } else {
        return Ok(SheetCheckResult::failure("Thiếu nguồn cần kiểm tra"));
    };

    // Kiểm tra chỉ cần đọc thử vài dòng đầu, không tải cả sheet lớn.
    let probe = sheets::preview_range(&range, header_row.max(0) as usize + 60);
    let limited = probe != range;
    // TASK-182: what the check found, stored for "Chi tiết lỗi" (only for a saved source).
    let mut report = crate::server::source_issues::RunReport::default();
    let result = match sheets::fetch_values(app, &sheet_id, &probe).await {
        Ok(rows) if rows.iter().all(|r| r.iter().all(|c| c.trim().is_empty())) => {
            let m = sheets::user_message(&SheetError::Empty, &sheet_id, &range, None);
            report = crate::server::source_issues::RunReport::refusal(&m, crate::server::import::report::IssueCode::Unreadable, None);
            SheetCheckResult::failure(m)
        }
        Ok(rows) => {
            use crate::server::import::report::IssueCode;
            let khai_bao = match saved_id.filter(|_| saved_kind == crate::api::du_lieu_chung::KIND) {
                Some(id) => crate::server::du_lieu_chung::dong_bo::khai_bao(pool, id).await.map_err(db_error)?,
                None => None,
            };
            let found = match crate::server::sheet_sync::parse::Kind::parse(&saved_kind) {
                Some(kind) => Some(crate::server::sheet_sync::parse::classify_refusal(kind, &rows, header_row)),
                None if khai_bao.is_some() => khai_bao.map(|(ds, ghep)| {
                    let tieu_de: Vec<String> = rows.get(header_row.max(1) as usize - 1).map(|r| r.iter().map(|h| crate::server::import::text::clean(h)).collect()).unwrap_or_default();
                    (IssueCode::MissingColumn, Some(crate::server::du_lieu_chung::doc_sheet::bao_cao(&ds.cot(), &ghep, &tieu_de)))
                }),
                None => crate::nang_luong::cot::theo_kind(&saved_kind)
                    .map(|f| (IssueCode::MissingColumn, crate::server::sheet_sync::parse::bao_cao_cot(&f.cot_sheet(), &rows, header_row))),
            };
            if let Some((code, header)) = found {
                if let Some(h) = &header {
                    if code == IssueCode::WrongSheet || !h.missing_required.is_empty() {
                        let what = if code == IssueCode::WrongSheet {
                            "Sheet này giống loại sheet khác, không phải loại của nguồn."
                        } else {
                            "Không tìm thấy cột bắt buộc."
                        };
                        report.issues.push(crate::api::import::IssueDto {
                            severity: "ERROR".into(),
                            message: if h.missing_required.is_empty() { what.to_string() } else { format!("{what} Thiếu: {}.", h.missing_required.join(", ")) },
                            code: code.as_str().into(),
                            hint: crate::server::sheet_sync::hints::hint(code).into(),
                            ..Default::default()
                        });
                    }
                }
                report.header = header;
            }
            let (headers, sample) = split_preview(&rows, header_row);
            SheetCheckResult {
                ok: true,
                message: if limited {
                    format!("Kết nối được, đọc thử {} dòng đầu", rows.len())
                } else {
                    format!("Kết nối được, đọc {} dòng", rows.len())
                },
                total_rows: rows.len(),
                headers,
                sample,
            }
        }
        Err(e) => {
            let m = sheets::user_message(&e, &sheet_id, &range, sheets::service_account_email(app).as_deref());
            report = crate::server::source_issues::RunReport::refusal(&m, crate::server::source_issues::unreadable_code(&m), None);
            SheetCheckResult::failure(m)
        }
    };
    if let Some(uid) = saved_id {
        sheet_sources::record_check(pool, uid, result.ok, &result.message).await.map_err(db_error)?;
        crate::server::source_issues::save_quiet(
            pool, uid, &saved_kind, crate::server::source_issues::RunKind::Check, false, None, &report,
        )
        .await;
        if result.ok {
            if let Ok(Some(src)) = sheet_sources::get(pool, uid).await {
                crate::server::source_issues::ensure_gid(pool, &src, true).await;
            }
        }
    }
    Ok(result)
}

/// Chi tiết lỗi của một nguồn: lỗi lượt đồng bộ và lượt kiểm tra gần nhất, khớp cột (TASK-182).
#[server]
pub async fn sheet_source_issues(id: String) -> Result<SourceIssues, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, source_issues};

    require_admin().await?;
    let uid = parse_id(&id).map_err(ServerFnError::new)?;
    source_issues::detail(db::pool(), uid).await.map_err(db_error)
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    fn rows() -> Vec<Vec<String>> {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        vec![
            r(&["ID THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ"]),
            r(&["A1", "Máy 1", "P1"]),
            r(&["", "", ""]),
            r(&["A2", "Máy 2"]),
            r(&["A3", "Máy 3", "P3"]),
            r(&["A4", "Máy 4", "P4"]),
        ]
    }

    #[test]
    fn preview_with_header() {
        let (h, s) = split_preview(&rows(), 1);
        assert_eq!(h[0], ("A".to_string(), "ID THIẾT BỊ".to_string()));
        assert_eq!(h.len(), 3);
        assert_eq!(s.len(), 3);
        assert_eq!(s[1][0], "A2");
    }

    #[test]
    fn preview_without_header() {
        let (h, s) = split_preview(&rows(), 0);
        assert_eq!(h[2], ("C".to_string(), String::new()));
        assert_eq!(s[0][0], "ID THIẾT BỊ");
    }

    #[test]
    fn preview_header_beyond_data() {
        let (h, s) = split_preview(&rows(), 40);
        assert!(h.is_empty() && s.is_empty());
    }
}
