//! Phần 2 (khung 2.1): báo cho admin ở dòng nhóm của mục D.
//!
//! - B8 (a): dòng trỏ tới dữ liệu không còn (thiết bị, tài khoản, bộ phận) sau khi gỡ khóa ngoại giữa nhóm. Chỉ báo
//!   danh sách, không tự sửa. Kiểm lúc khởi động và sau mỗi lần chuyển nhóm (cùng lúc với bản sao tra cứu).
//! - E3 (a): lần tự sinh kế hoạch, tự đánh dấu bị bỏ qua vì một database không trả lời (lần sau chạy lại).

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::lookup::{BAO_TRI, PHIEU};
use super::routing;

#[derive(Clone, Copy)]
enum Target {
    User,
    Department,
    Equipment,
}

/// (nhóm, bảng, cột, trỏ tới). Cột chứa mã ẩn (UUID) của nhóm khác; khóa ngoại đã gỡ ở migrations_nhom/<nhóm>/0002.
const LINKS: &[(&str, &str, &str, Target)] = &[
    (BAO_TRI, "maintenance_log_entries", "created_by", Target::User),
    (BAO_TRI, "maintenance_executions", "assignee_id", Target::User),
    (PHIEU, "facility_repairs", "equipment_id", Target::Equipment),
    (PHIEU, "facility_repairs", "reported_by", Target::User),
    (PHIEU, "facility_repairs", "claimed_by", Target::User),
    (PHIEU, "facility_repairs", "done_by", Target::User),
    (PHIEU, "facility_repairs", "confirmed_by", Target::User),
    (PHIEU, "facility_repairs", "scrap_decided_by", Target::User),
    (PHIEU, "facility_repairs", "assigned_by", Target::User),
    (PHIEU, "facility_repairs", "pending_by", Target::User),
    (PHIEU, "facility_repairs", "department_id", Target::Department),
    (PHIEU, "facility_repair_events", "user_id", Target::User),
    (PHIEU, "facility_repair_photos", "uploaded_by", Target::User),
];

static MISMATCH: OnceLock<RwLock<HashMap<String, Vec<String>>>> = OnceLock::new();
static SKIPPED: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();
/// Câu báo của bước sửa dữ liệu chạy sau bản cập nhật nhóm (ví dụ L025: mã bộ phận "KT" của kho CC-DC), theo nhóm.
static NOTES: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();

fn notes_map() -> &'static RwLock<HashMap<String, String>> {
    NOTES.get_or_init(Default::default)
}

/// Câu báo bước sửa dữ liệu sau cập nhật của nhóm (`None` = không có).
pub fn note(code: &str) -> Option<String> {
    notes_map().read().unwrap_or_else(|e| e.into_inner()).get(code).cloned()
}

/// Đặt (`Some`) hoặc xóa (`None`) câu báo bước sửa dữ liệu sau cập nhật của nhóm.
pub fn set_note(code: &str, text: Option<String>) {
    let mut map = notes_map().write().unwrap_or_else(|e| e.into_inner());
    match text {
        Some(t) => {
            map.insert(code.to_string(), t);
        }
        None => {
            map.remove(code);
        }
    }
}

fn mismatch_map() -> &'static RwLock<HashMap<String, Vec<String>>> {
    MISMATCH.get_or_init(Default::default)
}
fn skipped_map() -> &'static RwLock<HashMap<String, String>> {
    SKIPPED.get_or_init(Default::default)
}

/// Câu báo B8 của nhóm (rỗng = không lệch hoặc chưa kiểm).
pub fn mismatches(code: &str) -> Vec<String> {
    mismatch_map().read().unwrap_or_else(|e| e.into_inner()).get(code).cloned().unwrap_or_default()
}

/// Câu báo E3 của nhóm.
pub fn skipped(code: &str) -> Option<String> {
    skipped_map().read().unwrap_or_else(|e| e.into_inner()).get(code).cloned()
}

fn now_text() -> String {
    let vn = chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7");
    chrono::Utc::now().with_timezone(&vn).format("%d/%m/%Y %H:%M").to_string()
}

/// E3 (a): `why` = None khi lần chạy xong bình thường (xóa câu báo).
pub fn set_skipped(code: &str, job: &str, why: Option<String>) {
    let mut map = skipped_map().write().unwrap_or_else(|e| e.into_inner());
    match why {
        Some(w) => {
            map.insert(code.to_string(), format!("{job} lúc {} bị bỏ qua: {w}. Lần sau app tự chạy lại.", now_text()));
        }
        None => {
            map.remove(code);
        }
    }
}

fn target_word(t: Target) -> &'static str {
    match t {
        Target::User => "tài khoản",
        Target::Department => "bộ phận",
        Target::Equipment => "thiết bị",
    }
}

/// Mã ẩn đang dùng ở cột mà không còn ở nơi được trỏ tới. Thiết bị kiểm bằng bản sao (cùng database), tài khoản và
/// bộ phận kiểm ở database chính (C6 a).
async fn orphans(main: &PgPool, pool: &PgPool, table: &str, col: &str, t: Target) -> Result<Vec<Uuid>, sqlx::Error> {
    if let Target::Equipment = t {
        return sqlx::query_scalar(&format!(
            "SELECT DISTINCT x.{col} FROM {table} x WHERE x.{col} IS NOT NULL \
             AND NOT EXISTS (SELECT 1 FROM equipment_lookup e WHERE e.id = x.{col})"
        ))
        .fetch_all(pool)
        .await;
    }
    let used: Vec<Uuid> = sqlx::query_scalar(&format!("SELECT DISTINCT {col} FROM {table} WHERE {col} IS NOT NULL")).fetch_all(pool).await?;
    if used.is_empty() {
        return Ok(Vec::new());
    }
    let there = if let Target::User = t { "users" } else { "departments" };
    let found: Vec<Uuid> = sqlx::query_scalar(&format!("SELECT id FROM {there} WHERE id = ANY($1)")).bind(&used).fetch_all(main).await?;
    Ok(used.into_iter().filter(|u| !found.contains(u)).collect())
}

/// Kiểm lại mọi liên kết (B8 a). Database không trả lời: bỏ qua nhóm đó lần này.
pub async fn check_links(main: &PgPool) {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (code, table, col, t) in LINKS {
        let pool = routing::pool_or(code, main);
        match orphans(main, &pool, table, col, *t).await {
            Ok(ids) if !ids.is_empty() => {
                let sample: Vec<String> = ids.iter().take(5).map(|u| u.simple().to_string()[..8].to_string()).collect();
                out.entry(code.to_string()).or_default().push(format!(
                    "{} mã {} không còn ở bảng {table}, cột {col} (ví dụ: {}{}). App không tự sửa.",
                    ids.len(),
                    target_word(*t),
                    sample.join(", "),
                    if ids.len() > 5 { ", …" } else { "" }
                ));
            }
            Ok(_) => {}
            Err(e) => tracing::warn!("kiểm dữ liệu lệch {table}.{col}: {}", super::probe::error_text(&e)),
        }
    }
    *mismatch_map().write().unwrap_or_else(|e| e.into_inner()) = out;
}
