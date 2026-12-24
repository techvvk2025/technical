use std::fmt;

use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::import::text::{clean, clean_opt};
use super::sheet_sync::parse::frequency_from_label;
use crate::api::equipment::{
    push_filters, push_filters_except, sort_column, Facet, EquipmentFilter, EquipmentInput, EquipmentItem, EquipmentRows, FilterOptions, FROM_CLAUSE,
};
use crate::server::databases::{lookup, routing};
use crate::server::ghi_sheet::{self, hang_cho};
use crate::server::ma_thiet_bi;
use crate::api::validate::{check_code, check_name, check_optional};

#[derive(Debug)]
pub enum ServiceError {
    /// Dữ liệu người dùng nhập chưa hợp lệ.
    Invalid(String),
    /// Xung đột (trùng mã, hoặc có người khác vừa sửa).
    Conflict(String),
    NotFound,
    Db(sqlx::Error),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Invalid(m) | ServiceError::Conflict(m) => write!(f, "{m}"),
            ServiceError::NotFound => write!(f, "Không tìm thấy thiết bị (có thể đã bị ẩn)."),
            ServiceError::Db(e) => write!(f, "Lỗi database: {e}"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<sqlx::Error> for ServiceError {
    fn from(e: sqlx::Error) -> Self {
        ServiceError::Db(e)
    }
}

const CONFLICT_MSG: &str = "Thiết bị vừa được người khác thay đổi. Hãy tải lại trang để xem dữ liệu mới nhất rồi thử lại.";

#[derive(Clone, Debug, PartialEq)]
pub struct Normalized {
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: String,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency_label: String,
    /// `None` khi thiết bị chưa đặt tần suất hoặc "Không áp dụng" (không lên lịch bảo trì).
    pub frequency_months: Option<i32>,
}

/// Chuẩn hóa và kiểm tra dữ liệu nhập. `creating = false` thì bỏ qua mã (mã không được sửa).
pub fn normalize(input: &EquipmentInput, creating: bool) -> Result<Normalized, String> {
    let code = clean(&input.code).to_uppercase();
    if creating {
        check_code(&code)?;
    }

    let name = clean(&input.name);
    check_name(&name)?;

    let group = clean(&input.group);
    if group.is_empty() {
        return Err("Hãy chọn nhóm thiết bị.".to_string());
    }

    let type_label = clean(&input.type_label);
    if type_label.is_empty() {
        return Err("Hãy chọn loại thiết bị.".to_string());
    }
    check_optional("Loại", Some(&type_label), 100)?;

    let location = clean_opt(&input.location);
    check_optional("Vị trí", location.as_deref(), 200)?;
    let model_code = clean_opt(&input.model_code);
    check_optional("Mã tài sản", model_code.as_deref(), 100)?;

    let (frequency_label, frequency_months) = frequency_from_label(&input.frequency_label).ok_or_else(|| {
        "Tần suất không hợp lệ (ví dụ: 1 tháng, 3 tháng, 6 tháng, 1 năm, Không áp dụng).".to_string()
    })?;

    Ok(Normalized {
        code,
        name,
        group,
        type_label,
        location,
        model_code,
        frequency_label,
        frequency_months,
    })
}

/// Các trường có thể sửa của một thiết bị, dùng để so sánh trước/sau và ghi nhật ký.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub name: String,
    pub group: String,
    pub type_label: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency_label: String,
}

impl Snapshot {
    fn json(&self, code: &str) -> Value {
        json!({
            "code": code,
            "name": self.name,
            "group": self.group,
            "type_label": self.type_label,
            "location": self.location,
            "model_code": self.model_code,
            "frequency": self.frequency_label,
        })
    }
}

/// Tên các trường (tiếng Việt) đã thay đổi giữa hai bản.
pub fn changed_fields(a: &Snapshot, b: &Snapshot) -> Vec<&'static str> {
    let mut changed = Vec::new();
    if a.name != b.name {
        changed.push("tên");
    }
    if a.group != b.group {
        changed.push("nhóm");
    }
    if a.type_label != b.type_label {
        changed.push("loại");
    }
    if a.location != b.location {
        changed.push("vị trí");
    }
    if a.model_code != b.model_code {
        changed.push("mã tài sản");
    }
    if a.frequency_label != b.frequency_label {
        changed.push("tần suất");
    }
    changed
}

/// Các trường vừa đổi, theo khóa của hàng chờ ghi Sheet (`ghi_sheet::logic::TRUONG_THIET_BI`).
fn sheet_fields(a: &Snapshot, b: &Snapshot) -> Vec<hang_cho::TruongSua> {
    let t = |o: &Option<String>| o.clone().unwrap_or_default();
    [
        ("name", a.name.clone(), b.name.clone()),
        ("group", a.group.clone(), b.group.clone()),
        ("type_label", t(&a.type_label), t(&b.type_label)),
        ("location", t(&a.location), t(&b.location)),
        ("model_code", t(&a.model_code), t(&b.model_code)),
        ("frequency", a.frequency_label.clone(), b.frequency_label.clone()),
    ]
    .into_iter()
    .filter(|(_, x, y)| x != y)
    .collect()
}

/// E2 (a): nhật ký thay đổi ở database chính, ghi ngay sau khi lưu thiết bị.
async fn log_history(
    conn: &PgPool,
    actor: Uuid,
    entity_id: Uuid,
    action: &str,
    summary: &str,
    before: Option<Value>,
    after: Option<Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history \
             (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'equipment', $2, $3, $4, $5, $6)",
    )
    .bind(actor)
    .bind(entity_id)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(conn)
    .await?;
    Ok(())
}

/// Phần 2: database của nhóm Danh sách thiết bị (chính hoặc phụ).
fn data(main: &PgPool) -> PgPool {
    routing::pool_or(lookup::THIET_BI, main)
}

/// Quyền ghi của nhóm (đang chuyển thì từ chối: chỉ xem).
fn writer(main: &PgPool) -> Result<routing::Writer, ServiceError> {
    routing::writer_with(lookup::THIET_BI, main).map_err(ServiceError::Invalid)
}

async fn group_id(conn: &mut PgConnection, name: &str) -> Result<Uuid, ServiceError> {
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM equipment_groups WHERE name = $1")
        .bind(name)
        .fetch_optional(conn)
        .await?;
    id.ok_or_else(|| ServiceError::Invalid("Nhóm thiết bị không tồn tại.".to_string()))
}

/// The type must be one of the types already used by a visible device (new types come from the Google Sheet).
async fn ensure_known_type(conn: &mut PgConnection, type_label: &str) -> Result<(), ServiceError> {
    let known: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM equipment WHERE deleted_at IS NULL AND type_label = $1)",
    )
    .bind(type_label)
    .fetch_one(conn)
    .await?;
    if known {
        Ok(())
    } else {
        Err(ServiceError::Invalid(format!(
            "Loại \"{type_label}\" không có trong danh sách. Loại mới phải thêm trên Google Sheet rồi đồng bộ."
        )))
    }
}

/// Đọc thiết bị và KHÓA dòng đó đến hết transaction, rồi kiểm tra phiên bản.
async fn load_for_update(
    conn: &mut PgConnection,
    id: Uuid,
    version: i64,
) -> Result<(Snapshot, String), ServiceError> {
    type Row = (String, String, Option<String>, Option<String>, Option<String>, String, String, i64);
    let row: Option<Row> = sqlx::query_as(
        "SELECT e.name, g.name, e.type_label, e.location, e.model_code, e.frequency_label, e.code, \
                (extract(epoch from e.updated_at) * 1000000)::bigint \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.id = $1 AND e.deleted_at IS NULL \
         FOR UPDATE OF e",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;

    let Some((name, group, type_label, location, model_code, frequency_label, code, current)) = row else {
        return Err(ServiceError::NotFound);
    };
    if current != version {
        return Err(ServiceError::Conflict(CONFLICT_MSG.to_string()));
    }
    Ok((
        Snapshot { name, group, type_label, location, model_code, frequency_label },
        code,
    ))
}

/// Thêm thiết bị mới. Trả về mã thiết bị đã chuẩn hóa.
pub async fn create(main: &PgPool, actor: Uuid, input: &EquipmentInput) -> Result<String, ServiceError> {
    let n = normalize(input, true).map_err(ServiceError::Invalid)?;
    if let Some(nay) = ma_thiet_bi::ma_nay(main, &n.code).await? {
        return Err(ServiceError::Conflict(format!("{} là ID cũ của thiết bị {nay}, không dùng lại cho thiết bị khác.", n.code)));
    }
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;

    let gid = group_id(&mut tx, &n.group).await?;
    ensure_known_type(&mut tx, &n.type_label).await?;

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM equipment WHERE upper(code) = upper($1) AND deleted_at IS NULL)",
    )
    .bind(&n.code)
    .fetch_one(&mut *tx)
    .await?;
    let duplicate = || ServiceError::Conflict(format!("Mã thiết bị {} đã tồn tại.", n.code));
    if exists {
        return Err(duplicate());
    }

    let inserted = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO equipment (code, name, group_id, type_label, location, model_code, frequency_label, frequency_months) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
    )
    .bind(&n.code)
    .bind(&n.name)
    .bind(gid)
    .bind(&n.type_label)
    .bind(&n.location)
    .bind(&n.model_code)
    .bind(&n.frequency_label)
    .bind(n.frequency_months)
    .fetch_one(&mut *tx)
    .await;
    let id = match inserted {
        Ok(id) => id,
        // Hai người thêm cùng một mã gần như cùng lúc: chỉ mục duy nhất của database chặn người đến sau
        Err(sqlx::Error::Database(db)) if db.is_unique_violation() => return Err(duplicate()),
        Err(e) => return Err(e.into()),
    };

    let after = Snapshot {
        name: n.name.clone(),
        group: n.group.clone(),
        type_label: Some(n.type_label.clone()),
        location: n.location.clone(),
        model_code: n.model_code.clone(),
        frequency_label: n.frequency_label.clone(),
    };
    tx.commit().await?;
    log_history(
        main,
        actor,
        id,
        "CREATE",
        &format!("Thêm thiết bị {} ({})", n.code, n.name),
        None,
        Some(after.json(&n.code)),
    )
    .await?;
    lookup::after_equipment_write(main).await;
    hang_cho::them_moi(main, actor, ghi_sheet::THIET_BI, &n.code, "").await?;
    Ok(n.code)
}

/// Sửa thiết bị. `version` là phiên bản bản ghi lúc người dùng mở form.
pub async fn update(
    main: &PgPool,
    actor: Uuid,
    id: Uuid,
    version: i64,
    input: &EquipmentInput,
) -> Result<String, ServiceError> {
    let n = normalize(input, false).map_err(ServiceError::Invalid)?;
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;

    let (before, code) = load_for_update(&mut tx, id, version).await?;
    ensure_known_type(&mut tx, &n.type_label).await?;
    let after = Snapshot {
        name: n.name.clone(),
        group: n.group.clone(),
        type_label: Some(n.type_label.clone()),
        location: n.location.clone(),
        model_code: n.model_code.clone(),
        frequency_label: n.frequency_label.clone(),
    };
    let changed = changed_fields(&before, &after);
    if changed.is_empty() {
        return Err(ServiceError::Invalid("Không có thay đổi nào để lưu.".to_string()));
    }

    let gid = group_id(&mut tx, &n.group).await?;
    sqlx::query(
        "UPDATE equipment \
         SET name = $2, group_id = $3, type_label = $8, location = $4, model_code = $5, \
             frequency_label = $6, frequency_months = $7 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(&n.name)
    .bind(gid)
    .bind(&n.location)
    .bind(&n.model_code)
    .bind(&n.frequency_label)
    .bind(n.frequency_months)
    .bind(&n.type_label)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    log_history(
        main,
        actor,
        id,
        "UPDATE",
        &format!("Sửa thiết bị {code}: {}", changed.join(", ")),
        Some(before.json(&code)),
        Some(after.json(&code)),
    )
    .await?;
    lookup::after_equipment_write(main).await;
    hang_cho::sua_thiet_bi(main, actor, &code, &sheet_fields(&before, &after)).await?;
    Ok(code)
}

/// Ẩn thiết bị (không xóa): kế hoạch, lịch và lịch sử vẫn được giữ.
pub async fn hide(main: &PgPool, actor: Uuid, id: Uuid, version: i64) -> Result<String, ServiceError> {
    let w = writer(main)?;
    let mut tx = w.pool.begin().await?;

    let (before, code) = load_for_update(&mut tx, id, version).await?;
    sqlx::query("UPDATE equipment SET deleted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    log_history(
        main,
        actor,
        id,
        "DELETE",
        &format!("Ẩn thiết bị {code} ({})", before.name),
        Some(before.json(&code)),
        None,
    )
    .await?;
    lookup::after_equipment_write(main).await;
    Ok(code)
}

/// Danh sách thiết bị đã lọc, sắp xếp, phân trang (bộ lọc `page`/`page_size` được kẹp vào khoảng hợp lệ).
pub async fn list(main: &PgPool, filter: &EquipmentFilter) -> Result<EquipmentRows, sqlx::Error> {
    // Tìm bằng ID cũ của thiết bị đã đổi ID thì ra thiết bị đó
    let theo_ma_moi = ma_thiet_bi::ma_nay(main, &filter.search).await?.map(|nay| EquipmentFilter { search: nay, ..filter.clone() });
    let (hoi, filter) = (filter, theo_ma_moi.as_ref().unwrap_or(filter));
    let pool = &data(main);

    let page_size = filter.page_size.clamp(10, 100);

    // Total + the four box lists in ONE statement, and the page rows at the same time: one round trip in all
    let asked = filter.page.max(1);
    let ((total, facets), mut rows) = tokio::try_join!(facets_and_total(pool, filter), page_rows(pool, filter, page_size, asked))?;

    // Trang vượt quá số trang hiện có (ví dụ sau khi lọc) thì lùi về trang cuối và đọc lại
    let page = asked.min(((total + page_size - 1) / page_size).max(1));
    if page != asked {
        rows = page_rows(pool, filter, page_size, page).await?;
    }

    let ma: Vec<String> = rows.iter().map(|r| r.1.clone()).collect();
    let mut anh = crate::server::anh_thiet_bi::cua(main, &ma).await?;
    let items = rows
        .into_iter()
        .map(|(id, code, name, group_name, type_label, location, model_code, frequency_label)| EquipmentItem {
            id: id.to_string(),
            anh: anh.remove(&code.to_uppercase()),
            code,
            name,
            group_name,
            type_label,
            location,
            model_code,
            frequency_label,
        })
        .collect();

    Ok(EquipmentRows {
        items,
        total,
        page,
        page_size,
        filter: EquipmentFilter { page, page_size, ..hoi.clone() },
        facets,
    })
}

type PageRow = (Uuid, String, String, String, Option<String>, Option<String>, Option<String>, String);

/// Rows of one page (`page` from 1), same WHERE and order as the table.
async fn page_rows(pool: &PgPool, filter: &EquipmentFilter, page_size: i64, page: i64) -> Result<Vec<PageRow>, sqlx::Error> {
    use sqlx::{Postgres, QueryBuilder};
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT e.id, e.code, e.name, g.name, e.type_label, e.location, e.model_code, e.frequency_label",
    );
    qb.push(FROM_CLAUSE);
    push_filters(&mut qb, filter);
    qb.push(" ORDER BY ").push(sort_column(&filter.sort));
    qb.push(if filter.desc { " DESC" } else { " ASC" });
    qb.push(", e.code ASC LIMIT ").push_bind(page_size);
    qb.push(" OFFSET ").push_bind((page - 1).saturating_mul(page_size));
    qb.build_query_as().fetch_all(pool).await
}

/// Values of each filter box that still have rows: DISTINCT over the rows matching the OTHER boxes (never the box
/// itself), before paging. Same WHERE as the table (`push_filters_except`). The four lists come from ONE statement
/// (UNION ALL of four branches tagged 0..3, plus the row count as tag 4): one connection per call, so concurrent
/// calls never wait for a free pooled connection (QA TASK-211 rounds 1-2).
async fn facets_and_total(pool: &PgPool, f: &EquipmentFilter) -> Result<(i64, FilterOptions), sqlx::Error> {
    use sqlx::{Postgres, QueryBuilder};

    // (tag, select list, extra WHERE tail, GROUP BY / sort key). Third column = order key (frequency: months).
    let branches: [(Facet, &str, &str); 4] = [
        (Facet::Group, "SELECT DISTINCT 0 AS tag, g.name AS val, 0::bigint AS ord", ""),
        (
            Facet::Type,
            "SELECT DISTINCT 1, e.type_label, 0::bigint",
            " AND e.type_label IS NOT NULL AND btrim(e.type_label) <> ''",
        ),
        (Facet::Location, "SELECT DISTINCT 2, e.location, 0::bigint", " AND e.location IS NOT NULL"),
        (
            Facet::Frequency,
            "SELECT 3, e.frequency_label, min(e.frequency_months)::bigint",
            " GROUP BY e.frequency_label",
        ),
    ];
    let mut qb = QueryBuilder::<Postgres>::new("");
    for (i, (facet, select, tail)) in branches.iter().enumerate() {
        if i > 0 {
            qb.push(" UNION ALL ");
        }
        qb.push("(").push(*select);
        qb.push(FROM_CLAUSE);
        push_filters_except(&mut qb, f, Some(*facet));
        qb.push(*tail).push(")");
    }
    // Fifth branch: the row count under the full filter (tag 4, value in the third column)
    qb.push(" UNION ALL (SELECT 4, ''::text, count(*)::bigint");
    qb.push(FROM_CLAUSE);
    push_filters(&mut qb, f);
    qb.push(")");
    // `min(frequency_months)` is NULL for "Chưa đặt" / "Không áp dụng": NULLs last, like `filter_options`
    qb.push(" ORDER BY 1, 3 ASC NULLS LAST, 2");
    let rows: Vec<(i32, String, Option<i64>)> = qb.build_query_as().fetch_all(pool).await?;

    let mut out = FilterOptions { groups: vec![], types: vec![], locations: vec![], frequencies: vec![] };
    let mut total = 0;
    for (tag, val, ord) in rows {
        match tag {
            4 => total = ord.unwrap_or(0),
            0 => out.groups.push(val),
            1 => out.types.push(val),
            2 => out.locations.push(val),
            _ => out.frequencies.push(val),
        }
    }
    Ok((total, out))
}

/// Các giá trị có thể chọn trong ô lọc (và danh sách nhóm, Loại cho form thêm/sửa).
pub async fn filter_options(main: &PgPool) -> Result<FilterOptions, sqlx::Error> {
    let pool = &data(main);
    // Bốn truy vấn độc lập: chạy đồng thời để chỉ chờ một vòng đi-về tới database
    let (groups, types, locations, frequencies) = tokio::try_join!(
        sqlx::query_scalar::<_, String>("SELECT name FROM equipment_groups ORDER BY name").fetch_all(pool),
        sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT type_label FROM equipment \
             WHERE deleted_at IS NULL AND type_label IS NOT NULL AND btrim(type_label) <> '' ORDER BY type_label",
        )
        .fetch_all(pool),
        sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT location FROM equipment \
             WHERE deleted_at IS NULL AND location IS NOT NULL ORDER BY location",
        )
        .fetch_all(pool),
        sqlx::query_scalar::<_, String>(
            "SELECT frequency_label FROM equipment WHERE deleted_at IS NULL \
             GROUP BY frequency_label ORDER BY min(frequency_months), frequency_label",
        )
        .fetch_all(pool),
    )?;

    Ok(FilterOptions { groups, types, locations, frequencies })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(code: &str, name: &str, group: &str, freq: &str) -> EquipmentInput {
        EquipmentInput {
            code: code.to_string(),
            name: name.to_string(),
            group: group.to_string(),
            type_label: "AMPLY".to_string(),
            location: "  ".to_string(),
            model_code: String::new(),
            frequency_label: freq.to_string(),
        }
    }

    #[test]
    fn normalizes_and_canonicalizes() {
        let n = normalize(&input(" tb-01 ", "  Bơm   nước ", "NƯỚC", "6  Tháng"), true).unwrap();
        assert_eq!(n.code, "TB-01");
        assert_eq!(n.name, "Bơm nước");
        assert_eq!(n.location, None);
        assert_eq!(n.frequency_label, "6 tháng");
        assert_eq!(n.frequency_months, Some(6));

        // "12 tháng" và "1 năm" cùng một dạng chuẩn
        assert_eq!(normalize(&input("A1", "x", "g", "12 tháng"), true).unwrap().frequency_label, "1 năm");
    }

    #[test]
    fn accepts_unscheduled_frequencies() {
        let na = normalize(&input("A1", "x", "g", "Không áp dụng"), true).unwrap();
        assert_eq!((na.frequency_label.as_str(), na.frequency_months), ("Không áp dụng", None));
        let unset = normalize(&input("A1", "x", "g", "Chưa đặt"), true).unwrap();
        assert_eq!((unset.frequency_label.as_str(), unset.frequency_months), ("Chưa đặt", None));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(normalize(&input("a b", "x", "g", "6 tháng"), true).is_err()); // mã sai
        assert!(normalize(&input("A1", "  ", "g", "6 tháng"), true).is_err()); // tên trống
        assert!(normalize(&input("A1", "x", " ", "6 tháng"), true).is_err()); // chưa chọn nhóm
        assert!(normalize(&input("A1", "x", "g", "7 ngày"), true).is_err()); // tần suất lạ
        assert!(normalize(&input("A1", "x", "g", " "), true).is_err()); // tần suất bỏ trống khi tự nhập
        // Khi sửa, mã không được kiểm tra (mã không đổi)
        assert!(normalize(&input("", "x", "g", "3 tháng"), false).is_ok());
    }

    #[test]
    fn lists_changed_fields() {
        let a = Snapshot {
            name: "A".into(),
            group: "G".into(),
            type_label: Some("AMPLY".into()),
            location: None,
            model_code: None,
            frequency_label: "6 tháng".into(),
        };
        assert!(changed_fields(&a, &a.clone()).is_empty());

        let mut b = a.clone();
        b.name = "B".into();
        b.location = Some("Tầng 2".into());
        assert_eq!(changed_fields(&a, &b), vec!["tên", "vị trí"]);

        let mut c = a.clone();
        c.type_label = Some("LOA FULL".into());
        assert_eq!(changed_fields(&a, &c), vec!["loại"]);
        c.type_label = None;
        assert_eq!(changed_fields(&a, &c), vec!["loại"]);
    }

    #[test]
    fn rejects_missing_or_long_type() {
        let with_type = |t: &str| {
            let mut i = input("A1", "x", "g", "6 tháng");
            i.type_label = t.to_string();
            i
        };
        assert!(normalize(&with_type(""), true).is_err());
        assert!(normalize(&with_type("  "), true).is_err());
        assert!(normalize(&with_type(&"x".repeat(101)), true).is_err());
        assert!(normalize(&with_type(&"x".repeat(100)), true).is_ok());
        assert_eq!(normalize(&with_type("  amply  x "), true).unwrap().type_label, "amply x");
        assert_eq!(normalize(&with_type(""), true).unwrap_err(), "Hãy chọn loại thiết bị.");
    }
}
