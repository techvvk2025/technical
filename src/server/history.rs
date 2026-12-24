//! Lịch sử bảo trì (bảng `maintenance_log_entries`): xem danh sách, thêm tay, xóa. Dòng thêm tay tự ghi lên Sheet;
//! xóa dòng có trên Sheet thì chờ Admin duyệt mới xóa trên Sheet (`ghi_sheet`).
//! Dòng từ Google Sheet do đồng bộ ghi (`sheet_sync`); ba nguồn dùng chung dấu vân tay (ngày, ID, hình thức, nội dung)
//! nên cùng một lần bảo trì nhập từ nhiều nguồn chỉ được lưu một lần.


use chrono::NaiveDate;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::server::databases::{lookup, routing};
use crate::api::history::{
    HistoryFilter, HistoryItem, HistoryRows, HistoryStats, ORIGINS, ORIGIN_SHEET,
};
use crate::api::plan::HistoryFacets;
use crate::components::ui::DeviceChoice;
use crate::server::auto_plan as plan;
use crate::server::ghi_sheet::{self, hang_cho::{self, LanBaoTriDaXoa}};
use crate::server::import::text::{clean, clean_opt};
use crate::server::ma_thiet_bi::{ma_nay, BangMa};
use crate::server::sheet_sync::parse::{
    fingerprint, parse_date,
};

#[derive(Debug)]
pub enum HistoryError {
    /// Lý do người dùng cần biết (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for HistoryError {
    fn from(e: sqlx::Error) -> Self {
        HistoryError::Db(e)
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, HistoryError> {
    Err(HistoryError::Invalid(message.into()))
}

fn dmy(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

// ---------------------------------------------------------------------------
// Danh sách
// ---------------------------------------------------------------------------

/// Phần 2 (D2 a): thiết bị qua bản sao tra cứu ở cùng database với Lịch sử bảo trì.
const FROM_SQL: &str = " FROM maintenance_log_entries l \
    LEFT JOIN equipment_lookup e ON upper(e.code) = upper(l.equipment_code) AND e.deleted_at IS NULL";

/// Database của nhóm Lịch sử bảo trì (chính hoặc phụ).
fn data(main: &PgPool) -> PgPool {
    routing::pool_or(lookup::BAO_TRI, main)
}

/// Quyền ghi của nhóm (đang chuyển thì từ chối, chỉ xem).
fn writer(main: &PgPool) -> Result<routing::Writer, HistoryError> {
    routing::writer_with(lookup::BAO_TRI, main).map_err(HistoryError::Invalid)
}

/// E2 (a): nhật ký thay đổi ở database chính, ghi ngay sau khi lưu.
async fn audit(main: &PgPool, actor: Uuid, entity: Uuid, action: &str, summary: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
         VALUES ($1, 'maintenance_log', $2, $3, $4)",
    )
    .bind(actor)
    .bind(entity)
    .bind(action)
    .bind(summary)
    .execute(main)
    .await?;
    Ok(())
}

pub(crate) fn period(year: i32, month: i32) -> Option<(NaiveDate, NaiveDate)> {
    if month == 0 {
        return plan::year_bounds(year);
    }
    let first = NaiveDate::from_ymd_opt(year, month as u32, 1)?;
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(year, month as u32 + 1, 1)? };
    Some((first, next.pred_opt()?))
}

fn push_where(qb: &mut QueryBuilder<'_, Postgres>, from: NaiveDate, to: NaiveDate, f: &HistoryFilter) {
    qb.push(" WHERE l.performed_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let group = clean(&f.group);
    if !group.is_empty() {
        qb.push(" AND COALESCE(e.group_name, l.sheet_group, '') = ").push_bind(group);
    }
    let type_label = clean(&f.type_label);
    if !type_label.is_empty() {
        qb.push(" AND COALESCE(e.type_label, l.sheet_type, '') = ").push_bind(type_label);
    }
    if ORIGINS.contains(&f.origin.as_str()) {
        qb.push(" AND l.origin = ").push_bind(f.origin.clone());
    }
    let search = clean(&f.search);
    if !search.is_empty() {
        let pattern = format!("%{}%", crate::api::equipment::escape_like(&search));
        qb.push(" AND (l.equipment_code ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(e.name, l.sheet_name, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.content, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.performed_by, '') ILIKE ").push_bind(pattern);
        qb.push(")");
    }
}

pub async fn list(main: &PgPool, year: i32, f: &HistoryFilter, today: NaiveDate) -> Result<HistoryRows, sqlx::Error> {
    let pool = &data(main);
    let Some((from, to)) = period(year, f.month) else {
        return Ok(HistoryRows { year, today: today.to_string(), items: vec![], total: 0, page: 1, page_size: f.page_size, stats: HistoryStats::default() });
    };

    let page_size = f.page_size.clamp(10, 100);
    // Tìm bằng ID cũ của thiết bị đã đổi ID thì ra lịch sử của thiết bị đó
    let theo_ma_moi = ma_nay(main, &f.search).await?.map(|nay| HistoryFilter { search: nay, ..f.clone() });
    let f = theo_ma_moi.as_ref().unwrap_or(f);

    // Thống kê và trang dòng là hai truy vấn độc lập: chạy ĐỒNG THỜI (một vòng đi-về tới database thay vì nối tiếp).
    // "Dòng gần nhất của thiết bị" được tính ngay trong truy vấn dòng (truy vấn con theo chỉ mục), không cần lượt thứ ba.
    type Row = (
        String,
        NaiveDate,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        bool,
        Option<i32>,
        bool,
    );
    let fetch_rows = |page: i64| {
        let mut qb = QueryBuilder::<Postgres>::new(
            "SELECT l.id::text, l.performed_on, l.equipment_code, COALESCE(e.name, l.sheet_name), \
                    COALESCE(e.group_name, l.sheet_group), COALESCE(e.type_label, l.sheet_type), l.form, l.content, l.performed_by, l.helper, l.note, l.origin, (e.id IS NOT NULL), \
                    e.frequency_months, \
                    COALESCE((SELECT l2.id FROM maintenance_log_entries l2 \
                               WHERE upper(l2.equipment_code) = upper(l.equipment_code) AND l2.performed_on <= ",
        );
        qb.push_bind(today);
        qb.push(
            " ORDER BY l2.performed_on DESC, l2.created_at DESC, l2.id LIMIT 1) = l.id, false)",
        );
        qb.push(FROM_SQL);
        push_where(&mut qb, from, to, f);
        qb.push(" ORDER BY l.performed_on DESC, l.created_at DESC, l.id LIMIT ").push_bind(page_size);
        qb.push(" OFFSET ").push_bind((page - 1) * page_size);
        async move { qb.build_query_as::<Row>().fetch_all(pool).await }
    };
    let mut stats_qb = QueryBuilder::<Postgres>::new(
        "SELECT count(*), count(DISTINCT upper(l.equipment_code)), \
                count(*) FILTER (WHERE l.origin = 'sheet'), count(*) FILTER (WHERE l.origin = 'file'), \
                count(*) FILTER (WHERE l.origin = 'manual'), \
                count(DISTINCT upper(l.equipment_code)) FILTER (WHERE e.id IS NULL)",
    );
    stats_qb.push(FROM_SQL);
    push_where(&mut stats_qb, from, to, f);
    let (s, mut rows) = tokio::try_join!(
        async { stats_qb.build_query_as::<(i64, i64, i64, i64, i64, i64)>().fetch_one(pool).await },
        fetch_rows(f.page.max(1)),
    )?;
    let stats = HistoryStats { entries: s.0, devices: s.1, sheet: s.2, file: s.3, manual: s.4, unknown_devices: s.5 };

    let total_pages = ((stats.entries + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);
    if page != f.page.max(1) {
        // Trang xin vượt quá số trang thật (hiếm): lấy lại đúng trang cuối
        rows = fetch_rows(page).await?;
    }

    let items = rows
        .into_iter()
        .map(|(id, date, code, name, group_name, type_label, form, content, by, helper, note, origin, known, freq, is_latest)| {
            let next = if is_latest { freq.filter(|m| *m > 0).and_then(|months| plan::next_due(date, months)) } else { None };
            HistoryItem {
                // Overdue = due date <= today (same rule as the plan pages)
                next_overdue: next.is_some_and(|d| d <= today),
                next_due: next.map(dmy).unwrap_or_default(),
                id,
                date: dmy(date),
                code,
                name: name.unwrap_or_default(),
                type_label: type_label.unwrap_or_default(),
                group_name: group_name.unwrap_or_default(),
                form: form.unwrap_or_default(),
                content: content.unwrap_or_default(),
                performed_by: by.unwrap_or_default(),
                helper: helper.unwrap_or_default(),
                note: note.unwrap_or_default(),
                origin,
                known,
            }
        })
        .collect();

    Ok(HistoryRows { year, today: today.to_string(), items, total: stats.entries, page, page_size, stats })
}

/// Giá trị còn có dữ liệu của ô Loại, Nhóm, Tháng trong năm đang xem (mỗi ô theo hai ô kia).
pub async fn facets(main: &PgPool, year: i32, f: &HistoryFilter) -> Result<HistoryFacets, sqlx::Error> {
    let Some((from, to)) = period(year, 0) else { return Ok(HistoryFacets::default()) };
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT DISTINCT extract(month FROM l.performed_on)::int, COALESCE(e.group_name, l.sheet_group, ''), COALESCE(e.type_label, l.sheet_type, '')",
    );
    qb.push(FROM_SQL).push(" WHERE l.performed_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let rows: Vec<(i32, String, String)> = qb.build_query_as().fetch_all(&data(main)).await?;
    Ok(HistoryFacets::from_rows(&rows, f.month as u32, &clean(&f.group), &clean(&f.type_label)))
}

pub async fn device_options(main: &PgPool) -> Result<Vec<DeviceChoice>, sqlx::Error> {
    // B3 (b): chọn từ bản sao tra cứu ở database đang ghi (cùng nguồn với bước kiểm khi lưu)
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment_lookup WHERE deleted_at IS NULL ORDER BY code").fetch_all(&data(main)).await?;
    Ok(rows.into_iter().map(|(code, name)| DeviceChoice { code, name }).collect())
}

// ---------------------------------------------------------------------------
// Thêm tay / xóa
// ---------------------------------------------------------------------------

pub struct NewEntry {
    pub code: String,
    pub date: String,
    pub form: String,
    pub content: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
}

fn limited(label: &str, value: &str, max: usize) -> Result<Option<String>, HistoryError> {
    let v = clean(value);
    if v.chars().count() > max {
        return invalid(format!("{label} quá dài (tối đa {max} ký tự)."));
    }
    Ok(clean_opt(&v))
}

pub async fn add_entry(main: &PgPool, actor: Uuid, e: NewEntry, today: NaiveDate) -> Result<String, HistoryError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let code = clean(&e.code);
    if code.is_empty() {
        return invalid("Hãy chọn thiết bị (ID).");
    }
    let Some(date) = parse_date(&e.date) else {
        return invalid("Ngày bảo trì không đọc được. Nhập dạng dd/mm/yyyy.");
    };
    if date > today {
        return invalid(format!("Ngày bảo trì ({}) không được sau hôm nay ({}).", dmy(date), dmy(today)));
    }
    let form = limited("Hình thức", &e.form, 100)?;
    let content = limited("Nội dung bảo trì", &e.content, 1000)?;
    let performed_by = limited("Người thực hiện", &e.performed_by, 100)?;
    let helper = limited("Người hỗ trợ", &e.helper, 100)?;
    let note = limited("Ghi chú", &e.note, 500)?;

    let device: Option<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment_lookup WHERE deleted_at IS NULL AND upper(code) = upper($1)")
            .bind(&code)
            .fetch_optional(pool)
            .await?;
    let Some((device_code, device_name)) = device else {
        return invalid(format!("Không tìm thấy thiết bị có ID \"{code}\" trong danh sách thiết bị."));
    };

    let fp = format!(
        "{}#1",
        fingerprint(&[
            &date.format("%Y-%m-%d").to_string(),
            BangMa::doc(main).await?.goc(&device_code),
            form.as_deref().unwrap_or(""),
            content.as_deref().unwrap_or(""),
        ])
    );
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO maintenance_log_entries \
         (equipment_code, performed_on, form, content, performed_by, helper, note, fingerprint, origin, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'manual', $9) \
         ON CONFLICT (fingerprint) DO NOTHING RETURNING id",
    )
    .bind(&device_code)
    .bind(date)
    .bind(&form)
    .bind(&content)
    .bind(&performed_by)
    .bind(&helper)
    .bind(&note)
    .bind(&fp)
    .bind(actor)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else {
        return invalid("Đã có lần bảo trì giống hệt (cùng ngày, thiết bị, hình thức và nội dung).");
    };
    let summary = format!("Thêm lịch sử bảo trì {device_code} ({device_name}) ngày {}", dmy(date));
    tx.commit().await?;
    audit(main, actor, id, "CREATE", &summary).await?;
    hang_cho::them_moi(main, actor, ghi_sheet::BAO_TRI, &device_code, &fp).await?;
    Ok(format!("Đã thêm lần bảo trì {device_code} ngày {}.", dmy(date)))
}

pub async fn delete_entry(main: &PgPool, actor: Uuid, id: &str) -> Result<String, HistoryError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let Ok(uuid) = Uuid::parse_str(id.trim()) else {
        return invalid("Mã dòng không hợp lệ.");
    };
    let mut tx = pool.begin().await?;
    type Row = (String, NaiveDate, String, String, Option<String>, Option<String>, Option<Uuid>, serde_json::Value);
    let row: Option<Row> = sqlx::query_as(
        "SELECT equipment_code, performed_on, origin, fingerprint, content, form, source_id, to_jsonb(l) \
         FROM maintenance_log_entries l WHERE id = $1 FOR UPDATE",
    )
    .bind(uuid)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((code, date, origin, van_tay, content, form, source_id, du_lieu)) = row else {
        return invalid("Không tìm thấy dòng này (có thể đã bị xóa).");
    };
    sqlx::query("DELETE FROM maintenance_log_entries WHERE id = $1").bind(uuid).execute(&mut *tx).await?;
    tx.commit().await?;
    audit(main, actor, uuid, "DELETE", &format!("Xóa lịch sử bảo trì {code} ngày {}", dmy(date))).await?;
    let ngay = dmy(date);
    let mo_ta = match content.or(form) {
        Some(t) => format!("{ngay} ({t})"),
        None => ngay.clone(),
    };
    let xoa = LanBaoTriDaXoa { ma: code.clone(), van_tay, mo_ta, source_id, tu_sheet: origin == ORIGIN_SHEET, du_lieu };
    let cho_duyet = hang_cho::xoa_bao_tri(main, actor, xoa).await?;
    let them = if cho_duyet { " Dòng trên Google Sheet chờ Admin duyệt xóa." } else { "" };
    Ok(format!("Đã xóa lần bảo trì {code} ngày {ngay}.{them}"))
}

/// Hoạt động gần đây (nhật ký thay đổi dữ liệu): trang chủ và Tổng quan dùng chung.
/// Sự kiện tài khoản (entity_type = 'user') là thông tin quản trị nên không hiện ở đây.
pub async fn recent_activity(pool: &PgPool) -> Result<Vec<crate::api::dashboard::RecentItem>, sqlx::Error> {
    let rows: Vec<(Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT h.summary, \
                to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
         WHERE h.entity_type <> 'user' \
         ORDER BY h.created_at DESC LIMIT 6",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(summary, when, who)| crate::api::dashboard::RecentItem { summary, when, who })
        .collect())
}
