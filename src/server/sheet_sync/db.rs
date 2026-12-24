//! TASK-105: đọc sheet, so với database, rồi ghi (hoặc chạy thử toàn bộ rồi hoàn tác để xem trước).
//! Chiều sheet -> ứng dụng. Chiều ngược lại ở `server/ghi_sheet` (chạy ngay sau mỗi lượt đồng bộ thật).

use std::collections::{HashMap, HashSet};
use std::fmt;

use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};

use super::parse::{
    parse_equipment, data_hash, mass_change_reason, parse_maintenance, parse_repairs, plan_equipment, plan_maintenance, plan_repairs, unknown_ids,
    ExistingEquipment, FieldChange, Kind, Mapping, RepairProgress, UnknownId,
};
use crate::api::sheet_sync::{
    SyncChange, SyncColumn, SyncLine, SyncPreview, SyncUnknown, SyncUnsaved, MAX_LIST,
};
use crate::server::ghi_sheet;
use crate::server::ma_thiet_bi::{self, BangMa};
use crate::server::import::report::{count, issue_dtos, Issue, Severity};
use crate::server::import::text::key;
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sheets::{self, GoogleApp, SheetError};
use crate::server::databases::lookup::{self, BAO_TRI, SUA_CHUA, THIET_BI};
use crate::server::databases::routing;
use crate::server::sync_lock::{self, SyncTarget};

#[derive(Debug)]
pub enum SyncError {
    /// Lý do người dùng cần biết (tiếng Việt).
    Blocked(String),
    /// Another sync of the same data kind holds the shared lock (nothing was written).
    Busy,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for SyncError {
    fn from(e: sqlx::Error) -> Self {
        SyncError::Db(e)
    }
}

impl fmt::Display for SyncError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyncError::Blocked(m) => write!(f, "{m}"),
            SyncError::Busy => write!(f, "{}", sync_lock::BUSY_MSG),
            SyncError::Db(e) => write!(f, "Lỗi database: {e}"),
        }
    }
}

type Tx<'a> = Transaction<'a, Postgres>;

/// Take the shared sync lock for `target` inside `tx` (never waits); dropping `tx` on `Busy` rolls back.
async fn lock(tx: &mut Tx<'_>, target: SyncTarget) -> Result<(), SyncError> {
    if sync_lock::try_xact(tx, target).await? {
        Ok(())
    } else {
        Err(SyncError::Busy)
    }
}

/// How one sync run behaves.
#[derive(Clone, Debug, Default)]
pub struct RunOpts {
    /// false = preview (do everything in a transaction, then roll back).
    pub commit: bool,
    /// Admin ticked "I reviewed the changes". Only honoured together with `expected_hash`.
    pub confirmed: bool,
    /// `data_hash` of the preview the admin looked at. `Some` and different from the current sheet => refuse.
    pub expected_hash: Option<String>,
}

impl RunOpts {
    pub fn preview() -> Self {
        Self::default()
    }

    /// Scheduler run: commits, but never confirms a large change by itself.
    pub fn auto() -> Self {
        Self { commit: true, ..Default::default() }
    }
}

/// `opts.commit = false`: làm đủ mọi bước trong một transaction rồi hoàn tác (xem trước).
/// `opts.commit = true`: đọc lại sheet, kiểm tra lại từ đầu và lưu.
pub async fn run(pool: &PgPool, actor: Uuid, source_id: Uuid, opts: &RunOpts) -> Result<SyncPreview, SyncError> {
    run_labeled(pool, actor, source_id, opts, false).await
}

/// `run`, saying whether the scheduler started it (`auto`; only labels the stored problem list, TASK-182).
pub async fn run_labeled(pool: &PgPool, actor: Uuid, source_id: Uuid, opts: &RunOpts, auto: bool) -> Result<SyncPreview, SyncError> {
    let src = sheet_sources::get(pool, source_id)
        .await?
        .ok_or_else(|| SyncError::Blocked("Không tìm thấy nguồn".to_string()))?;
    if !src.is_active {
        return Err(SyncError::Blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ.".to_string()));
    }
    // Đọc Sheet rồi lưu không được xen với một lượt ghi lên Sheet (nếu không app lưu lại bản Sheet cũ)
    let co_ghi = opts.commit && ghi_sheet::co_ghi(&src.kind);
    let _khoa = if opts.commit { Some(ghi_sheet::khoa().await) } else { None };
    let rows = match fetch(&src).await {
        Ok(r) => r,
        Err(SyncError::Blocked(m)) => {
            crate::server::source_issues::record_unreadable(pool, &src, auto, opts.commit, &m).await;
            return Err(SyncError::Blocked(m));
        }
        Err(e) => return Err(e),
    };
    crate::server::source_issues::ensure_gid(pool, &src, false).await;
    let kq = run_rows_labeled(pool, actor, &src, &rows, opts, auto).await;
    if co_ghi {
        ghi_sheet::sau_dong_bo(pool, &src).await;
    }
    kq
}

/// Phần sau khi đã có dữ liệu sheet trong tay (tách riêng để kiểm thử với PostgreSQL mà không cần Google).
pub async fn run_rows(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    commit: bool,
) -> Result<SyncPreview, SyncError> {
    run_rows_opts(pool, actor, src, rows, &RunOpts { commit, ..Default::default() }).await
}

pub async fn run_rows_opts(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    opts: &RunOpts,
) -> Result<SyncPreview, SyncError> {
    run_rows_labeled(pool, actor, src, rows, opts, false).await
}

/// `run_rows_opts` that also records whether the run was automatic (scheduler).
pub async fn run_rows_labeled(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    opts: &RunOpts,
    auto: bool,
) -> Result<SyncPreview, SyncError> {
    let result = run_rows_inner(pool, actor, src, rows, opts).await;
    // TASK-182: keep the problems of this run (after the run's own transaction ended; takes the sync lock itself).
    crate::server::source_issues::record_outcome(pool, src, auto, opts.commit, &result, rows).await;
    result
}

async fn run_rows_inner(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    opts: &RunOpts,
) -> Result<SyncPreview, SyncError> {
    let kind = Kind::parse(&src.kind).ok_or_else(|| SyncError::Blocked("Loại nguồn không hợp lệ".to_string()))?;
    let hash = data_hash(rows, src.header_row);
    if opts.commit && opts.expected_hash.as_deref().is_some_and(|h| h != hash) {
        return Err(SyncError::Blocked(
            "Sheet đã thay đổi sau khi xem trước. Đóng hộp thoại và mở lại để xem trước bản mới. Chưa ghi gì."
                .to_string(),
        ));
    }
    let commit = opts.commit;
    if ma_thiet_bi::dang_do(pool).await? {
        return Err(SyncError::Blocked(ma_thiet_bi::DANG_DOI.to_string()));
    }
    let ma = BangMa::doc(pool).await?;
    let mut p = match kind {
        Kind::Equipment => sync_equipment(pool, actor, src, rows, opts, &ma).await?,
        Kind::MaintenanceLog => sync_maintenance(pool, actor, src, rows, commit, &ma).await?,
        Kind::RepairLog => sync_repairs(pool, actor, src, rows, commit, &ma).await?,
    };
    p.data_hash = hash;
    // A refused run wrote nothing, whatever the preview skeleton says (the dialog treats `committed` as success).
    if !p.ok {
        p.committed = false;
    }
    Ok(p)
}

pub async fn fetch(src: &SheetSourceRow) -> Result<Vec<Vec<String>>, SyncError> {
    match sheets::fetch_values(GoogleApp::from_source_kind(&src.kind), &src.sheet_id, &src.sheet_range).await {
        Ok(rows) if rows.iter().all(|r| r.iter().all(|c| c.trim().is_empty())) => Err(SyncError::Blocked(
            sheets::user_message(&SheetError::Empty, &src.sheet_id, &src.sheet_range, None),
        )),
        Ok(rows) => Ok(rows),
        Err(e) => Err(SyncError::Blocked(sheets::user_message(
            &e,
            &src.sheet_id,
            &src.sheet_range,
            sheets::service_account_email(GoogleApp::from_source_kind(&src.kind)).as_deref(),
        ))),
    }
}

// ---------------------------------------------------------------------------
// Dựng bản xem trước
// ---------------------------------------------------------------------------

fn columns_dto(mapping: &Mapping) -> Vec<SyncColumn> {
    mapping
        .matches
        .iter()
        .map(|m| match &m.found {
            Some((_, letter, header)) => SyncColumn {
                expected: m.expected.to_string(),
                letter: letter.clone(),
                header: header.clone(),
            },
            None => SyncColumn { expected: m.expected.to_string(), letter: String::new(), header: String::new() },
        })
        .collect()
}

/// {trường: tiêu đề thật trong sheet}, lưu vào `sheet_sources.column_map` khi đồng bộ thật.
fn column_map_json(mapping: &Mapping) -> Value {
    let mut m = serde_json::Map::new();
    for c in &mapping.matches {
        if let Some((_, letter, header)) = &c.found {
            m.insert(c.field.to_string(), json!({ "column": letter, "header": header }));
        }
    }
    Value::Object(m)
}

fn unknown_dto(list: Vec<UnknownId>) -> (Vec<SyncUnknown>, usize) {
    let total = list.len();
    let dtos = list
        .into_iter()
        .take(MAX_LIST)
        .map(|u| SyncUnknown {
            code: u.code,
            name: u.name.unwrap_or_default(),
            location: u.location.unwrap_or_default(),
            rows: u.rows,
        })
        .collect();
    (dtos, total)
}

struct Base<'a> {
    src: &'a SheetSourceRow,
    mapping: &'a Mapping,
    unsaved: &'a [(String, String, usize)],
    issues: &'a [Issue],
    total_rows: usize,
    blank_rows: usize,
    commit: bool,
}

fn base_preview(b: &Base) -> SyncPreview {
    let (issues, issues_truncated) = issue_dtos(b.issues);
    SyncPreview {
        ok: true,
        committed: b.commit,
        kind: b.src.kind.clone(),
        label: b.src.label.clone(),
        total_rows: b.total_rows,
        blank_rows: b.blank_rows,
        error_rows: count(b.issues, Severity::Error),
        columns: columns_dto(b.mapping),
        unsaved_columns: b
            .unsaved
            .iter()
            .map(|(letter, header, filled)| SyncUnsaved {
                letter: letter.clone(),
                header: header.clone(),
                filled: *filled,
            })
            .collect(),
        issues,
        issues_truncated,
        ..Default::default()
    }
}

async fn finish(tx: Tx<'_>, commit: bool) -> Result<(), SyncError> {
    if commit {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    Ok(())
}

async fn log_import(
    tx: &mut Tx<'_>,
    actor: Uuid,
    src: &SheetSourceRow,
    summary: String,
    after: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) \
         VALUES ($1, 'sheet_source', $2, 'IMPORT', $3, $4)",
    )
    .bind(actor)
    .bind(src.id)
    .bind(summary)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn save_column_map(tx: &mut Tx<'_>, src: &SheetSourceRow, mapping: &Mapping) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_sources SET column_map = $2, updated_at = now() WHERE id = $1")
        .bind(src.id)
        .bind(column_map_json(mapping))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn known_codes(tx: &mut Tx<'_>) -> Result<HashSet<String>, sqlx::Error> {
    // Phần 2 (F1 a): ID thiết bị tra qua bản sao ở cùng database với nhóm lịch sử
    let rows: Vec<(String,)> = sqlx::query_as("SELECT code FROM equipment_lookup WHERE deleted_at IS NULL")
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows.into_iter().map(|(c,)| key(&c)).collect())
}

fn nothing_to_sync(mut p: SyncPreview, what: &str) -> SyncPreview {
    p.ok = false;
    p.message = format!("Không có dòng {what} hợp lệ nào để đồng bộ. Xem lỗi từng dòng bên dưới.");
    p
}

// ---------------------------------------------------------------------------
// Danh sách thiết bị
// ---------------------------------------------------------------------------

fn change_detail(changes: &[FieldChange]) -> String {
    let show = |v: &Option<String>| v.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| "(trống)".to_string());
    changes
        .iter()
        .map(|c| format!("{}: {} → {}", c.field, show(&c.before), show(&c.after)))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Nhật ký thiết bị chờ ghi vào database chính sau khi lưu (action, mã ẩn, tóm tắt, trước, sau).
type History = (&'static str, Vec<Uuid>, Vec<String>, Vec<Option<Value>>, Vec<Option<Value>>);

async fn insert_history(
    tx: &mut Tx<'_>,
    actor: Uuid,
    action: &str,
    entity_ids: Vec<Uuid>,
    summaries: Vec<String>,
    before: Vec<Option<Value>>,
    after: Vec<Option<Value>>,
) -> Result<(), sqlx::Error> {
    if entity_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         SELECT $1::uuid, 'equipment', t.entity_id, $2::text, t.summary, t.before_data, t.after_data \
         FROM UNNEST($3::uuid[], $4::text[], $5::jsonb[], $6::jsonb[]) \
              AS t(entity_id, summary, before_data, after_data)",
    )
    .bind(actor)
    .bind(action)
    .bind(entity_ids)
    .bind(summaries)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn sync_equipment(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    opts: &RunOpts,
    ma: &BangMa,
) -> Result<SyncPreview, SyncError> {
    let commit = opts.commit;
    let mut parsed = parse_equipment(rows, src.header_row, ma).map_err(SyncError::Blocked)?;
    let base = base_preview(&Base {
        src,
        mapping: &parsed.mapping,
        unsaved: &parsed.unsaved,
        issues: &parsed.issues,
        total_rows: parsed.total_rows,
        blank_rows: parsed.blank_rows,
        commit,
    });
    // Must run before the "nothing to sync" shortcut so that an all-invalid sheet gets the 50 % message.
    if parsed.total_rows > 0 && parsed.rows.len() * 2 < parsed.total_rows {
        let mut p = base;
        p.ok = false;
        p.message = format!(
            "Chỉ {}/{} dòng hợp lệ (dưới 50 %). Có thể nguồn đang trỏ nhầm sheet hoặc sheet bị lỗi hàng loạt. Chưa ghi gì; xem lỗi từng dòng bên dưới.",
            parsed.rows.len(),
            parsed.total_rows
        );
        return Ok(p);
    }
    if parsed.rows.is_empty() {
        return Ok(nothing_to_sync(base, "thiết bị"));
    }

    // Mọi thao tác nằm trong một transaction trên database đang giữ Danh sách thiết bị: lỗi giữa chừng thì không ghi gì.
    // Nhật ký, sơ đồ cột ghi vào database chính ngay sau khi lưu (Phần 2, E2 a).
    let writer = if commit { Some(routing::writer_with(THIET_BI, pool).map_err(SyncError::Blocked)?) } else { None };
    let data_pool = routing::pool_or(THIET_BI, pool);
    let mut hist: Vec<History> = Vec::new();
    let mut tx = data_pool.begin().await?;
    lock(&mut tx, SyncTarget::Equipment).await?;

    // Khóa các dòng thiết bị đang có đến hết transaction để không đè lên một lần sửa tay đang diễn ra.
    type ExRow = (Uuid, String, String, String, Option<String>, Option<String>, Option<String>, Option<String>, String);
    let ex_rows: Vec<ExRow> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, g.name, e.type_label, e.device_code, e.location, e.model_code, e.frequency_label \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL \
         ORDER BY e.code \
         FOR UPDATE OF e",
    )
    .fetch_all(&mut *tx)
    .await?;
    let mut id_of: HashMap<String, Uuid> = HashMap::new();
    let mut existing: Vec<ExistingEquipment> = Vec::with_capacity(ex_rows.len());
    for (id, code, name, group, type_label, device_code, location, model_code, frequency_label) in ex_rows {
        id_of.insert(key(&code), id);
        existing.push(ExistingEquipment { code, name, group, type_label, device_code, location, model_code, frequency_label });
    }
    let hidden: Vec<(String,)> = sqlx::query_as("SELECT code FROM equipment WHERE deleted_at IS NOT NULL")
        .fetch_all(&mut *tx)
        .await?;
    let hidden: HashSet<String> = hidden.into_iter().map(|(c,)| key(&c)).collect();

    let ten_app: HashMap<String, &str> = existing.iter().map(|e| (key(&e.code), e.name.as_str())).collect();
    for r in &mut parsed.rows {
        if let Some(t) = ten_app.get(&key(&r.code)).filter(|t| ma.con_ten_cu(&r.code, &r.name, t)) {
            r.name = t.to_string();
        }
    }

    let mut plan = plan_equipment(&existing, &hidden, &parsed.rows);
    // Trùng ID trên Sheet: không nhận, nhưng cũng không phải "không có trên Sheet"
    plan.not_in_sheet.retain(|c| !parsed.trung.contains(&key(c)));

    // Large change: a human must confirm (tick in the dialog). Scheduler runs never confirm.
    let matched = plan.updates.len() + plan.unchanged;
    let reason = mass_change_reason(existing.len(), matched, plan.updates.len(), plan.inserts.len());
    if let Some(r) = &reason {
        if commit && !(opts.confirmed && opts.expected_hash.is_some()) {
            tx.rollback().await?;
            let mut p = base;
            p.ok = false;
            p.confirm_reason = r.clone();
            p.message = format!(
                "{r} Cần người xác nhận: mở Cài đặt → Nguồn dữ liệu → Đồng bộ app, xem trước, tick xác nhận rồi bấm Đồng bộ app. Chưa ghi gì."
            );
            return Ok(p);
        }
    }

    // Nhóm: so tên không phân biệt hoa thường; chưa có thì tạo.
    let load_groups = |rows: Vec<(Uuid, String)>| -> HashMap<String, Uuid> {
        rows.into_iter().map(|(id, name)| (key(&name), id)).collect()
    };
    let group_rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM equipment_groups")
        .fetch_all(&mut *tx)
        .await?;
    let mut groups = load_groups(group_rows);
    let mut wanted: Vec<String> = Vec::new();
    let mut wanted_keys: HashSet<String> = HashSet::new();
    let mut want = |g: &str| {
        let k = key(g);
        if !groups.contains_key(&k) && wanted_keys.insert(k) {
            wanted.push(g.to_string());
        }
    };
    for &i in &plan.inserts {
        want(&parsed.rows[i].group);
    }
    for (i, changes) in &plan.updates {
        if changes.iter().any(|c| c.key == "group") {
            want(&parsed.rows[*i].group);
        }
    }
    if !wanted.is_empty() {
        sqlx::query("INSERT INTO equipment_groups (name) SELECT UNNEST($1::text[]) ON CONFLICT (name) DO NOTHING")
            .bind(&wanted)
            .execute(&mut *tx)
            .await?;
        let group_rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, name FROM equipment_groups")
            .fetch_all(&mut *tx)
            .await?;
        groups = load_groups(group_rows);
    }
    let group_id = |g: &str| -> Result<Uuid, SyncError> {
        groups
            .get(&key(g))
            .copied()
            .ok_or_else(|| SyncError::Blocked(format!("Không tạo được nhóm thiết bị \"{g}\"")))
    };

    // --- Thiết bị mới ---
    let mut new_items: Vec<SyncLine> = Vec::new();
    if !plan.inserts.is_empty() {
        let mut codes = Vec::new();
        let mut names = Vec::new();
        let mut group_ids = Vec::new();
        let mut locations = Vec::new();
        let mut model_codes = Vec::new();
        let mut type_labels = Vec::new();
        let mut device_codes = Vec::new();
        let mut freq_labels = Vec::new();
        let mut freq_months: Vec<Option<i32>> = Vec::new();
        for &i in &plan.inserts {
            let r = &parsed.rows[i];
            let (label, months) = r.frequency.label_and_months();
            codes.push(r.code.clone());
            names.push(r.name.clone());
            group_ids.push(group_id(&r.group)?);
            locations.push(r.location.clone());
            model_codes.push(r.model_code.clone());
            type_labels.push(r.type_label.clone());
            device_codes.push(r.device_code.clone());
            new_items.push(SyncLine { code: r.code.clone(), text: format!("{} · {} · tần suất: {label}", r.name, r.group) });
            freq_labels.push(label);
            freq_months.push(months);
        }
        let created: Vec<(Uuid, String)> = sqlx::query_as(
            "INSERT INTO equipment \
                 (code, name, group_id, location, model_code, type_label, device_code, frequency_label, frequency_months) \
             SELECT code, name, group_id, location, model_code, type_label, device_code, frequency_label, frequency_months \
             FROM UNNEST($1::text[], $2::text[], $3::uuid[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[], $9::int4[]) \
                 AS t(code, name, group_id, location, model_code, type_label, device_code, frequency_label, frequency_months) \
             RETURNING id, code",
        )
        .bind(&codes)
        .bind(&names)
        .bind(&group_ids)
        .bind(&locations)
        .bind(&model_codes)
        .bind(&type_labels)
        .bind(&device_codes)
        .bind(&freq_labels)
        .bind(&freq_months)
        .fetch_all(&mut *tx)
        .await?;
        let made: HashMap<String, Uuid> = created.into_iter().map(|(id, code)| (key(&code), id)).collect();

        let mut ids = Vec::new();
        let mut sums = Vec::new();
        let mut after = Vec::new();
        for &i in &plan.inserts {
            let r = &parsed.rows[i];
            let Some(&id) = made.get(&key(&r.code)) else { continue };
            let (label, _) = r.frequency.label_and_months();
            ids.push(id);
            sums.push(format!("Đồng bộ Google Sheet: thêm thiết bị {} ({})", r.code, r.name));
            after.push(Some(json!({
                "code": r.code, "name": r.name, "group": r.group, "location": r.location,
                "model_code": r.model_code, "type_label": r.type_label, "device_code": r.device_code,
                "frequency": label,
            })));
        }
        let before = vec![None; ids.len()];
        hist.push(("CREATE", ids, sums, before, after));
    }

    // --- Thiết bị đã có: sheet thắng với tên, nhóm, loại, vị trí. Tần suất không bị đụng tới. ---
    let mut change_items: Vec<SyncChange> = Vec::new();
    if !plan.updates.is_empty() {
        let mut ids = Vec::new();
        let mut names = Vec::new();
        let mut group_ids = Vec::new();
        let mut type_labels = Vec::new();
        let mut locations = Vec::new();
        let mut device_codes = Vec::new();
        let mut model_codes = Vec::new();
        let mut h_sums = Vec::new();
        let mut h_before = Vec::new();
        let mut h_after = Vec::new();
        for (i, changes) in &plan.updates {
            let r = &parsed.rows[*i];
            let Some(&id) = id_of.get(&key(&r.code)) else { continue };
            ids.push(id);
            names.push(r.name.clone());
            group_ids.push(group_id(&r.group)?);
            type_labels.push(r.type_label.clone());
            locations.push(r.location.clone());
            device_codes.push(r.device_code.clone());
            model_codes.push(r.model_code.clone());

            let fields = changes.iter().map(|c| c.field).collect::<Vec<_>>().join(", ");
            let mut before = serde_json::Map::new();
            let mut after = serde_json::Map::new();
            before.insert("code".into(), json!(r.code));
            after.insert("code".into(), json!(r.code));
            for c in changes {
                before.insert(c.key.into(), json!(c.before));
                after.insert(c.key.into(), json!(c.after));
            }
            h_sums.push(format!("Đồng bộ Google Sheet: sửa thiết bị {} ({fields})", r.code));
            h_before.push(Some(Value::Object(before)));
            h_after.push(Some(Value::Object(after)));
            change_items.push(SyncChange { code: r.code.clone(), fields, detail: change_detail(changes) });
        }
        sqlx::query(
            "UPDATE equipment e \
             SET name = t.name, group_id = t.group_id, type_label = t.type_label, location = t.location, \
                 device_code = COALESCE(t.device_code, e.device_code), \
                 model_code = COALESCE(t.model_code, e.model_code) \
             FROM UNNEST($1::uuid[], $2::text[], $3::uuid[], $4::text[], $5::text[], $6::text[], $7::text[]) \
                  AS t(id, name, group_id, type_label, location, device_code, model_code) \
             WHERE e.id = t.id AND e.deleted_at IS NULL",
        )
        .bind(&ids)
        .bind(&names)
        .bind(&group_ids)
        .bind(&type_labels)
        .bind(&locations)
        .bind(&device_codes)
        .bind(&model_codes)
        .execute(&mut *tx)
        .await?;
        hist.push(("UPDATE", ids, h_sums, h_before, h_after));
    }

    let inserted = plan.inserts.len();
    let updated = plan.updates.len();
    let mut all_issues = parsed.issues.clone();
    all_issues.extend(plan.issues.iter().cloned());

    finish(tx, commit).await?;
    if commit {
        let mut mtx = pool.begin().await?;
        for (action, ids, sums, before, after) in hist {
            insert_history(&mut mtx, actor, action, ids, sums, before, after).await?;
        }
        log_import(
            &mut mtx,
            actor,
            src,
            format!(
                "Đồng bộ danh sách thiết bị từ Google Sheet «{}»: thêm {inserted}, sửa {updated}, giữ nguyên {}",
                src.label, plan.unchanged
            ),
            json!({
                "inserted": inserted, "updated": updated, "unchanged": plan.unchanged,
                "not_in_sheet": plan.not_in_sheet.len(), "error_rows": count(&all_issues, Severity::Error),
                "skipped_hidden": plan.skipped_hidden,
            }),
        )
        .await?;
        save_column_map(&mut mtx, src, &parsed.mapping).await?;
        mtx.commit().await?;
        drop(writer);
        // C2 (a): bản sao tra cứu ở database khác cập nhật ngay (lỗi thì chờ, tự thử lại: C3 a)
        if inserted + updated > 0 {
            lookup::after_equipment_write(pool).await;
        }
    }

    let (issues, issues_truncated) = issue_dtos(&all_issues);
    let not_in_sheet_total = plan.not_in_sheet.len();
    let hidden_note = if plan.skipped_hidden > 0 {
        format!(", bỏ qua {} thiết bị đang ẩn", plan.skipped_hidden)
    } else {
        String::new()
    };
    let message = if commit {
        format!("Đã đồng bộ: thêm {inserted} thiết bị, sửa {updated}, giữ nguyên {}{hidden_note}.", plan.unchanged)
    } else {
        format!("Sẽ thêm {inserted} thiết bị, sửa {updated}, giữ nguyên {}{hidden_note}. Chưa lưu gì.", plan.unchanged)
    };
    Ok(SyncPreview {
        message,
        new_rows: inserted,
        updated_rows: updated,
        unchanged_rows: plan.unchanged,
        error_rows: count(&all_issues, Severity::Error),
        new_items: new_items.into_iter().take(MAX_LIST).collect(),
        changes: change_items.into_iter().take(MAX_LIST).collect(),
        not_in_sheet: plan.not_in_sheet.into_iter().take(MAX_LIST).collect(),
        not_in_sheet_total,
        issues,
        issues_truncated,
        skipped_hidden: plan.skipped_hidden,
        confirm_reason: reason.unwrap_or_default(),
        ..base
    })
}

// ---------------------------------------------------------------------------
// Lịch sử bảo trì
// ---------------------------------------------------------------------------

async fn sync_maintenance(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    commit: bool,
    ma: &BangMa,
) -> Result<SyncPreview, SyncError> {
    let parsed = parse_maintenance(rows, src.header_row, ma).map_err(SyncError::Blocked)?;
    let base = base_preview(&Base {
        src,
        mapping: &parsed.mapping,
        unsaved: &parsed.unsaved,
        issues: &parsed.issues,
        total_rows: parsed.total_rows,
        blank_rows: parsed.blank_rows,
        commit,
    });
    if parsed.rows.is_empty() {
        return Ok(nothing_to_sync(base, "lịch sử bảo trì"));
    }

    let writer = if commit { Some(routing::writer_with(BAO_TRI, pool).map_err(SyncError::Blocked)?) } else { None };
    let data_pool = routing::pool_or(BAO_TRI, pool);
    let mut tx = data_pool.begin().await?;
    lock(&mut tx, SyncTarget::MaintenanceLog).await?;
    let fps: Vec<String> = parsed.rows.iter().map(|r| r.fingerprint.clone()).collect();
    let existing: Vec<(String,)> =
        sqlx::query_as("SELECT fingerprint FROM maintenance_log_entries WHERE fingerprint = ANY($1)")
            .bind(&fps)
            .fetch_all(&mut *tx)
            .await?;
    let existing: HashSet<String> = existing.into_iter().map(|(f,)| f).collect();
    let plan = plan_maintenance(&existing, &parsed.rows);

    let mut inserted: u64 = 0;
    for chunk in plan.inserts.chunks(500) {
        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO maintenance_log_entries \
             (equipment_code, performed_on, sheet_group, sheet_type, sheet_name, sheet_location, \
              form, content, image_ref, performed_by, helper, note, fingerprint, source_id) ",
        );
        qb.push_values(chunk.iter().map(|&i| &parsed.rows[i]), |mut b, r| {
            b.push_bind(r.code.clone())
                .push_bind(r.date)
                .push_bind(r.group.clone())
                .push_bind(r.type_label.clone())
                .push_bind(r.name.clone())
                .push_bind(r.location.clone())
                .push_bind(r.form.clone())
                .push_bind(r.content.clone())
                .push_bind(r.image.clone())
                .push_bind(r.performed_by.clone())
                .push_bind(r.helper.clone())
                .push_bind(r.note.clone())
                .push_bind(r.fingerprint.clone())
                .push_bind(src.id);
        });
        qb.push(" ON CONFLICT (fingerprint) DO NOTHING");
        inserted += qb.build().execute(&mut *tx).await?.rows_affected();
    }

    let known = known_codes(&mut tx).await?;
    let (unknown, unknown_total) = unknown_dto(unknown_ids(
        &known,
        parsed.rows.iter().map(|r| (r.code.as_str(), r.name.as_deref(), r.location.as_deref())),
    ));

    finish(tx, commit).await?;
    if commit {
        let mut mtx = pool.begin().await?;
        log_import(
            &mut mtx,
            actor,
            src,
            format!(
                "Đồng bộ lịch sử bảo trì từ Google Sheet «{}»: thêm {inserted}, đã có {}, ID chưa có thiết bị: {unknown_total}",
                src.label, plan.unchanged
            ),
            json!({ "inserted": inserted, "unchanged": plan.unchanged, "unknown_ids": unknown_total }),
        )
        .await?;
        save_column_map(&mut mtx, src, &parsed.mapping).await?;
        mtx.commit().await?;
        drop(writer);
    }

    let message = if commit {
        format!("Đã đồng bộ: thêm {inserted} dòng lịch sử bảo trì, {} dòng đã có.", plan.unchanged)
    } else {
        format!("Sẽ thêm {inserted} dòng lịch sử bảo trì, {} dòng đã có. Chưa lưu gì.", plan.unchanged)
    };
    Ok(SyncPreview {
        message,
        new_rows: inserted as usize,
        unchanged_rows: plan.unchanged,
        unknown_ids: unknown,
        unknown_total,
        ..base
    })
}

// ---------------------------------------------------------------------------
// Sửa chữa
// ---------------------------------------------------------------------------

fn progress_fields(old: &RepairProgress, new: &RepairProgress) -> String {
    let mut v = Vec::new();
    if old.started != new.started {
        v.push("ngày bắt đầu");
    }
    if old.completed != new.completed {
        v.push("ngày hoàn thành");
    }
    if old.cause != new.cause {
        v.push("nguyên nhân");
    }
    if old.solution != new.solution {
        v.push("phương án");
    }
    if old.status_after != new.status_after {
        v.push("tình trạng sau sửa chữa");
    }
    v.join(", ")
}

async fn sync_repairs(
    pool: &PgPool,
    actor: Uuid,
    src: &SheetSourceRow,
    rows: &[Vec<String>],
    commit: bool,
    ma: &BangMa,
) -> Result<SyncPreview, SyncError> {
    let parsed = parse_repairs(rows, src.header_row, ma).map_err(SyncError::Blocked)?;
    let base = base_preview(&Base {
        src,
        mapping: &parsed.mapping,
        unsaved: &parsed.unsaved,
        issues: &parsed.issues,
        total_rows: parsed.total_rows,
        blank_rows: parsed.blank_rows,
        commit,
    });
    if parsed.rows.is_empty() {
        return Ok(nothing_to_sync(base, "sửa chữa"));
    }

    let writer = if commit { Some(routing::writer_with(SUA_CHUA, pool).map_err(SyncError::Blocked)?) } else { None };
    let data_pool = routing::pool_or(SUA_CHUA, pool);
    let mut tx = data_pool.begin().await?;
    lock(&mut tx, SyncTarget::RepairLog).await?;
    let fps: Vec<String> = parsed.rows.iter().map(|r| r.fingerprint.clone()).collect();
    type ExRow = (
        String,
        Option<chrono::NaiveDate>,
        Option<chrono::NaiveDate>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let ex_rows: Vec<ExRow> = sqlx::query_as(
        "SELECT fingerprint, started_on, completed_on, cause, solution, status_after \
         FROM repair_log_entries WHERE fingerprint = ANY($1)",
    )
    .bind(&fps)
    .fetch_all(&mut *tx)
    .await?;
    let existing: HashMap<String, RepairProgress> = ex_rows
        .into_iter()
        .map(|(fp, started, completed, cause, solution, status_after)| {
            (fp, RepairProgress { started, completed, cause, solution, status_after })
        })
        .collect();
    let plan = plan_repairs(&existing, &parsed.rows);

    let mut inserted: u64 = 0;
    for chunk in plan.inserts.chunks(500) {
        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO repair_log_entries \
             (equipment_code, recorded_on, started_on, completed_on, title, location, status, cause, solution, \
              status_after, entered_by, helper, note, fingerprint, source_id) ",
        );
        qb.push_values(chunk.iter().map(|&i| &parsed.rows[i]), |mut b, r| {
            b.push_bind(r.code.clone())
                .push_bind(r.recorded)
                .push_bind(r.started)
                .push_bind(r.completed)
                .push_bind(r.name.clone())
                .push_bind(r.location.clone())
                .push_bind(r.status.clone())
                .push_bind(r.cause.clone())
                .push_bind(r.solution.clone())
                .push_bind(r.status_after.clone())
                .push_bind(r.entered_by.clone())
                .push_bind(r.helper.clone())
                .push_bind(r.note.clone())
                .push_bind(r.fingerprint.clone())
                .push_bind(src.id);
        });
        qb.push(" ON CONFLICT (fingerprint) DO NOTHING");
        inserted += qb.build().execute(&mut *tx).await?.rows_affected();
    }

    // Dòng đã có: chỉ cập nhật các cột tiến độ (B, C, H, I, J). Các cột khác giữ như lúc nhập lần đầu.
    if !plan.updates.is_empty() {
        // One statement for all rows (a per-row loop costs ~70 ms each on a remote DB: 1,000 rows = 70 s).
        let (mut fps, mut st, mut co, mut ca, mut so, mut sa) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        for &i in &plan.updates {
            let r = &parsed.rows[i];
            fps.push(r.fingerprint.clone());
            st.push(r.started);
            co.push(r.completed);
            ca.push(r.cause.clone());
            so.push(r.solution.clone());
            sa.push(r.status_after.clone());
        }
        sqlx::query(
            "UPDATE repair_log_entries r \
             SET started_on = t.started_on, completed_on = t.completed_on, cause = t.cause, \
                 solution = t.solution, status_after = t.status_after \
             FROM UNNEST($1::text[], $2::date[], $3::date[], $4::text[], $5::text[], $6::text[]) \
                  AS t(fingerprint, started_on, completed_on, cause, solution, status_after) \
             WHERE r.fingerprint = t.fingerprint",
        )
        .bind(&fps)
        .bind(&st)
        .bind(&co)
        .bind(&ca)
        .bind(&so)
        .bind(&sa)
        .execute(&mut *tx)
        .await?;
    }
    let mut changes: Vec<SyncChange> = Vec::new();
    for &i in &plan.updates {
        let r = &parsed.rows[i];
        let fields = existing.get(&r.fingerprint).map(|old| progress_fields(old, &r.progress())).unwrap_or_default();
        changes.push(SyncChange {
            code: r.code.clone().unwrap_or_else(|| "(không có ID)".to_string()),
            fields,
            detail: r.name.clone(),
        });
    }

    let known = known_codes(&mut tx).await?;
    let (unknown, unknown_total) = unknown_dto(unknown_ids(
        &known,
        parsed
            .rows
            .iter()
            .filter_map(|r| r.code.as_deref().map(|c| (c, Some(r.name.as_str()), r.location.as_deref()))),
    ));

    let updated = plan.updates.len();
    finish(tx, commit).await?;
    if commit {
        let mut mtx = pool.begin().await?;
        log_import(
            &mut mtx,
            actor,
            src,
            format!(
                "Đồng bộ sửa chữa từ Google Sheet «{}»: thêm {inserted}, cập nhật tiến độ {updated}, không đổi {}, ID chưa có thiết bị: {unknown_total}",
                src.label, plan.unchanged
            ),
            json!({ "inserted": inserted, "updated": updated, "unchanged": plan.unchanged, "unknown_ids": unknown_total }),
        )
        .await?;
        save_column_map(&mut mtx, src, &parsed.mapping).await?;
        mtx.commit().await?;
        drop(writer);
    }

    let message = if commit {
        format!("Đã đồng bộ: thêm {inserted} dòng sửa chữa, cập nhật tiến độ {updated}, không đổi {}.", plan.unchanged)
    } else {
        format!("Sẽ thêm {inserted} dòng sửa chữa, cập nhật tiến độ {updated}, không đổi {}. Chưa lưu gì.", plan.unchanged)
    };
    Ok(SyncPreview {
        message,
        new_rows: inserted as usize,
        updated_rows: updated,
        unchanged_rows: plan.unchanged,
        changes: changes.into_iter().take(MAX_LIST).collect(),
        unknown_ids: unknown,
        unknown_total,
        ..base
    })
}
