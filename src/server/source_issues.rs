//! TASK-182: remember the problems of the latest sync / connection check of each Google Sheet source
//! (table `sheet_source_issues`, migration 0026) so "Chi tiết lỗi" can show them after the dialog is closed.
//! Only the latest run of each kind is kept (at most 200 rows). Writing never breaks a sync: errors are logged.

use std::collections::HashMap;

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::import::IssueDto;
use crate::api::sheet_sources::{HeaderReport, RunIssues, SourceIssues, StoredIssue};
use crate::api::sheet_sync::SyncPreview;
use crate::server::import::report::IssueCode;
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::db::SyncError;
use crate::server::sheet_sync::hints;
use crate::server::sheet_sync::parse::{classify_refusal, header_report_of, Kind};
use crate::server::sync_lock::{self, SyncTarget};

/// Rows kept per run, cell content length, message length.
pub const MAX_ROWS: usize = 200;
/// `row_no` of the marker row stored when more than `MAX_ROWS` row problems were found (RV-3-01). Not a problem itself:
/// every count and list filters `row_no > 0`.
pub const CUT_MARK_ROW: i32 = -1;
pub const MAX_CONTENT: usize = 200;
pub const MAX_MESSAGE: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Sync,
    Check,
}

impl RunKind {
    fn as_str(self) -> &'static str {
        match self {
            RunKind::Sync => "sync",
            RunKind::Check => "check",
        }
    }
}

/// Did the 200-item cut of the preview hide any ERROR/WARNING? Items are sorted errors, warnings, then INFO, so while some
/// INFO is still inside the kept 200, everything cut was INFO (RV-1-01 TASK-217). Only when the kept items are all
/// ERROR/WARNING can the cut part hold more of them (a sheet with exactly 200 of them plus INFO is counted as cut: rare, harmless).
fn cut_hides_problems(p: &SyncPreview) -> bool {
    p.issues_truncated && !p.issues.iter().any(|i| i.severity == "INFO")
}

/// What one run found: header match (if a header row was readable) and the problem list.
#[derive(Clone, Debug, Default)]
pub struct RunReport {
    pub header: Option<HeaderReport>,
    pub issues: Vec<IssueDto>,
    /// The run found more row problems than it carries (the preview already keeps only 200): `save` adds the cut marker.
    pub truncated: bool,
}

impl RunReport {
    /// A refused run (nothing readable or wrong sheet): one whole-source problem.
    pub fn refusal(message: &str, code: IssueCode, header: Option<HeaderReport>) -> Self {
        Self { header, issues: vec![whole_source(message, code)], truncated: false }
    }

    /// From a finished (or previewed) run: its row problems, plus a whole-source line when the run was refused.
    pub fn from_preview(p: &SyncPreview, header: Option<HeaderReport>) -> Self {
        let mut issues: Vec<IssueDto> = Vec::new();
        if !p.ok && !p.message.trim().is_empty() {
            issues.push(whole_source(&p.message, IssueCode::Other));
        }
        issues.extend(p.issues.iter().filter(|i| i.severity != "INFO").cloned());
        Self { header, issues, truncated: cut_hides_problems(p) }
    }
}

fn whole_source(message: &str, code: IssueCode) -> IssueDto {
    IssueDto {
        line: 0,
        severity: "ERROR".to_string(),
        message: message.to_string(),
        code: code.as_str().to_string(),
        hint: hints::hint(code).to_string(),
        ..Default::default()
    }
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Sync lock target of a source kind (`None` for kinds that never sync).
pub fn target_of(kind: &str) -> Option<SyncTarget> {
    match kind {
        "equipment" => Some(SyncTarget::Equipment),
        "maintenance_log" => Some(SyncTarget::MaintenanceLog),
        "repair_log" => Some(SyncTarget::RepairLog),
        "banquet" => Some(SyncTarget::Banquet),
        crate::api::du_lieu_chung::KIND => Some(SyncTarget::DuLieuChung),
        k if crate::nang_luong::cot::la_nang_luong(k) => Some(SyncTarget::NangLuong),
        _ => None,
    }
}

/// JSON stored in `sheet_sources.header_match`, or `None` = this run read the sheet but has no header report.
/// A header report is stored as is; the `unreadable` marker only when the sheet really could not be read;
/// a run that has no header report (Banquet, no header row) must not overwrite an earlier report (RV-1-02),
/// but it does clear a stale `unreadable` marker (QA-2-01): see the CASE in `save`.
fn header_json(run: RunKind, report: &RunReport) -> Option<serde_json::Value> {
    let mut v = match &report.header {
        Some(h) => serde_json::to_value(h).unwrap_or_else(|_| serde_json::json!({})),
        None if report.issues.iter().any(|i| i.code == IssueCode::Unreadable.as_str() || i.code == IssueCode::KeyError.as_str()) => serde_json::json!({ "unreadable": true }),
        None => return None,
    };
    v["run_kind"] = serde_json::json!(run.as_str());
    v["at"] = serde_json::json!(chrono::Utc::now().to_rfc3339());
    Some(v)
}

/// Replace the stored problems of `run` for the source and update header match / failure streak.
/// `streak`: `Some(ok)` = this run counts for the consecutive-failure streak (auto run or committed manual run);
/// `None` = it does not (previews, checks). Sync runs take the shared sync lock first and are skipped (`Ok(false)`)
/// when another run of the same data kind holds it, so two runs never write over each other.
pub async fn save(
    pool: &PgPool,
    source_id: Uuid,
    source_kind: &str,
    run: RunKind,
    auto: bool,
    streak: Option<bool>,
    report: &RunReport,
) -> Result<bool, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if run == RunKind::Sync {
        if let Some(target) = target_of(source_kind) {
            if !sync_lock::try_xact(&mut tx, target).await? {
                return Ok(false);
            }
        }
    }
    let mut levels = Vec::new();
    let mut rows = Vec::new();
    let mut cells: Vec<Option<String>> = Vec::new();
    let mut contents: Vec<Option<String>> = Vec::new();
    let mut messages = Vec::new();
    let mut codes = Vec::new();
    let mut row_problems = 0usize;
    let mut truncated = report.truncated;
    for i in report.issues.iter().filter(|i| i.severity == "ERROR" || i.severity == "WARNING") {
        // Whole-source lines (line 0) always stay; at most MAX_ROWS row problems, and a marker when there were more
        if i.line > 0 {
            if row_problems >= MAX_ROWS {
                truncated = true;
                continue;
            }
            row_problems += 1;
        }
        levels.push(i.severity.clone());
        rows.push(i.line.min(i32::MAX as usize) as i32);
        cells.push((!i.cell.is_empty()).then(|| cut(&i.cell, 20)));
        contents.push((!i.content.is_empty()).then(|| cut(&i.content, MAX_CONTENT)));
        messages.push(cut(&i.message, MAX_MESSAGE));
        codes.push(if i.code.is_empty() { "other".to_string() } else { cut(&i.code, 40) });
    }
    if truncated {
        levels.push("WARNING".to_string());
        rows.push(CUT_MARK_ROW);
        cells.push(None);
        contents.push(None);
        messages.push("Còn lỗi khác chưa lưu".to_string());
        codes.push("other".to_string());
    }
    // The UPDATE also tells us the source still exists (the FK would reject the insert otherwise).
    let streak_ok = streak.unwrap_or(true);
    let touch_streak = streak.is_some();
    let updated = sqlx::query(
        "UPDATE sheet_sources SET header_match = CASE WHEN $2::jsonb IS NOT NULL THEN $2::jsonb \
                WHEN header_match ->> 'unreadable' = 'true' THEN NULL ELSE header_match END, \
                fail_since = CASE WHEN NOT $3 THEN fail_since WHEN $4 THEN NULL WHEN fail_streak = 0 THEN now() ELSE fail_since END, \
                fail_streak = CASE WHEN NOT $3 THEN fail_streak WHEN $4 THEN 0 ELSE fail_streak + 1 END \
         WHERE id = $1",
    )
    .bind(source_id)
    .bind(header_json(run, report))
    .bind(touch_streak && run == RunKind::Sync)
    .bind(streak_ok)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(false);
    }
    sqlx::query("DELETE FROM sheet_source_issues WHERE source_id = $1 AND run_kind = $2")
        .bind(source_id)
        .bind(run.as_str())
        .execute(&mut *tx)
        .await?;
    if !levels.is_empty() {
        sqlx::query(
            "INSERT INTO sheet_source_issues (source_id, run_kind, run_auto, level, row_no, cell, content, message, code) \
             SELECT $1, $2, $3, t.level, t.row_no, t.cell, t.content, t.message, t.code \
             FROM UNNEST($4::text[], $5::int[], $6::text[], $7::text[], $8::text[], $9::text[]) \
                  AS t(level, row_no, cell, content, message, code)",
        )
        .bind(source_id)
        .bind(run.as_str())
        .bind(auto)
        .bind(levels)
        .bind(rows)
        .bind(cells)
        .bind(contents)
        .bind(messages)
        .bind(codes)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(true)
}

/// Like `save`, but a failure to write is only logged (it must never fail the sync itself).
pub async fn save_quiet(
    pool: &PgPool,
    source_id: Uuid,
    source_kind: &str,
    run: RunKind,
    auto: bool,
    streak: Option<bool>,
    report: &RunReport,
) {
    if let Err(e) = save(pool, source_id, source_kind, run, auto, streak, report).await {
        tracing::warn!("không lưu được lỗi đồng bộ của nguồn: {e}");
    }
}

/// Store the outcome of a sync run (preview, manual commit or scheduled). `rows` = what was read from the sheet,
/// used to compute the header match even when the run was refused. `Busy` and database errors store nothing.
pub async fn record_outcome(
    pool: &PgPool,
    src: &SheetSourceRow,
    auto: bool,
    commit: bool,
    result: &Result<SyncPreview, SyncError>,
    rows: &[Vec<String>],
) {
    let kind = Kind::parse(&src.kind);
    let (report, ok) = match result {
        Ok(p) => {
            let header = kind.and_then(|k| header_report_of(k, rows, src.header_row));
            (RunReport::from_preview(p, header), p.ok)
        }
        Err(SyncError::Blocked(m)) => {
            let (code, header) = match kind {
                Some(k) => classify_refusal(k, rows, src.header_row),
                None => (IssueCode::Other, None),
            };
            (RunReport::refusal(m, code, header), false)
        }
        Err(SyncError::Busy) | Err(SyncError::Db(_)) => return,
    };
    save_quiet(pool, src.id, &src.kind, RunKind::Sync, auto, commit.then_some(ok), &report).await;
}

/// Code of a refusal where the sheet could not be read: `KeyError` when the cause is the app's Google key
/// (the message is the `SheetError::BadKey` text), else `Unreadable`.
pub fn unreadable_code(message: &str) -> IssueCode {
    if message == crate::server::sheets::BAD_KEY_MESSAGE { IssueCode::KeyError } else { IssueCode::Unreadable }
}

/// The sheet could not be read at all (permission, wrong ID, empty): one whole-source problem, no header.
pub async fn record_unreadable(pool: &PgPool, src: &SheetSourceRow, auto: bool, commit: bool, message: &str) {
    let report = RunReport::refusal(message, unreadable_code(message), None);
    save_quiet(pool, src.id, &src.kind, RunKind::Sync, auto, commit.then_some(false), &report).await;
}

/// Last time we asked Google for each source's gid (in this process): sync runs retry at most every few hours.
fn gid_tried() -> &'static std::sync::Mutex<HashMap<Uuid, std::time::Instant>> {
    static TRIED: std::sync::OnceLock<std::sync::Mutex<HashMap<Uuid, std::time::Instant>>> = std::sync::OnceLock::new();
    TRIED.get_or_init(Default::default)
}

const GID_RETRY: std::time::Duration = std::time::Duration::from_secs(6 * 3600);

/// Remember the tab gid of a source the first time we can read it (for "Mở ô" links). Failures are ignored.
/// `force` (the admin's own "Kiểm tra") always asks; sync runs ask at most once per `GID_RETRY` per source,
/// so a gid that cannot be found (named range, odd tab name) does not cost a Google call on every run (RV-1-03).
pub async fn ensure_gid(pool: &PgPool, src: &SheetSourceRow, force: bool) {
    let have: Result<Option<Option<i64>>, _> =
        sqlx::query_scalar("SELECT sheet_gid FROM sheet_sources WHERE id = $1").bind(src.id).fetch_optional(pool).await;
    if !matches!(have, Ok(Some(None))) {
        return;
    }
    if !force {
        let mut tried = gid_tried().lock().unwrap_or_else(|e| e.into_inner());
        let now = std::time::Instant::now();
        if tried.get(&src.id).is_some_and(|t| now.duration_since(*t) < GID_RETRY) {
            return;
        }
        tried.insert(src.id, now);
    }
    match crate::server::sheets::tab_gid(crate::server::sheets::GoogleApp::from_source_kind(&src.kind), &src.sheet_id, &src.sheet_range).await {
        Ok(Some(gid)) => {
            if let Err(e) = sqlx::query("UPDATE sheet_sources SET sheet_gid = $2 WHERE id = $1 AND sheet_gid IS NULL")
                .bind(src.id)
                .bind(gid)
                .execute(pool)
                .await
            {
                tracing::warn!("không lưu được gid của sheet: {e}");
            }
        }
        Ok(None) => {}
        Err(e) => tracing::info!("không lấy được gid của sheet: {e:?}"),
    }
}

/// Per-source summary for the sources list.
#[derive(Clone, Debug, Default)]
pub struct Extras {
    pub header: Option<HeaderReport>,
    /// The latest run could not read the sheet at all (no header report).
    pub unreadable: bool,
    pub fail_streak: i32,
    pub fail_since: String,
    pub sheet_gid: Option<i64>,
    pub issue_count: i64,
    /// Row-level problems of the latest sync run (row_no > 0): errors / warnings.
    pub row_errors: i64,
    pub row_warnings: i64,
}

pub async fn summaries(pool: &PgPool) -> Result<HashMap<Uuid, Extras>, sqlx::Error> {
    type Row = (Uuid, Option<serde_json::Value>, i32, String, Option<i64>, i64, i64, i64);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT s.id, s.header_match, s.fail_streak, \
                COALESCE(to_char(s.fail_since AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                s.sheet_gid, COALESCE(c.n, 0), COALESCE(c.errs, 0), COALESCE(c.warns, 0) \
         FROM sheet_sources s \
         LEFT JOIN (SELECT source_id, count(*) AS n, \
                           count(*) FILTER (WHERE run_kind = 'sync' AND row_no > 0 AND level = 'ERROR') AS errs, \
                           count(*) FILTER (WHERE run_kind = 'sync' AND row_no > 0 AND level = 'WARNING') AS warns \
                    FROM sheet_source_issues GROUP BY source_id) c ON c.source_id = s.id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, hm, fail_streak, fail_since, sheet_gid, issue_count, row_errors, row_warnings)| {
            let unreadable = hm.as_ref().and_then(|v| v.get("unreadable")).and_then(|v| v.as_bool()).unwrap_or(false);
            let header = hm.and_then(|v| serde_json::from_value::<HeaderReport>(v).ok());
            (id, Extras { header, unreadable, fail_streak, fail_since, sheet_gid, issue_count, row_errors, row_warnings })
        })
        .collect())
}

async fn run_issues(pool: &PgPool, id: Uuid, run: RunKind) -> Result<RunIssues, sqlx::Error> {
    type Row = (String, i32, Option<String>, Option<String>, String, String, bool, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT level, row_no, cell, content, message, code, run_auto, \
                to_char(run_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') \
         FROM sheet_source_issues WHERE source_id = $1 AND run_kind = $2 \
         ORDER BY (row_no = 0 AND level = 'ERROR') DESC, (level = 'ERROR') DESC, row_no, id",
    )
    .bind(id)
    .bind(run.as_str())
    .fetch_all(pool)
    .await?;
    let (auto, run_at) = rows.first().map(|r| (r.6, r.7.clone())).unwrap_or_default();
    let issues = rows
        .into_iter()
        .map(|(level, row_no, cell, content, message, code, _, _)| StoredIssue {
            level,
            row_no,
            cell: cell.unwrap_or_default(),
            content: content.unwrap_or_default(),
            hint: hints::hint(IssueCode::from_str(&code)).to_string(),
            message,
            code,
        })
        .collect();
    Ok(RunIssues { run_at, auto, issues })
}

/// Everything "Chi tiết lỗi" shows for one source.
pub async fn detail(pool: &PgPool, id: Uuid) -> Result<SourceIssues, sqlx::Error> {
    let sync = run_issues(pool, id, RunKind::Sync).await?;
    let check = run_issues(pool, id, RunKind::Check).await?;
    type Row = (Option<serde_json::Value>, i32, String, Option<i64>, String);
    let row: Option<Row> = sqlx::query_as(
        "SELECT header_match, fail_streak, \
                COALESCE(to_char(fail_since AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), ''), \
                sheet_gid, sheet_id \
         FROM sheet_sources WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((hm, fail_streak, fail_since, sheet_gid, sheet_id)) = row else {
        return Ok(SourceIssues::default());
    };
    let (header_run, header_at) = hm
        .as_ref()
        .map(|v| {
            let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string();
            (s("run_kind"), s("at"))
        })
        .unwrap_or_default();
    let header = hm.and_then(|v| serde_json::from_value::<HeaderReport>(v).ok());
    Ok(SourceIssues { sync, check, header, header_run, header_at, fail_streak, fail_since, sheet_gid, sheet_id })
}

#[cfg(test)]
mod cut_tests {
    use super::*;

    fn issue(sev: &str) -> IssueDto {
        IssueDto { line: 2, severity: sev.to_string(), message: "m".into(), ..Default::default() }
    }

    fn preview(sevs: &[&str], truncated: bool) -> SyncPreview {
        SyncPreview { ok: true, issues: sevs.iter().map(|s| issue(s)).collect(), issues_truncated: truncated, ..Default::default() }
    }

    #[test]
    fn cut_marker_counts_only_errors_and_warnings() {
        // few problems + many INFO: INFO still inside the kept items => nothing real was cut (RV-1-01 TASK-217)
        let mut few = vec!["ERROR"; 50];
        few.extend(vec!["INFO"; 150]);
        assert!(!RunReport::from_preview(&preview(&few, true), None).truncated);
        // the kept items are all errors/warnings and the preview was cut => more problems may be hidden
        assert!(RunReport::from_preview(&preview(&vec!["ERROR"; 200], true), None).truncated);
        assert!(RunReport::from_preview(&preview(&vec!["WARNING"; 200], true), None).truncated);
        // not cut at all
        assert!(!RunReport::from_preview(&preview(&["ERROR", "INFO"], false), None).truncated);
        assert!(!RunReport::from_preview(&preview(&vec!["ERROR"; 200], false), None).truncated);
    }
}
