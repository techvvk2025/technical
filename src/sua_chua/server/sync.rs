//! Đồng bộ Sửa chữa với Google (chạy nền trong bộ lập lịch, hoặc khi Admin bấm "Đồng bộ app" / "Đồng bộ sheet"):
//! 1. tải ảnh đang chờ lên Drive (thư mục `năm-tháng / mã thiết bị`),
//! 2. đọc Sheet: nhập dòng mới do người khác nhập (Google Form...), có cột MÃ YÊU CẦU thì ghi mã vào dòng đó,
//! 3. ghi các yêu cầu có thay đổi (`sheet_dirty`) lên Sheet: cập nhật dòng đã có hoặc thêm dòng mới.
//!
//! Nhận dòng của phiếu: theo cột MÃ YÊU CẦU nếu Sheet có, không có thì theo nội dung (`sheet_map::match_rows`, người dùng
//! chọn 1c 22/12/2026). App không thêm cột vào Sheet.
//!
//! Hai chiều tách được (người dùng chọn 2a, 21/12/2026): "Đồng bộ app" = Sheet → app (bước 2, kèm ghi mã yêu cầu vào
//! dòng vừa nhập để lần sau không nhập lại); "Đồng bộ sheet" = app → Sheet (bước 1 và 3). Bộ lập lịch chạy cả hai.
//! "Kiểm tra dữ liệu" (`kiem_tra`) chỉ đọc Sheet để đếm dòng mới, không ghi gì.
//!
//! Database là nơi lưu chính; Sheet là bản ghi ra. Chỉ yêu cầu có thay đổi mới bị ghi đè, và chỉ các cột đã nhận theo tiêu đề.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::types::Uuid;
use sqlx::{FromRow, PgPool};

use super::google::{GErr, Google};
use super::{repo, store};
use crate::sua_chua::logic;
use crate::sua_chua::sheet_map::{self, Field, ImportRow, SheetRow};

/// Thời gian chờ thử lại sau một lần lỗi.
const RETRY_AFTER_FAILURE: Duration = Duration::from_secs(120);
const MAX_ROWS_PER_RUN: i64 = 200;
const MAX_PHOTOS_PER_RUN: i64 = 20;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Report {
    pub photos: usize,
    pub imported: usize,
    pub updated: usize,
    pub appended: usize,
    /// Còn việc chưa làm hết (quá giới hạn mỗi lần): bộ lập lịch quay lại sớm
    pub more: bool,
}

impl Report {
    pub fn summary(&self) -> String {
        format!(
            "{} dòng ghi/cập nhật, {} dòng mới nhập từ Sheet, {} ảnh tải lên Drive",
            self.updated + self.appended,
            self.imported,
            self.photos,
        )
    }
}

pub fn drive_link(id: &str) -> String {
    format!("https://drive.google.com/file/d/{id}/view")
}

// ------------------------------------------------------------------ dựng dòng Sheet từ database

#[derive(FromRow)]
struct Raw {
    id: Uuid,
    updated_at: DateTime<Utc>,
    code: String,
    ts: String,
    department_name: String,
    requester_name: String,
    category: String,
    target_name: String,
    equipment_code: String,
    area: String,
    location_detail: String,
    description: String,
    quantity: i32,
    unit: String,
    priority: String,
    status: String,
    confirm_status: Option<String>,
    confirm_note: Option<String>,
    confirmer: Option<String>,
    confirmed_by: Option<Uuid>,
    confirmed_at: Option<String>,
    started: Option<String>,
    ended: Option<String>,
    reason: Option<String>,
    eta: Option<String>,
    follow: Option<String>,
    vendor_reply: Option<String>,
    vendor_date: Option<String>,
}

const TZ: &str = "'Asia/Ho_Chi_Minh'";

async fn load_rows(main: &PgPool, ids: &[Uuid]) -> Result<Vec<(Uuid, DateTime<Utc>, SheetRow)>, sqlx::Error> {
    // Phần 2: phiếu ở database của nhóm; thiết bị qua bản sao; tên người xác nhận ở database chính (C6 a)
    let pool = &repo::data(main);
    let mut raws: Vec<Raw> = sqlx::query_as(&format!(
        "SELECT r.id, r.updated_at, r.code, to_char(r.reported_at AT TIME ZONE {TZ}, 'DD/MM/YYYY HH24:MI:SS') AS ts, r.department_name, r.requester_name, \
                COALESCE(c.name, '') AS category, r.target_name, COALESCE(e.code, '') AS equipment_code, r.area, r.location_detail, r.description, \
                r.quantity, r.unit, r.priority, r.status, r.confirm_status, r.confirm_note, NULL::text AS confirmer, r.confirmed_by, \
                to_char(r.confirmed_at AT TIME ZONE {TZ}, 'DD/MM/YYYY HH24:MI') AS confirmed_at, \
                to_char(r.claimed_at AT TIME ZONE {TZ}, 'DD/MM/YYYY HH24:MI') AS started, to_char(r.done_at AT TIME ZONE {TZ}, 'DD/MM/YYYY HH24:MI') AS ended, \
                r.reason, to_char(r.parts_eta, 'DD/MM/YYYY') AS eta, CASE WHEN r.status = 'MONITORING' THEN to_char(r.follow_until, 'DD/MM/YYYY') END AS follow, \
                r.vendor_reply, to_char(r.vendor_date, 'DD/MM/YYYY') AS vendor_date \
         FROM facility_repairs r LEFT JOIN repair_categories c ON c.id = r.category_id LEFT JOIN equipment_lookup e ON e.id = r.equipment_id \
         WHERE r.id = ANY($1) ORDER BY r.reported_at, r.id"
    ))
    .bind(ids)
    .fetch_all(pool)
    .await?;
    let who: Vec<Uuid> = raws.iter().filter_map(|r| r.confirmed_by).collect();
    let names = crate::server::databases::lookup::user_names(main, &who).await?;
    for r in raws.iter_mut() {
        r.confirmer = crate::server::databases::lookup::user_label(&names, r.confirmed_by);
    }
    let parts: Vec<(Uuid, String, i32, bool)> = sqlx::query_as("SELECT repair_id, name, quantity, have FROM facility_repair_parts WHERE repair_id = ANY($1) ORDER BY created_at, id").bind(ids).fetch_all(pool).await?;
    let photos: Vec<(Uuid, String, String)> =
        sqlx::query_as("SELECT repair_id, stage, drive_file_id FROM facility_repair_photos WHERE repair_id = ANY($1) AND drive_file_id IS NOT NULL ORDER BY created_at, id").bind(ids).fetch_all(pool).await?;

    Ok(raws
        .into_iter()
        .map(|r| {
            let my_parts: Vec<String> = parts.iter().filter(|(id, _, _, _)| *id == r.id).map(|(_, n, q, have)| format!("{n} x{q}{}", if *have { " (đã có)" } else { "" })).collect();
            let links = |stage: &str| photos.iter().filter(|(id, s, _)| *id == r.id && s == stage).map(|(_, _, f)| drive_link(f)).collect::<Vec<_>>().join("\n");
            let confirm = match (r.status.as_str(), r.confirm_status.as_deref()) {
                ("REJECTED", _) => format!("Từ chối: {}", r.confirm_note.clone().unwrap_or_default()),
                (_, Some("ACCEPTED")) => format!("Đã xác nhận - {} - {}", r.confirmer.clone().unwrap_or_default(), r.confirmed_at.clone().unwrap_or_default()),
                (_, Some("NEED_INFO")) => format!("Cần bổ sung: {}", r.confirm_note.clone().unwrap_or_default()),
                _ => String::new(),
            };
            let mut reply: Vec<String> = Vec::new();
            if !my_parts.is_empty() {
                reply.push(format!("Cần mua: {}", my_parts.join("; ")));
                if let Some(eta) = &r.eta {
                    reply.push(format!("Dự kiến có: {eta}"));
                }
            }
            // Phản hồi và ngày hẹn của nhà thầu ghi chung vào cột này (không thêm cột ở Sheet, người dùng chốt 22/12/2026)
            if let Some(v) = &r.vendor_reply {
                reply.push(format!("Nhà thầu: {v}"));
                if let Some(d) = &r.vendor_date {
                    reply.push(format!("Ngày nhà thầu hẹn: {d}"));
                }
            }
            if let Some(f) = &r.follow {
                reply.push(format!("Theo dõi đến: {f}"));
            }
            if matches!(r.status.as_str(), "DONE" | "WAITING_PARTS" | "WAITING_VENDOR" | "PROPOSE_SCRAP" | "SCRAPPED" | "MONITORING") {
                if let Some(x) = r.reason.as_deref().filter(|x| !x.trim().is_empty()) {
                    reply.push(format!("Ghi chú: {x}"));
                }
            }
            let not_done = if matches!(r.status.as_str(), "NOT_DONE" | "PROPOSE_SCRAP" | "SCRAPPED") { r.reason.clone().unwrap_or_default() } else { String::new() };
            let row = SheetRow {
                code: r.code.clone(),
                timestamp: r.ts.clone(),
                department: r.department_name.clone(),
                requester: r.requester_name.clone(),
                category: r.category.clone(),
                target: r.target_name.clone(),
                equipment_code: r.equipment_code.clone(),
                area: r.area.clone(),
                location_detail: r.location_detail.clone(),
                description: r.description.clone(),
                quantity_text: format!("{} {}", r.quantity, r.unit),
                priority: logic::priority_label(&r.priority).to_string(),
                request_photos: links("REQUEST"),
                confirm,
                start_date: r.started.clone().unwrap_or_default(),
                end_date: if logic::is_closed(&r.status) { r.ended.clone().unwrap_or_default() } else { String::new() },
                result: logic::result_label(&r.status, r.confirm_status.as_deref()).to_string(),
                result_photos: links("RESULT"),
                tech_reply: reply.join("\n"),
                not_done_reason: not_done,
                status: logic::status_label(&r.status, r.confirm_status.as_deref()).to_string(),
            };
            (r.id, r.updated_at, row)
        })
        .collect())
}

// ------------------------------------------------------------------ ảnh lên Drive

static FOLDER_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn ensure_folder(g: &Google, parent: &str, name: &str) -> Result<String, GErr> {
    let _guard = FOLDER_LOCK.lock().await;
    if let Some(id) = g.find_folder(parent, name).await? {
        return Ok(id);
    }
    g.create_folder(parent, name).await
}

/// Tải một ảnh lên `thư mục gốc / yyyy-mm / mã thiết bị (hoặc mã yêu cầu)`; trả về ID file Drive.
pub async fn upload_photo(g: &Google, root: &str, month: &str, label: &str, file_name: &str, mime: &str, data: &[u8]) -> Result<String, GErr> {
    let m = ensure_folder(g, root, month).await?;
    let l = ensure_folder(g, &m, &logic::safe_name(label)).await?;
    g.upload(&l, file_name, mime, data).await
}

#[derive(FromRow)]
struct Pending {
    id: Uuid,
    file_name: String,
    mime: String,
    month: String,
    label: String,
    data: Vec<u8>,
}

async fn upload_pending(pool: &PgPool, g: &Google, root: &str, rep: &mut Report) -> Result<(), GErr> {
    let data = repo::data(pool);
    let rows: Vec<Pending> = sqlx::query_as(
        "SELECT p.id, p.file_name, p.mime, to_char(r.reported_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM') AS month, COALESCE(e.code, r.code) AS label, p.pending_data AS data \
         FROM facility_repair_photos p JOIN facility_repairs r ON r.id = p.repair_id LEFT JOIN equipment_lookup e ON e.id = r.equipment_id \
         WHERE p.drive_file_id IS NULL AND p.pending_data IS NOT NULL ORDER BY p.created_at, p.id LIMIT $1",
    )
    .bind(MAX_PHOTOS_PER_RUN + 1)
    .fetch_all(&data)
    .await
    .map_err(|_| GErr::Other(super::google::Api::Drive, 500))?;
    if rows.len() as i64 > MAX_PHOTOS_PER_RUN {
        rep.more = true;
    }
    for p in rows.into_iter().take(MAX_PHOTOS_PER_RUN as usize) {
        let id = upload_photo(g, root, &p.month, &p.label, &p.file_name, &p.mime, &p.data).await?;
        repo::photo_uploaded(pool, p.id, &id).await.map_err(|_| GErr::Other(super::google::Api::Drive, 500))?;
        rep.photos += 1;
    }
    Ok(())
}

// ------------------------------------------------------------------ Sheet

fn db_err(e: sqlx::Error) -> String {
    tracing::error!("sua_chua: lỗi database khi đồng bộ: {e}");
    "Lỗi database khi đồng bộ.".to_string()
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Nhập một dòng từ Sheet. Trả về mã yêu cầu (mới hoặc đã nhập từ trước).
async fn import_one(pool: &PgPool, actor: Uuid, r: &ImportRow) -> Result<String, sqlx::Error> {
    let status = sheet_map::imported_status(r);
    let (target, loc) = sheet_map::split_target_location(&r.target_location);
    let reported_at = r.reported_at.map(|d| d.and_local_timezone(chrono::FixedOffset::east_opt(7 * 3600).unwrap()).single().map(|x| x.with_timezone(&Utc))).flatten().unwrap_or_else(Utc::now);
    let at = |d: Option<chrono::NaiveDate>| d.and_then(|d| d.and_hms_opt(8, 0, 0)).and_then(|d| d.and_local_timezone(chrono::FixedOffset::east_opt(7 * 3600).unwrap()).single()).map(|x| x.with_timezone(&Utc));
    let claimed_at = at(r.start_date).or(if status == "OPEN" { None } else { Some(reported_at) });
    let done_at = if logic::is_closed(status) { Some(at(r.end_date).unwrap_or_else(Utc::now)) } else { None };
    let dept_name = cut(r.department.trim(), 60);
    let dept_id: Option<Uuid> = if dept_name.is_empty() { None } else { sqlx::query_scalar("SELECT id FROM departments WHERE lower(name) = lower($1) LIMIT 1").bind(&dept_name).fetch_optional(pool).await? };
    let desc = if r.description.trim().is_empty() { "(không có mô tả)".to_string() } else { cut(r.description.trim(), 1000) };
    let reason = Some(cut(r.not_done_reason.trim(), 1000)).filter(|s| !s.is_empty());
    let reply = Some(cut(r.tech_reply.trim(), 1000)).filter(|s| !s.is_empty());
    let links = Some(r.photo_links.trim().to_string()).filter(|s| !s.is_empty());

    let w = repo::writer(pool).map_err(|e| sqlx::Error::Protocol(e.to_string()))?;
    let mut tx = w.pool.begin().await?;
    let inserted: Option<(Uuid, String)> = sqlx::query_as(
        "INSERT INTO facility_repairs (description, severity, status, reported_by, reported_at, claimed_by, claimed_at, done_by, done_at, department_id, department_name, \
                requester_name, target_name, location_detail, quantity, priority, reason, confirm_note, legacy_links, import_fingerprint, sheet_dirty) \
         VALUES ($1, 'USABLE', $2, NULL, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, false) \
         ON CONFLICT (import_fingerprint) WHERE import_fingerprint IS NOT NULL DO NOTHING RETURNING id, code",
    )
    .bind(&desc)
    .bind(status)
    .bind(reported_at)
    .bind(if status == "OPEN" { None } else { Some(actor) })
    .bind(if status == "OPEN" { None } else { claimed_at })
    .bind(if logic::is_closed(status) { Some(actor) } else { None })
    .bind(done_at)
    .bind(dept_id)
    .bind(&dept_name)
    .bind(cut(r.requester.trim(), 120))
    .bind(cut(target.trim(), 120))
    .bind(cut(loc.trim(), 200))
    .bind(r.quantity as i32)
    .bind(r.priority)
    .bind(&reason)
    .bind(&reply)
    .bind(&links)
    .bind(&r.fingerprint)
    .fetch_optional(&mut *tx)
    .await?;
    let code = match inserted {
        Some((id, code)) => {
            repo::event(&mut tx, id, actor, "IMPORT", Some(&format!("Nhập từ dòng {} của Google Sheet", r.row1))).await?;
            code
        }
        None => sqlx::query_scalar("SELECT code FROM facility_repairs WHERE import_fingerprint = $1").bind(&r.fingerprint).fetch_one(&mut *tx).await?,
    };
    tx.commit().await?;
    Ok(code)
}

/// Phiếu trong app để dò dòng theo nội dung (Sheet không có cột MÃ YÊU CẦU).
async fn load_known(data: &PgPool) -> Result<Vec<sheet_map::Known>, sqlx::Error> {
    let rows: Vec<(String, String, Vec<String>)> = sqlx::query_as(&format!(
        "SELECT code, to_char(reported_at AT TIME ZONE {TZ}, 'DD/MM/YYYY HH24:MI:SS'), sheet_keys FROM facility_repairs"
    ))
    .fetch_all(data)
    .await?;
    Ok(rows.into_iter().map(|(code, ts, keys)| sheet_map::Known { code, ts, keys }).collect())
}

/// Nhớ dấu của các dòng (mã phiếu, dấu). Gọi TRƯỚC khi ghi Sheet: ghi xong mà app dừng giữa chừng thì lần sau vẫn nhận ra dòng.
/// Trả về (id, `updated_at` trước, sau) của phiếu vừa đổi: lệnh này tự làm `updated_at` mới đi (trigger).
async fn save_keys(data: &PgPool, keys: &[(String, String)]) -> Result<Vec<(Uuid, DateTime<Utc>, DateTime<Utc>)>, sqlx::Error> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let (codes, keys): (Vec<&str>, Vec<&str>) = keys.iter().map(|(c, k)| (c.as_str(), k.as_str())).unzip();
    sqlx::query_as(
        "WITH old AS (SELECT id, code, updated_at, sheet_keys FROM facility_repairs WHERE code = ANY($1) FOR UPDATE), \
              more AS (SELECT o.id, o.updated_at, array_agg(DISTINCT x.key) AS keys FROM unnest($1::text[], $2::text[]) AS x (code, key) \
                       JOIN old o ON o.code = x.code WHERE x.key <> ALL (o.sheet_keys) GROUP BY o.id, o.updated_at) \
         UPDATE facility_repairs r SET sheet_keys = r.sheet_keys || m.keys FROM more m WHERE r.id = m.id RETURNING r.id, m.updated_at, r.updated_at",
    )
    .bind(codes)
    .bind(keys)
    .fetch_all(data)
    .await
}

/// Dò dòng của từng phiếu và các dòng mới: theo cột MÃ YÊU CẦU nếu có, không thì theo nội dung.
async fn match_sheet(data: &PgPool, rows: &[Vec<String>], cols: &sheet_map::Columns) -> Result<sheet_map::Matched, sqlx::Error> {
    if cols.index.contains_key(&Field::Code) {
        return Ok(sheet_map::Matched { rows: sheet_map::code_rows(rows, 2, cols), new: sheet_map::find_imports(rows, 2, cols), learned: Vec::new() });
    }
    Ok(sheet_map::match_rows(rows, 2, cols, &load_known(data).await?))
}

/// Chiều đồng bộ: `nhap` = Sheet → app (nhập dòng mới), `ghi` = app → Sheet (ghi yêu cầu có thay đổi, tải ảnh lên Drive).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chieu {
    pub nhap: bool,
    pub ghi: bool,
}

impl Chieu {
    pub const CA_HAI: Chieu = Chieu { nhap: true, ghi: true };
    pub const APP: Chieu = Chieu { nhap: true, ghi: false };
    pub const SHEET: Chieu = Chieu { nhap: false, ghi: true };
}

async fn sheet_stage(pool: &PgPool, g: &Google, s: &store::Settings, actor: Option<Uuid>, rep: &mut Report, chieu: Chieu) -> Result<(), SyncError> {
    // Tên tab người dùng nhập có thể lệch hoa/thường hay dấu cách: dùng tên THẬT trong file cho mọi lệnh đọc/ghi
    let tab_info = g.resolve_tab(&s.sheet_id, &s.tab_name).await?;
    let tab = &tab_info.title;
    let rows = g.read(&s.sheet_id, tab).await?;
    let header: Vec<String> = rows.first().cloned().unwrap_or_default();
    let (cols, add) = sheet_map::plan_headers(&header);
    // 1. Thiếu cột: dừng trước khi đọc/ghi dòng nào, không tự thêm cột
    if let Some(m) = sheet_map::missing_message(&add) {
        return Err(SyncError::Msg(m));
    }
    let mut writes: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    let data: &[Vec<String>] = if rows.len() > 1 { &rows[1..] } else { &[] };
    let group_pool = repo::data(pool);
    let sheet_map::Matched { rows: mut code_rows, new, learned: mut keys } = match_sheet(&group_pool, data, &cols).await.map_err(db_err)?;

    // 2. Nhập dòng mới do người khác nhập
    let code_col = cols.index.get(&Field::Code).copied();
    if let Some(actor) = actor.filter(|_| chieu.nhap) {
        for imp in new {
            let code = import_one(pool, actor, &imp).await.map_err(db_err)?;
            if let Some(c) = code_col {
                writes.push((format!("{}!{}{}", sheet_map::quote_tab(tab), sheet_map::col_letter(c), imp.row1), vec![vec![code.clone()]]));
            }
            keys.push((code.clone(), sheet_map::row_key(&data[imp.row1 - 2], &cols)));
            code_rows.insert(code, imp.row1);
            rep.imported += 1;
        }
    }

    // 3. Yêu cầu có thay đổi
    let ids_at: Vec<(Uuid, DateTime<Utc>)> = sqlx::query_as("SELECT id, updated_at FROM facility_repairs WHERE sheet_dirty AND $2 ORDER BY updated_at, id LIMIT $1")
        .bind(MAX_ROWS_PER_RUN + 1)
        .bind(chieu.ghi)
        .fetch_all(&group_pool)
        .await
        .map_err(db_err)?;
    if ids_at.len() as i64 > MAX_ROWS_PER_RUN {
        rep.more = true;
    }
    let ids: Vec<Uuid> = ids_at.iter().take(MAX_ROWS_PER_RUN as usize).map(|(i, _)| *i).collect();
    let loaded = load_rows(pool, &ids).await.map_err(db_err)?;
    let mut appends: Vec<Vec<String>> = Vec::new();
    let mut done: Vec<(Uuid, DateTime<Utc>)> = Vec::new();
    for (id, updated_at, row) in &loaded {
        match code_rows.get(&row.code) {
            Some(row1) => {
                let existing = data.get(row1 - 2).cloned().unwrap_or_default();
                let new = sheet_map::overlay_row(&existing, row, &cols);
                keys.push((row.code.clone(), sheet_map::row_key(&new, &cols)));
                writes.push((sheet_map::row_range(tab, *row1, new.len().saturating_sub(1)), vec![new]));
                rep.updated += 1;
            }
            None => {
                let new = sheet_map::new_row(row, &cols);
                keys.push((row.code.clone(), sheet_map::row_key(&new, &cols)));
                appends.push(new);
                rep.appended += 1;
            }
        }
        done.push((*id, *updated_at));
    }

    for (id, before, after) in save_keys(&group_pool, &keys).await.map_err(db_err)? {
        if let Some(d) = done.iter_mut().find(|d| d.0 == id && d.1 == before) {
            d.1 = after;
        }
    }
    g.write(&s.sheet_id, &writes).await?;
    g.append(&s.sheet_id, tab, &appends).await?;

    // Chỉ bỏ cờ "cần ghi" nếu yêu cầu không đổi thêm kể từ lúc đọc (đổi thêm thì lần sau ghi lại)
    for (id, at) in done {
        sqlx::query("UPDATE facility_repairs SET sheet_dirty = false, sheet_synced_at = now() WHERE id = $1 AND updated_at = $2 AND sheet_dirty").bind(id).bind(at).execute(&group_pool).await.map_err(db_err)?;
    }
    Ok(())
}

#[derive(Debug)]
pub enum SyncError {
    Google(GErr),
    Msg(String),
}

impl From<GErr> for SyncError {
    fn from(e: GErr) -> Self {
        SyncError::Google(e)
    }
}

impl From<String> for SyncError {
    fn from(m: String) -> Self {
        SyncError::Msg(m)
    }
}

impl SyncError {
    pub fn message(&self) -> String {
        match self {
            SyncError::Google(e) => e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua).as_deref()),
            SyncError::Msg(m) => m.clone(),
        }
    }
}

/// Một lượt đồng bộ đầy đủ (cả hai chiều). Dùng `Google` do người gọi tạo (test dùng máy giả).
#[cfg(test)]
pub async fn run_with(pool: &PgPool, g: &Google) -> Result<Report, SyncError> {
    run_with_dir(pool, g, Chieu::CA_HAI).await
}

/// Một lượt đồng bộ theo chiều `chieu`.
pub async fn run_with_dir(pool: &PgPool, g: &Google, chieu: Chieu) -> Result<Report, SyncError> {
    let s = store::load(pool).await.map_err(db_err)?;
    let mut rep = Report::default();
    let mut first_err: Option<SyncError> = None;
    if s.folder_configured() && chieu.ghi {
        if let Err(e) = upload_pending(pool, g, &s.folder_id, &mut rep).await {
            first_err = Some(e.into());
        }
    }
    if s.sheet_configured() {
        let actor = crate::server::sync_schedule::system_actor(pool).await.map_err(db_err)?;
        if let Err(e) = sheet_stage(pool, g, &s, actor, &mut rep, chieu).await {
            first_err.get_or_insert(e);
        }
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(rep),
    }
}

/// Đồng bộ với Google thật (cần khóa Service Account) và ghi kết quả vào cài đặt.
pub async fn run(pool: &PgPool, auto: bool) -> Result<Report, String> {
    run_dir(pool, auto, Chieu::CA_HAI).await
}

/// Như `run`, theo chiều `chieu` (nút "Đồng bộ app" / "Đồng bộ sheet").
pub async fn run_dir(pool: &PgPool, auto: bool, chieu: Chieu) -> Result<Report, String> {
    let g = match Google::connect().await {
        Ok(g) => g,
        Err(e) => {
            let m = e.message(crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua).as_deref());
            let _ = store::record(pool, false, &m, auto).await;
            return Err(m);
        }
    };
    match run_with_dir(pool, &g, chieu).await {
        Ok(rep) => {
            let _ = store::record(pool, true, &rep.summary(), auto).await;
            Ok(rep)
        }
        Err(e) => {
            let m = e.message();
            let _ = store::record(pool, false, &m, auto).await;
            Err(m)
        }
    }
}

/// Kết quả "Kiểm tra dữ liệu": số dòng mới trong Sheet chưa có trong app; số yêu cầu chưa ghi lên Sheet và ảnh chờ
/// tải lên Drive (app có thay đổi chưa ghi).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct KiemTra {
    pub sheet_moi: usize,
    pub app_chua_ghi: i64,
    pub anh_cho: i64,
}

/// Đọc Sheet (không ghi gì) để so với app.
pub async fn kiem_tra_with(pool: &PgPool, g: &Google) -> Result<KiemTra, SyncError> {
    let s = store::load(pool).await.map_err(db_err)?;
    let data = repo::data(pool);
    let mut out = KiemTra::default();
    if s.sheet_configured() {
        let tab_info = g.resolve_tab(&s.sheet_id, &s.tab_name).await?;
        let rows = g.read(&s.sheet_id, &tab_info.title).await?;
        let header: Vec<String> = rows.first().cloned().unwrap_or_default();
        let (cols, add) = sheet_map::plan_headers(&header);
        if let Some(m) = sheet_map::missing_message(&add) {
            return Err(SyncError::Msg(m));
        }
        let body: &[Vec<String>] = if rows.len() > 1 { &rows[1..] } else { &[] };
        out.sheet_moi = match_sheet(&data, body, &cols).await.map_err(db_err)?.new.len();
        out.app_chua_ghi = sqlx::query_scalar("SELECT count(*) FROM facility_repairs WHERE sheet_dirty").fetch_one(&data).await.map_err(db_err)?;
    }
    if s.folder_configured() {
        out.anh_cho = sqlx::query_scalar("SELECT count(*) FROM facility_repair_photos WHERE drive_file_id IS NULL AND pending_data IS NOT NULL")
            .fetch_one(&data)
            .await
            .map_err(db_err)?;
    }
    Ok(out)
}

/// "Kiểm tra dữ liệu" với Google thật.
pub async fn kiem_tra(pool: &PgPool) -> Result<KiemTra, String> {
    let email = || crate::server::sheets::service_account_email(crate::server::sheets::GoogleApp::SuaChua);
    let g = Google::connect().await.map_err(|e| e.message(email().as_deref()))?;
    kiem_tra_with(pool, &g).await.map_err(|e| e.message())
}

// ------------------------------------------------------------------ lập lịch

async fn pending_work(main: &PgPool, s: &store::Settings) -> bool {
    let pool = &repo::data(main);
    let rows: i64 = if s.sheet_configured() {
        sqlx::query_scalar("SELECT count(*) FROM (SELECT 1 FROM facility_repairs WHERE sheet_dirty LIMIT 1) x").fetch_one(pool).await.unwrap_or(0)
    } else {
        0
    };
    let photos: i64 = if s.folder_configured() {
        sqlx::query_scalar("SELECT count(*) FROM (SELECT 1 FROM facility_repair_photos WHERE drive_file_id IS NULL AND pending_data IS NOT NULL LIMIT 1) x").fetch_one(pool).await.unwrap_or(0)
    } else {
        0
    };
    rows + photos > 0
}

fn since_attempt(s: &store::Settings) -> Option<Duration> {
    s.last_attempt_at.map(|t| (Utc::now() - t).to_std().unwrap_or_default())
}

/// Giây tới lần cần chạy kế tiếp (None = không có gì phải làm; để Neon được ngủ yên).
pub async fn secs_until_next(pool: &PgPool) -> Option<f64> {
    let s = store::load(pool).await.ok()?;
    if !s.sheet_configured() && !s.folder_configured() {
        return None;
    }
    let mut best: Option<f64> = None;
    let mut take = |x: f64| best = Some(best.map_or(x, |b: f64| b.min(x)));
    if pending_work(pool, &s).await {
        let wait = match (s.last_sync_ok, since_attempt(&s)) {
            (Some(false), Some(since)) => RETRY_AFTER_FAILURE.saturating_sub(since).as_secs_f64(),
            _ => 5.0,
        };
        take(wait);
    }
    if let (Some(m), true) = (s.interval_minutes, s.sheet_configured()) {
        let due = match since_attempt(&s) {
            Some(since) => (Duration::from_secs(m as u64 * 60)).saturating_sub(since).as_secs_f64(),
            None => 0.0,
        };
        take(due);
    }
    best
}

static LAST_EXPIRE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

/// Chuyển phiếu Đang theo dõi quá hạn sang Hoàn thành. Hạn tính theo ngày nên một lần mỗi giờ là đủ (bộ lập lịch gọi
/// `tick` tối đa 10 phút một lần); không thêm truy vấn ở các lượt còn lại.
async fn expire_monitoring_hourly(pool: &PgPool) {
    {
        let mut last = LAST_EXPIRE.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < Duration::from_secs(3600)) {
            return;
        }
        *last = Some(std::time::Instant::now());
    }
    match repo::expire_monitoring(pool).await {
        Ok(0) => {}
        Ok(n) => {
            tracing::info!("Sửa chữa: {n} phiếu Đang theo dõi hết hạn, đã chuyển Hoàn thành");
            crate::server::sync_schedule::wake();
        }
        Err(e) => tracing::warn!("Sửa chữa: chưa chuyển được phiếu Đang theo dõi hết hạn: {e}"),
    }
}

/// Gọi từ bộ lập lịch (đang giữ khóa chống chạy trùng giữa các bản chạy).
pub async fn tick(pool: &PgPool) {
    // Phiếu Đang theo dõi quá hạn tự chuyển Hoàn thành (không phụ thuộc cài đặt Sheet); chạy tối đa một lần mỗi giờ
    expire_monitoring_hourly(pool).await;
    let Ok(s) = store::load(pool).await else { return };
    if !s.sheet_configured() && !s.folder_configured() {
        return;
    }
    let backing_off = s.last_sync_ok == Some(false) && since_attempt(&s).is_some_and(|d| d < RETRY_AFTER_FAILURE);
    if backing_off {
        return;
    }
    let interval_due = match (s.interval_minutes, s.sheet_configured()) {
        (Some(m), true) => since_attempt(&s).map_or(true, |d| d >= Duration::from_secs(m as u64 * 60)),
        _ => false,
    };
    if !interval_due && !pending_work(pool, &s).await {
        return;
    }
    let result = tokio::time::timeout(Duration::from_secs(150), run(pool, true)).await;
    // E3 (a): lượt tự đồng bộ phiếu bị lỗi thì mục D báo ở nhóm Phiếu yêu cầu
    {
        use crate::server::databases::{checks, lookup};
        let job = "Tự đồng bộ phiếu sửa chữa";
        let ok = store::load(pool).await.ok().and_then(|s| s.last_sync_ok).unwrap_or(true);
        if result.is_err() {
            checks::set_skipped(lookup::PHIEU, job, Some("quá thời gian chờ".into()));
        } else if ok {
            checks::set_skipped(lookup::PHIEU, job, None);
        } else {
            let why = store::load(pool).await.ok().and_then(|s| s.last_sync_message).unwrap_or_else(|| "lỗi".into());
            checks::set_skipped(lookup::PHIEU, job, Some(why));
        }
    }
    if result.is_err() {
        let _ = store::record(pool, false, "Quá thời gian chờ khi đồng bộ (150 giây). Sẽ thử lại.", true).await;
    }
}
