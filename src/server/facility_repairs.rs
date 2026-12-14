//! Sửa chữa cơ sở: logic yêu cầu sửa thiết bị. Mọi thay đổi chạy trong một giao dịch, ghi dòng thời gian của yêu cầu
//! (`facility_repair_events`) và nhật ký thay đổi chung (`maintenance_history`).
//! "Nhận sửa" là một câu UPDATE có điều kiện `status = 'OPEN'`, nên hai người bấm cùng lúc chỉ một người nhận được.

use std::fmt;

use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder};

use crate::api::facility_repairs::*;

#[derive(Debug)]
pub enum RepairError {
    Invalid(String),
    Db(sqlx::Error),
}

impl fmt::Display for RepairError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepairError::Invalid(m) => write!(f, "{m}"),
            RepairError::Db(e) => write!(f, "Lỗi database: {e}"),
        }
    }
}

impl From<sqlx::Error> for RepairError {
    fn from(e: sqlx::Error) -> Self {
        RepairError::Db(e)
    }
}

fn invalid<T>(m: impl Into<String>) -> Result<T, RepairError> {
    Err(RepairError::Invalid(m.into()))
}

fn parse_id(raw: &str) -> Result<Uuid, RepairError> {
    Uuid::parse_str(raw.trim()).or_else(|_| invalid("Mã không hợp lệ"))
}

/// Định dạng giờ Việt Nam trong SQL.
const TS: &str = "'DD/MM HH24:MI'";
const TZ: &str = "'Asia/Ho_Chi_Minh'";

fn clean_text(raw: &str, max: usize, what: &str, required: bool) -> Result<Option<String>, RepairError> {
    let t = raw.trim();
    if t.is_empty() {
        return if required { invalid(format!("Nhập {what}.")) } else { Ok(None) };
    }
    if t.chars().count() > max {
        return invalid(format!("{what} dài quá {max} ký tự."));
    }
    Ok(Some(t.to_string()))
}

async fn log(conn: &mut PgConnection, actor: Uuid, repair: Uuid, action: &str, summary: String, before: Value, after: Value) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'facility_repair', $2, $3, $4, $5, $6)",
    )
    .bind(actor)
    .bind(repair)
    .bind(action)
    .bind(summary)
    .bind(Some(before))
    .bind(Some(after))
    .execute(conn)
    .await?;
    Ok(())
}

async fn event(conn: &mut PgConnection, repair: Uuid, user: Uuid, kind: &str, note: Option<&str>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO facility_repair_events (repair_id, user_id, kind, note) VALUES ($1, $2, $3, $4)")
        .bind(repair)
        .bind(user)
        .bind(kind)
        .bind(note)
        .execute(conn)
        .await?;
    Ok(())
}

fn like_pattern(raw: &str) -> String {
    let escaped: String = raw.trim().chars().flat_map(|c| if matches!(c, '%' | '_' | '\\') { vec!['\\', c] } else { vec![c] }).collect();
    format!("%{escaped}%")
}

pub async fn groups(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM equipment_groups ORDER BY name").fetch_all(pool).await
}

pub async fn search_devices(pool: &PgPool, query: &str) -> Result<Vec<DeviceHit>, sqlx::Error> {
    let q = query.trim();
    if q.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let pattern = like_pattern(q);
    let rows: Vec<(Uuid, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT e.id, e.code, e.name, g.name, e.location FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL AND (e.code ILIKE $1 ESCAPE '\\' OR e.name ILIKE $1 ESCAPE '\\' OR e.device_code ILIKE $1 ESCAPE '\\') \
         ORDER BY (upper(e.code) = upper($2)) DESC, e.code LIMIT 15",
    )
    .bind(&pattern)
    .bind(q)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(id, code, name, group_name, location)| DeviceHit { id: id.to_string(), code, name, group_name, location }).collect())
}

pub async fn list(pool: &PgPool, f: &RepairFilter) -> Result<RepairRows, sqlx::Error> {
    let page_size = f.page_size.clamp(10, 100);
    let status_sql = |qb: &mut QueryBuilder<Postgres>| match f.status.as_str() {
        STATUS_IN_PROGRESS => {
            qb.push(" AND r.status = 'IN_PROGRESS'");
        }
        FILTER_DONE_TODAY => {
            qb.push(format!(
                " AND r.status = 'DONE' AND (r.done_at AT TIME ZONE {TZ})::date = (now() AT TIME ZONE {TZ})::date"
            ));
        }
        _ => {
            qb.push(" AND r.status = 'OPEN'");
        }
    };
    let where_sql = |qb: &mut QueryBuilder<Postgres>| {
        qb.push(" WHERE e.deleted_at IS NULL");
        status_sql(qb);
        if !f.group.trim().is_empty() {
            qb.push(" AND g.name = ").push_bind(f.group.trim().to_string());
        }
        let s = f.search.trim();
        if !s.is_empty() {
            let p = like_pattern(s);
            qb.push(" AND (e.code ILIKE ").push_bind(p.clone()).push(" ESCAPE '\\' OR e.name ILIKE ").push_bind(p.clone());
            qb.push(" ESCAPE '\\' OR e.location ILIKE ").push_bind(p.clone()).push(" ESCAPE '\\' OR r.description ILIKE ").push_bind(p);
            qb.push(" ESCAPE '\\')");
        }
    };
    const FROM: &str = " FROM facility_repairs r JOIN equipment e ON e.id = r.equipment_id JOIN equipment_groups g ON g.id = e.group_id";

    let mut count_qb = QueryBuilder::<Postgres>::new(format!("SELECT count(*){FROM}"));
    where_sql(&mut count_qb);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);

    type Row = (Uuid, Uuid, String, String, String, Option<String>, String, String, String, String, String, Option<Uuid>, Option<String>, Option<String>);
    let mut qb = QueryBuilder::<Postgres>::new(format!(
        "SELECT r.id, e.id, e.code, e.name, g.name, e.location, r.description, r.severity, r.status, \
                COALESCE(ru.full_name, ''), to_char(r.reported_at AT TIME ZONE {TZ}, {TS}), \
                r.claimed_by, cu.full_name, to_char(r.claimed_at AT TIME ZONE {TZ}, {TS}){FROM} \
         JOIN users ru ON ru.id = r.reported_by LEFT JOIN users cu ON cu.id = r.claimed_by"
    ));
    where_sql(&mut qb);
    // Ngưng hoạt động lên trước, rồi yêu cầu cũ nhất trước (không để thiết bị chờ lâu bị bỏ quên); danh sách "đã xong" thì mới nhất trước
    if f.status == FILTER_DONE_TODAY {
        qb.push(" ORDER BY r.done_at DESC, r.id");
    } else {
        qb.push(" ORDER BY (r.severity = 'STOPPED') DESC, r.reported_at ASC, r.id");
    }
    qb.push(" LIMIT ").push_bind(page_size).push(" OFFSET ").push_bind((page - 1) * page_size);
    let rows: Vec<Row> = qb.build_query_as().fetch_all(pool).await?;

    let counts: (i64, i64, i64) = sqlx::query_as(&format!(
        "SELECT count(*) FILTER (WHERE r.status = 'OPEN'), count(*) FILTER (WHERE r.status = 'IN_PROGRESS'), \
                count(*) FILTER (WHERE r.status = 'DONE' AND (r.done_at AT TIME ZONE {TZ})::date = (now() AT TIME ZONE {TZ})::date) \
         FROM facility_repairs r JOIN equipment e ON e.id = r.equipment_id WHERE e.deleted_at IS NULL \
           AND (r.status <> 'DONE' OR r.done_at >= now() - interval '2 days')"
    ))
    .fetch_one(pool)
    .await?;

    Ok(RepairRows {
        items: rows
            .into_iter()
            .map(|(id, equipment_id, code, name, group_name, location, description, severity, status, reported_by_name, reported_at, claimed_by, claimed_by_name, claimed_at)| RepairItem {
                id: id.to_string(),
                equipment_id: equipment_id.to_string(),
                code,
                name,
                group_name,
                location,
                description,
                severity,
                status,
                reported_by_name,
                reported_at,
                claimed_by_id: claimed_by.map(|u| u.to_string()),
                claimed_by_name,
                claimed_at,
            })
            .collect(),
        total,
        page,
        page_size,
        counts: RepairCounts { open: counts.0, in_progress: counts.1, done_today: counts.2 },
        me_id: String::new(),
        me_is_admin: false,
        me_can_edit: false,
    })
}

pub async fn detail(pool: &PgPool, id: &str) -> Result<Option<RepairDetail>, sqlx::Error> {
    let Ok(rid) = Uuid::parse_str(id.trim()) else { return Ok(None) };
    type Row = (Uuid, String, String, String, Option<String>, Option<String>, Option<String>, Option<String>, String, Option<String>);
    let row: Option<Row> = sqlx::query_as(
        "SELECT r.id, e.code, e.name, g.name, e.location, e.model_code, e.type_label, e.device_code, e.frequency_label, r.resolution \
         FROM facility_repairs r JOIN equipment e ON e.id = r.equipment_id JOIN equipment_groups g ON g.id = e.group_id WHERE r.id = $1",
    )
    .bind(rid)
    .fetch_optional(pool)
    .await?;
    let Some((id, code, name, group_name, location, model_code, type_label, device_code, frequency_label, resolution)) = row else {
        return Ok(None);
    };
    let last_maintenance: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT to_char(performed_on, 'DD/MM/YYYY'), form FROM maintenance_log_entries \
         WHERE upper(equipment_code) = upper($1) ORDER BY performed_on DESC, created_at DESC LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(pool)
    .await?;
    let last_repair: Option<(String, String)> = sqlx::query_as(
        "SELECT to_char(recorded_on, 'DD/MM/YYYY'), title FROM repair_log_entries \
         WHERE upper(equipment_code) = upper($1) ORDER BY recorded_on DESC, created_at DESC LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(pool)
    .await?;
    let events: Vec<(String, String, Option<String>, String)> = sqlx::query_as(&format!(
        "SELECT ev.kind, u.full_name, ev.note, to_char(ev.created_at AT TIME ZONE {TZ}, {TS}) \
         FROM facility_repair_events ev JOIN users u ON u.id = ev.user_id WHERE ev.repair_id = $1 ORDER BY ev.created_at, ev.id"
    ))
    .bind(id)
    .fetch_all(pool)
    .await?;
    let join = |date: String, text: Option<String>| match text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
        Some(t) => format!("{date} · {t}"),
        None => date,
    };
    Ok(Some(RepairDetail {
        id: id.to_string(),
        code,
        name,
        group_name,
        location,
        model_code,
        type_label,
        device_code,
        frequency_label,
        last_maintenance: last_maintenance.map(|(d, f)| join(d, f)),
        last_repair: last_repair.map(|(d, t)| join(d, Some(t))),
        resolution,
        events: events.into_iter().map(|(kind, user_name, note, at)| RepairEvent { kind, user_name, note, at }).collect(),
    }))
}

/// Báo hỏng. Trả về (thông báo, id yêu cầu).
pub async fn report(pool: &PgPool, actor: Uuid, equipment_id: &str, description: &str, severity: &str) -> Result<(String, String), RepairError> {
    let eid = parse_id(equipment_id)?;
    let description = clean_text(description, 1000, "Mô tả sự cố", true)?.unwrap_or_default();
    if severity != SEVERITY_USABLE && severity != SEVERITY_STOPPED {
        return invalid("Chọn mức độ: vẫn dùng được hoặc ngưng hoạt động.");
    }
    let mut tx = pool.begin().await?;
    let dev: Option<(String, String)> = sqlx::query_as("SELECT code, name FROM equipment WHERE id = $1 AND deleted_at IS NULL FOR SHARE").bind(eid).fetch_optional(&mut *tx).await?;
    let Some((code, name)) = dev else { return invalid("Không tìm thấy thiết bị (có thể đã bị ẩn).") };
    let inserted: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO facility_repairs (equipment_id, description, severity, reported_by) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(eid)
    .bind(&description)
    .bind(severity)
    .bind(actor)
    .fetch_one(&mut *tx)
    .await;
    let rid = match inserted {
        Ok(id) => id,
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("facility_repairs_one_active_key") => {
            return invalid(format!("{code} đã có yêu cầu sửa đang xử lý. Mở yêu cầu đó để ghi chú thêm."));
        }
        Err(e) => return Err(e.into()),
    };
    event(&mut tx, rid, actor, "REPORT", Some(&description)).await?;
    log(
        &mut tx,
        actor,
        rid,
        "CREATE",
        format!("Báo hỏng {code} ({name}): {description}"),
        json!({}),
        json!({ "equipment_code": code, "severity": severity, "status": STATUS_OPEN }),
    )
    .await?;
    tx.commit().await?;
    Ok((format!("Đã báo hỏng {code}"), rid.to_string()))
}

struct Locked {
    status: String,
    claimed_by: Option<Uuid>,
    code: String,
    claimer_name: Option<String>,
}

async fn lock(conn: &mut PgConnection, rid: Uuid) -> Result<Locked, RepairError> {
    let row: Option<(String, Option<Uuid>, String, Option<String>)> = sqlx::query_as(
        "SELECT r.status, r.claimed_by, e.code, (SELECT full_name FROM users WHERE id = r.claimed_by) \
         FROM facility_repairs r JOIN equipment e ON e.id = r.equipment_id WHERE r.id = $1 FOR UPDATE OF r",
    )
    .bind(rid)
    .fetch_optional(conn)
    .await?;
    match row {
        Some((status, claimed_by, code, claimer_name)) => Ok(Locked { status, claimed_by, code, claimer_name }),
        None => invalid("Không tìm thấy yêu cầu sửa."),
    }
}

/// Nhận sửa: lưu người nhận và giờ nhận. Đã có người nhận thì báo rõ ai nhận.
pub async fn claim(pool: &PgPool, actor: Uuid, id: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let mut tx = pool.begin().await?;
    let l = lock(&mut tx, rid).await?;
    match l.status.as_str() {
        STATUS_OPEN => {}
        STATUS_IN_PROGRESS => {
            let who = l.claimer_name.unwrap_or_else(|| "người khác".to_string());
            return invalid(if l.claimed_by == Some(actor) { format!("Bạn đã nhận sửa {} rồi.", l.code) } else { format!("{who} đã nhận sửa {} trước bạn.", l.code) });
        }
        _ => return invalid(format!("Yêu cầu sửa {} đã xong.", l.code)),
    }
    sqlx::query("UPDATE facility_repairs SET status = 'IN_PROGRESS', claimed_by = $2, claimed_at = now() WHERE id = $1 AND status = 'OPEN'")
        .bind(rid)
        .bind(actor)
        .execute(&mut *tx)
        .await?;
    event(&mut tx, rid, actor, "CLAIM", None).await?;
    log(&mut tx, actor, rid, "UPDATE", format!("Nhận sửa {}", l.code), json!({ "status": STATUS_OPEN }), json!({ "status": STATUS_IN_PROGRESS, "claimed_by": actor.to_string() })).await?;
    tx.commit().await?;
    Ok((format!("Đã nhận sửa {}", l.code), rid.to_string()))
}

fn must_be_owner(l: &Locked, actor: Uuid, is_admin: bool, what: &str) -> Result<(), RepairError> {
    if l.claimed_by == Some(actor) || is_admin {
        Ok(())
    } else {
        let who = l.claimer_name.clone().unwrap_or_else(|| "người đã nhận".to_string());
        invalid(format!("Chỉ {who} hoặc Admin mới {what} được."))
    }
}

/// Trả lại hàng đợi: chỉ người đã nhận hoặc Admin.
pub async fn release(pool: &PgPool, actor: Uuid, is_admin: bool, id: &str, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, 1000, "Ghi chú", false)?;
    let mut tx = pool.begin().await?;
    let l = lock(&mut tx, rid).await?;
    if l.status != STATUS_IN_PROGRESS {
        return invalid("Chỉ trả lại được yêu cầu đang sửa.");
    }
    must_be_owner(&l, actor, is_admin, "trả lại hàng đợi")?;
    sqlx::query("UPDATE facility_repairs SET status = 'OPEN', claimed_by = NULL, claimed_at = NULL WHERE id = $1").bind(rid).execute(&mut *tx).await?;
    event(&mut tx, rid, actor, "RELEASE", note.as_deref()).await?;
    log(&mut tx, actor, rid, "UPDATE", format!("Trả lại hàng đợi {}", l.code), json!({ "status": STATUS_IN_PROGRESS }), json!({ "status": STATUS_OPEN })).await?;
    tx.commit().await?;
    Ok((format!("Đã trả {} về hàng đợi", l.code), rid.to_string()))
}

/// Hoàn tất sửa: chỉ người đã nhận hoặc Admin.
pub async fn complete(pool: &PgPool, actor: Uuid, is_admin: bool, id: &str, resolution: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let resolution = clean_text(resolution, 1000, "Cách xử lý", false)?;
    let mut tx = pool.begin().await?;
    let l = lock(&mut tx, rid).await?;
    if l.status != STATUS_IN_PROGRESS {
        return invalid("Chỉ hoàn tất được yêu cầu đang sửa.");
    }
    must_be_owner(&l, actor, is_admin, "hoàn tất")?;
    sqlx::query("UPDATE facility_repairs SET status = 'DONE', done_by = $2, done_at = now(), resolution = $3 WHERE id = $1")
        .bind(rid)
        .bind(actor)
        .bind(&resolution)
        .execute(&mut *tx)
        .await?;
    event(&mut tx, rid, actor, "DONE", resolution.as_deref()).await?;
    log(&mut tx, actor, rid, "UPDATE", format!("Hoàn tất sửa {}", l.code), json!({ "status": STATUS_IN_PROGRESS }), json!({ "status": STATUS_DONE, "resolution": resolution })).await?;
    tx.commit().await?;
    Ok((format!("Đã hoàn tất sửa {}", l.code), rid.to_string()))
}

/// Ghi chú: yêu cầu đang chờ thì EDITOR nào cũng ghi; đang sửa thì chỉ người đã nhận hoặc Admin; đã xong thì không ghi thêm.
pub async fn add_note(pool: &PgPool, actor: Uuid, is_admin: bool, id: &str, note: &str) -> Result<(String, String), RepairError> {
    let rid = parse_id(id)?;
    let note = clean_text(note, 1000, "Ghi chú", true)?.unwrap_or_default();
    let mut tx = pool.begin().await?;
    let l = lock(&mut tx, rid).await?;
    match l.status.as_str() {
        STATUS_OPEN => {}
        STATUS_IN_PROGRESS => must_be_owner(&l, actor, is_admin, "ghi chú")?,
        _ => return invalid("Yêu cầu đã xong, không ghi chú thêm được."),
    }
    event(&mut tx, rid, actor, "NOTE", Some(&note)).await?;
    log(&mut tx, actor, rid, "UPDATE", format!("Ghi chú xử lý {}: {note}", l.code), json!({}), json!({ "note": note })).await?;
    tx.commit().await?;
    Ok(("Đã lưu ghi chú".to_string(), rid.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_pattern_escapes_wildcards() {
        assert_eq!(like_pattern(" a%b_c\\ "), "%a\\%b\\_c\\\\%");
    }

    #[test]
    fn text_rules() {
        assert!(clean_text("  ", 10, "Mô tả", true).is_err());
        assert_eq!(clean_text("  ", 10, "Ghi chú", false).unwrap(), None);
        assert!(clean_text(&"a".repeat(11), 10, "Ghi chú", false).is_err());
        assert_eq!(clean_text(" ok ", 10, "Ghi chú", true).unwrap().as_deref(), Some("ok"));
    }
}
