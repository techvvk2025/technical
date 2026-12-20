//! Phần 2 (khung 2.1): bản sao tra cứu thiết bị (`equipment_lookup`) và đọc tên người từ database chính.
//!
//! Chốt của người dùng (bảng "Phần 2 database", 20/12/2026): B3 (b) kiểm thiết bị bằng bản sao ở database đang ghi ·
//! C1 (a + b) mã ẩn, ID hiển thị, tên, nhóm thiết bị, vị trí · C2 (a) cập nhật ngay khi thiết bị được thêm, sửa ·
//! C3 (a) không cập nhật được thì vẫn lưu ở Danh sách, đánh dấu chờ cập nhật, app tự thử lại · C4 (a) bản sao chỉ ở
//! database có nhóm cần đến · C5 (a) Danh sách thiết bị luôn đúng (bản sao chép lại toàn bộ từ Danh sách) ·
//! C6 (a) tài khoản, bộ phận đọc thẳng database chính · G1 (b) chuyển nhóm xong thì tạo lại bản sao từ Danh sách.
//!
//! - Database đang giữ một nhóm cần bản sao (`DEPENDENTS`) VÀ đang giữ luôn Danh sách thiết bị: `equipment_lookup` là
//!   VIEW đọc thẳng bảng thiết bị (không chép, luôn đúng).
//! - Database giữ nhóm cần bản sao nhưng KHÔNG giữ Danh sách: `equipment_lookup` là BẢNG, chép lại toàn bộ sau mỗi lần
//!   thiết bị được thêm, sửa, ẩn (kể cả từ đồng bộ Sheet) và sau mỗi lần chuyển nhóm.
//! - Database không còn nhóm nào cần bản sao: bỏ `equipment_lookup`.
//!
//! Câu lệnh của nhóm cần bản sao chỉ đọc `equipment_lookup` (cùng database), không bao giờ đọc `equipment`.

use std::collections::{BTreeMap, HashMap};
use std::sync::{OnceLock, RwLock};

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::routing;

pub const THIET_BI: &str = "thiet_bi";
pub const BAO_TRI: &str = "lich_su_bao_tri";
pub const SUA_CHUA: &str = "lich_su_sua_chua";
pub const PHIEU: &str = "phieu_yeu_cau";

/// Nhóm có câu lệnh đọc thiết bị: cần `equipment_lookup` ở database của nhóm.
pub const DEPENDENTS: [&str; 3] = [BAO_TRI, SUA_CHUA, PHIEU];

/// Bảng phụ của app, không thuộc nhóm nào (không chép khi chuyển, tạo lại sau khi chuyển: G1 b).
pub const TABLE: &str = "equipment_lookup";

/// Cột của bản sao (cùng tên cột với bảng `equipment`, thêm `group_name`). Ngoài C1 (mã ẩn, ID, tên, nhóm, vị trí)
/// có thêm loại, tần suất, mã máy, ngưng sử dụng, ẩn: các trang Kế hoạch, Lịch sử, Phiếu đang hiện, lọc theo các cột này
/// (điểm tự chọn, chờ duyệt).
const COLUMNS: &str = "id, code, name, group_name, location, model_code, type_label, frequency_label, frequency_months, \
                       device_code, out_of_service_at, deleted_at";

const VIEW_SQL: &str = "CREATE VIEW equipment_lookup AS \
    SELECT e.id, e.code, e.name, g.name AS group_name, e.location, e.model_code, e.type_label, e.frequency_label, \
           e.frequency_months, e.device_code, e.out_of_service_at, e.deleted_at \
    FROM equipment e LEFT JOIN equipment_groups g ON g.id = e.group_id";

const TABLE_SQL: [&str; 3] = [
    "CREATE TABLE IF NOT EXISTS equipment_lookup ( \
        id UUID PRIMARY KEY, code TEXT NOT NULL, name TEXT NOT NULL, group_name TEXT, location TEXT, model_code TEXT, \
        type_label TEXT, frequency_label TEXT, frequency_months INTEGER, device_code TEXT, \
        out_of_service_at TIMESTAMPTZ, deleted_at TIMESTAMPTZ)",
    "CREATE INDEX IF NOT EXISTS equipment_lookup_code_idx ON equipment_lookup (upper(code))",
    "CREATE INDEX IF NOT EXISTS equipment_lookup_active_idx ON equipment_lookup (code) WHERE deleted_at IS NULL",
];

/// database (None = chính) → (lúc bắt đầu chờ, nguyên nhân): bản sao chưa cập nhật được (C3 a, H4 a).
static PENDING: OnceLock<RwLock<HashMap<Option<Uuid>, (String, String)>>> = OnceLock::new();

fn pending_map() -> &'static RwLock<HashMap<Option<Uuid>, (String, String)>> {
    PENDING.get_or_init(Default::default)
}

/// Dòng cảnh báo cho dòng nhóm ở mục D (H4 a): `Some` khi bản sao ở database của nhóm đang chờ cập nhật.
pub fn pending_text(code: &str) -> Option<String> {
    if !DEPENDENTS.contains(&code) {
        return None;
    }
    let db = routing::database_of(code);
    pending_map().read().unwrap_or_else(|e| e.into_inner()).get(&db).map(|(since, cause)| {
        format!("Bản sao tra cứu thiết bị chờ cập nhật từ {since}, app đang tự thử lại. Lỗi: {cause}")
    })
}

/// Có database nào đang chờ cập nhật bản sao (vòng tự thử lại).
pub fn any_pending() -> bool {
    !pending_map().read().unwrap_or_else(|e| e.into_inner()).is_empty()
}

fn now_text() -> String {
    let vn = chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7");
    chrono::Utc::now().with_timezone(&vn).format("%d/%m/%Y %H:%M").to_string()
}

fn mark(db: Option<Uuid>, err: Option<String>) {
    let mut map = pending_map().write().unwrap_or_else(|e| e.into_inner());
    match err {
        Some(cause) => {
            let since = map.get(&db).map(|(s, _)| s.clone()).unwrap_or_else(now_text);
            map.insert(db, (since, cause));
        }
        None => {
            map.remove(&db);
        }
    }
}

/// Kiểu hiện có của `equipment_lookup` trên một database: 'v' view, 'r' bảng, None chưa có.
async fn kind(pool: &PgPool) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT c.relkind::text FROM pg_class c WHERE c.oid = to_regclass('equipment_lookup')").fetch_optional(pool).await
}

/// VIEW trên database đang giữ cả Danh sách thiết bị.
pub async fn make_view(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    match kind_tx(&mut tx).await?.as_deref() {
        Some("v") => sqlx::query("DROP VIEW equipment_lookup").execute(&mut *tx).await.map(|_| ())?,
        Some(_) => sqlx::query("DROP TABLE equipment_lookup").execute(&mut *tx).await.map(|_| ())?,
        None => {}
    }
    sqlx::query(VIEW_SQL).execute(&mut *tx).await?;
    tx.commit().await
}

async fn kind_tx(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT c.relkind::text FROM pg_class c WHERE c.oid = to_regclass('equipment_lookup')").fetch_optional(&mut **tx).await
}

/// Bỏ `equipment_lookup` (database không còn nhóm nào cần).
async fn drop_lookup(pool: &PgPool) -> Result<(), sqlx::Error> {
    match kind(pool).await?.as_deref() {
        Some("v") => sqlx::query("DROP VIEW equipment_lookup").execute(pool).await.map(|_| ()),
        Some(_) => sqlx::query("DROP TABLE equipment_lookup").execute(pool).await.map(|_| ()),
        None => Ok(()),
    }
}

type LookupRow = (
    Uuid,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i32>,
    Option<String>,
    Option<chrono::DateTime<chrono::Utc>>,
    Option<chrono::DateTime<chrono::Utc>>,
);

/// Đọc toàn bộ Danh sách thiết bị (database đang giữ nhóm thiet_bi).
async fn read_source(source: &PgPool) -> Result<Vec<LookupRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.id, e.code, e.name, g.name, e.location, e.model_code, e.type_label, e.frequency_label, e.frequency_months, \
                e.device_code, e.out_of_service_at, e.deleted_at \
         FROM equipment e LEFT JOIN equipment_groups g ON g.id = e.group_id",
    )
    .fetch_all(source)
    .await
}

/// BẢNG bản sao trên `target`, chép lại toàn bộ từ `rows` trong một transaction (người đọc thấy bản cũ hoặc bản mới).
async fn write_table(target: &PgPool, rows: &[LookupRow]) -> Result<(), sqlx::Error> {
    let mut tx = target.begin().await?;
    if kind_tx(&mut tx).await?.as_deref() == Some("v") {
        sqlx::query("DROP VIEW equipment_lookup").execute(&mut *tx).await?;
    }
    for s in TABLE_SQL {
        sqlx::query(s).execute(&mut *tx).await?;
    }
    sqlx::query("LOCK TABLE equipment_lookup IN EXCLUSIVE MODE").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM equipment_lookup").execute(&mut *tx).await?;
    for chunk in rows.chunks(2000) {
        let mut c: (Vec<Uuid>, Vec<String>, Vec<String>, Vec<Option<String>>, Vec<Option<String>>, Vec<Option<String>>) = Default::default();
        let mut d: (Vec<Option<String>>, Vec<Option<String>>, Vec<Option<i32>>, Vec<Option<String>>) = Default::default();
        let mut t: (Vec<Option<chrono::DateTime<chrono::Utc>>>, Vec<Option<chrono::DateTime<chrono::Utc>>>) = Default::default();
        for r in chunk {
            c.0.push(r.0);
            c.1.push(r.1.clone());
            c.2.push(r.2.clone());
            c.3.push(r.3.clone());
            c.4.push(r.4.clone());
            c.5.push(r.5.clone());
            d.0.push(r.6.clone());
            d.1.push(r.7.clone());
            d.2.push(r.8);
            d.3.push(r.9.clone());
            t.0.push(r.10);
            t.1.push(r.11);
        }
        sqlx::query(&format!(
            "INSERT INTO equipment_lookup ({COLUMNS}) \
             SELECT * FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::text[], \
                                  $9::int[], $10::text[], $11::timestamptz[], $12::timestamptz[])"
        ))
        .bind(&c.0)
        .bind(&c.1)
        .bind(&c.2)
        .bind(&c.3)
        .bind(&c.4)
        .bind(&c.5)
        .bind(&d.0)
        .bind(&d.1)
        .bind(&d.2)
        .bind(&d.3)
        .bind(&t.0)
        .bind(&t.1)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// Database (None = chính) → các nhóm cần bản sao đang ở đó.
fn targets() -> BTreeMap<Option<Uuid>, Vec<&'static str>> {
    let mut out: BTreeMap<Option<Uuid>, Vec<&'static str>> = BTreeMap::new();
    for code in DEPENDENTS {
        out.entry(routing::database_of(code)).or_default().push(code);
    }
    out
}

fn pool_of(main: &PgPool, codes: &[&str]) -> PgPool {
    routing::pool_or(codes[0], main)
}

/// Sau khi thiết bị được thêm, sửa, ẩn (C2 a): chép lại bản sao ở mọi database cần bản sao mà không giữ Danh sách.
/// Không bao giờ trả lỗi cho người dùng (C3 a): database nào lỗi thì đánh dấu chờ cập nhật, vòng tự thử lại làm tiếp.
pub async fn after_equipment_write(main: &PgPool) {
    let equipment_db = routing::database_of(THIET_BI);
    let list: Vec<(Option<Uuid>, PgPool)> =
        targets().into_iter().filter(|(db, _)| *db != equipment_db).map(|(db, codes)| (db, pool_of(main, &codes))).collect();
    if list.is_empty() {
        return;
    }
    let source = routing::pool_or(THIET_BI, main);
    let rows = match read_source(&source).await {
        Ok(r) => r,
        Err(e) => {
            let cause = super::probe::error_text(&e);
            for (db, _) in &list {
                mark(*db, Some(format!("không đọc được Danh sách thiết bị ({cause})")));
            }
            tracing::warn!("bản sao tra cứu thiết bị: không đọc được Danh sách thiết bị: {cause}");
            return;
        }
    };
    for (db, pool) in &list {
        let db = *db;
        match write_table(pool, &rows).await {
            Ok(()) => mark(db, None),
            Err(e) => {
                let cause = super::probe::error_text(&e);
                tracing::warn!("bản sao tra cứu thiết bị chưa cập nhật được, sẽ tự thử lại: {cause}");
                mark(db, Some(cause));
            }
        }
    }
}

/// Khởi động và sau mỗi lần chuyển nhóm: đặt đúng kiểu `equipment_lookup` trên mọi database (VIEW / BẢNG / không có),
/// rồi chép lại các BẢNG từ Danh sách (G1 b). Lỗi thì đánh dấu chờ cập nhật (C3 a), không dừng app.
pub async fn arrange(main: &PgPool) {
    let equipment_db = routing::database_of(THIET_BI);
    let need = targets();
    // mọi database app biết: chính + các database phụ trong mục C
    let mut all: Vec<(Option<Uuid>, PgPool)> = vec![(None, main.clone())];
    if let Ok(rows) = sqlx::query_as::<_, (Uuid, String, i32)>("SELECT id, url, timeout_secs FROM data_databases").fetch_all(main).await {
        for (id, raw, secs) in rows {
            if let Ok(p) = routing::extra_pool(id, &raw, secs) {
                all.push((Some(id), p));
            }
        }
    }
    for (db, pool) in &all {
        if need.contains_key(db) && *db == equipment_db {
            match make_view(pool).await {
                Ok(()) => mark(*db, None),
                Err(e) => mark(*db, Some(super::probe::error_text(&e))),
            }
        } else if !need.contains_key(db) {
            // không còn nhóm nào cần: bỏ (database phụ không trả lời thì để lần sau)
            if let Err(e) = drop_lookup(pool).await {
                tracing::warn!("bỏ bản sao tra cứu thiết bị không còn dùng: {}", super::probe::error_text(&e));
            }
        }
    }
    after_equipment_write(main).await;
}

/// Khởi động: vòng tự thử lại (C3 a) mỗi 60 giây khi còn database chờ cập nhật bản sao.
pub fn spawn_retry(main: PgPool) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            if any_pending() {
                after_equipment_write(&main).await;
            }
        }
    });
}

/// Sau bản cập nhật cấu trúc của database chính (`db::run_migrations`): database mới (chưa nhóm nào trong 4 nhóm Bảo trì,
/// MAINTENANCE REQUIRED rời database chính) có VIEW ngay, để app và test chạy được trước khi `arrange` chạy lúc khởi động.
pub async fn ensure_on_fresh_main(main: &PgPool) -> Result<(), sqlx::Error> {
    let moved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM data_group_locations WHERE database_id IS NOT NULL AND code = ANY($1)",
    )
    .bind([THIET_BI, BAO_TRI, SUA_CHUA, PHIEU].map(String::from).to_vec())
    .fetch_one(main)
    .await?;
    let has_equipment: Option<String> = sqlx::query_scalar("SELECT to_regclass('equipment')::text").fetch_one(main).await?;
    if moved == 0 && has_equipment.is_some() && kind(main).await?.as_deref() != Some("v") {
        make_view(main).await?;
    }
    Ok(())
}

// ------------------------------------------------------------------ tên người, bộ phận (C6 a)

/// Tên người theo mã ẩn, đọc thẳng database chính (C6 a). Mã không còn: không có trong kết quả.
pub async fn user_names(main: &PgPool, ids: &[Uuid]) -> Result<HashMap<Uuid, String>, sqlx::Error> {
    let mut ids: Vec<Uuid> = ids.to_vec();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, full_name FROM users WHERE id = ANY($1)").bind(&ids).fetch_all(main).await?;
    Ok(rows.into_iter().collect())
}

/// Chữ hiện thay tên khi tài khoản không còn trong database chính (B6 b).
pub const DELETED_USER: &str = "Tài khoản đã xóa";

/// Tên người cho một mã ẩn: không có mã → None; có mã mà không còn tài khoản → "Tài khoản đã xóa".
pub fn user_label(names: &HashMap<Uuid, String>, id: Option<Uuid>) -> Option<String> {
    id.map(|id| names.get(&id).cloned().unwrap_or_else(|| DELETED_USER.to_string()))
}
