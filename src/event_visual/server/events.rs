use super::{internal, pool};
use crate::event_visual::api::{DayCol, EventDetail, EventSummary, WeekView};
use beo_parser::Beo;
use chrono::{Datelike, Duration, NaiveDate, NaiveTime, Utc, Weekday};
use leptos::prelude::ServerFnError;
use sqlx::PgPool;

const LABELS: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];

pub(super) fn today_vn() -> NaiveDate {
    (Utc::now() + Duration::hours(7)).date_naive()
}

pub(super) fn iso(d: NaiveDate) -> (i32, u32) {
    let w = d.iso_week();
    (w.year(), w.week())
}

pub(super) fn fmt(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Cùng số tuần của năm `year`; nếu năm đó không có tuần 53 thì lùi về tuần cuối.
pub(super) fn clamp_week(year: i32, week: u32) -> (i32, u32) {
    let mut w = week.clamp(1, 53);
    while w > 1 && NaiveDate::from_isoywd_opt(year, w, Weekday::Mon).is_none() {
        w -= 1;
    }
    (year, w)
}

pub async fn week_view(year: Option<i32>, week: Option<u32>) -> Result<WeekView, ServerFnError> {
    let today = today_vn();
    let (cy, cw) = iso(today);
    let (year, week) = match (year, week) {
        (Some(y), Some(w)) if (2000..=2100).contains(&y) => clamp_week(y, w),
        _ => (cy, cw),
    };
    let monday = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon)
        .ok_or_else(|| ServerFnError::new("Tuần không hợp lệ."))?;
    let sunday = monday + Duration::days(6);

    let days = (0..7)
        .map(|i| {
            let d = monday + Duration::days(i);
            DayCol {
                date: d.format("%Y-%m-%d").to_string(),
                label: LABELS[i as usize].to_string(),
                display: fmt(d),
            }
        })
        .collect();

    let rows: Vec<(i64, NaiveDate, i32, String, String, String)> = sqlx::query_as(
        "SELECT id, event_date, slot, event_type, event_name, location FROM events \
         WHERE event_date BETWEEN $1 AND $2 \
         ORDER BY event_date, slot, event_start NULLS LAST, id",
    )
    .bind(monday)
    .bind(sunday)
    .fetch_all(&pool())
    .await
    .map_err(internal)?;
    let events = rows
        .into_iter()
        .map(|(id, d, slot, event_type, event_name, location)| EventSummary {
            id,
            date: d.format("%Y-%m-%d").to_string(),
            slot,
            event_type,
            event_name,
            location
        })
        .collect();

    Ok(WeekView {
        year,
        week,
        today: today.format("%Y-%m-%d").to_string(),
        days,
        events,
        prev_week: iso(monday - Duration::days(7)),
        next_week: iso(monday + Duration::days(7)),
        prev_year: clamp_week(year - 1, week),
        next_year: clamp_week(year + 1, week),
    })
}

type DetailRow = (
    i64,
    Option<String>,
    i32,
    NaiveDate,
    i32,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    String,
    Option<String>,
);

pub async fn get_event(id: i64) -> Result<EventDetail, ServerFnError> {
    let row: Option<DetailRow> = sqlx::query_as(
        "SELECT id, contract_no, revision, event_date, slot, event_type, event_name, guide_info, \
         setup_time, event_time, location, technical, \
         to_char(updated_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
         pdf IS NOT NULL, banner, layout_code \
         FROM events WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool())
    .await
    .map_err(internal)?;
    let Some((
        id,
        contract_no,
        revision,
        date,
        slot,
        event_type,
        event_name,
        guide_info,
        setup_time,
        event_time,
        location,
        technical,
        updated_at,
        has_pdf,
        banner,
        _layout_code,
    )) = row
    else {
        return Err(ServerFnError::new("Không tìm thấy tiệc này."));
    };
    let info = super::stage_info::load_one(id).await?;
    Ok(EventDetail {
        id,
        contract_no: contract_no.unwrap_or_default(),
        revision,
        date: fmt(date),
        weekday: LABELS[date.weekday().num_days_from_monday() as usize].to_string(),
        slot,
        event_type,
        event_name,
        guide_info,
        setup_time,
        event_time,
        location,
        technical,
        updated_at,
        has_pdf,
        file_qua_cu: super::don_file::qua_cu(date, today_vn()),
        week: iso(date),
        banner,
        skew: info.skew_key(),
        has_layout: info.has_layout,
        layout_diffs: info.diffs.clone(),
        tech_notes: info.tech_notes(),
        tiles: info.tiles,
    })
}

/// Phản hồi PDF lỗi: câu báo chữ thường (hiện được trong khung xem PDF, L026) thay cho trang trống.
fn pdf_error(status: axum::http::StatusCode, message: &'static str) -> axum::response::Response {
    use axum::{http::header, response::IntoResponse};
    (status, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], message).into_response()
}

/// `?dl=1` = tải file về máy; không có thì mở trong trình xem của app.
#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct PdfQuery {
    dl: Option<String>,
}

/// Phiên đăng nhập, và quyền "Tải phiếu BEO / layout" khi tải. Quyền xem do lớp chặn theo đường dẫn kiểm (`apps.rs`).
async fn pdf_guard(headers: &axum::http::HeaderMap, download: bool) -> Result<(), axum::response::Response> {
    use axum::http::StatusCode;
    let Some(user) = super::auth::http_user(headers).await else {
        return Err(pdf_error(StatusCode::UNAUTHORIZED, PDF_LOGIN));
    };
    if !download {
        return Ok(());
    }
    match crate::api::auth::feature_allowed(&user, "events.beo_download").await {
        Ok(true) => Ok(()),
        Ok(false) => Err(pdf_error(StatusCode::FORBIDDEN, "Bạn không được tải file này.")),
        Err(_) => Err(pdf_error(StatusCode::INTERNAL_SERVER_ERROR, PDF_READ_ERROR)),
    }
}

fn pdf_ok(bytes: Vec<u8>, file_name: &'static str, download: bool) -> axum::response::Response {
    use axum::{http::header, response::IntoResponse};
    let disposition = format!("{}; filename=\"{file_name}\"", if download { "attachment" } else { "inline" });
    ([(header::CONTENT_TYPE, "application/pdf".to_string()), (header::CONTENT_DISPOSITION, disposition)], bytes).into_response()
}

const PDF_LOGIN: &str = "Phiên đăng nhập đã hết. Tải lại trang để đăng nhập lại.";
const PDF_READ_ERROR: &str = "Không đọc được PDF. Thử lại sau ít phút.";

/// PDF phiếu BEO của tiệc `id`, đọc ở database đang giữ nhóm Tiệc (`pool`). `None` = không có tiệc hoặc chưa có PDF.
pub async fn read_pdf(pool: &PgPool, id: i64) -> Result<Option<Vec<u8>>, sqlx::Error> {
    let row: Option<Option<Vec<u8>>> = sqlx::query_scalar("SELECT pdf FROM events WHERE id = $1").bind(id).fetch_optional(pool).await?;
    Ok(row.flatten())
}

/// File layout đi kèm phiếu lệch của tiệc `id`, đọc ở database đang giữ nhóm Tiệc (`pool`). `None` = không có, hoặc đã xoá vì quá cũ.
pub async fn read_layout_pdf(pool: &PgPool, id: i64) -> Result<Option<Vec<u8>>, sqlx::Error> {
    sqlx::query_scalar("SELECT pdf FROM event_layouts WHERE event_id = $1 AND octet_length(pdf) > 0").bind(id).fetch_optional(pool).await
}

/// GET /events/{id}/pdf: trả PDF gốc, chỉ cho người đã đăng nhập. Đọc ở database của nhóm Tiệc (L026: trước đây
/// đọc nhầm database chính, nên khi nhóm Tiệc ở database phụ khung PDF báo "từ chối kết nối").
pub async fn pdf_handler(
    axum::extract::State(main): axum::extract::State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    axum::extract::Query(q): axum::extract::Query<PdfQuery>,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::http::StatusCode;
    let download = q.dl.is_some();
    if let Err(r) = pdf_guard(&headers, download).await {
        return r;
    }
    let pool = crate::server::databases::routing::pool_or("tiec", &main);
    match read_pdf(&pool, id).await {
        Ok(Some(bytes)) => pdf_ok(bytes, "beo.pdf", download),
        Ok(None) => match super::don_file::phieu_qua_cu(&pool, id).await {
            Ok(true) => pdf_error(StatusCode::GONE, crate::event_visual::api::FILE_QUA_CU),
            _ => pdf_error(StatusCode::NOT_FOUND, "Không tìm thấy PDF của tiệc này."),
        },
        Err(e) => {
            tracing::error!("đọc PDF: {e}");
            pdf_error(StatusCode::INTERNAL_SERVER_ERROR, PDF_READ_ERROR)
        }
    }
}

/// GET /events/{id}/layout-pdf: file layout đi kèm phiếu lệch, chỉ cho người đã đăng nhập. Đọc ở database của nhóm Tiệc.
pub async fn layout_pdf_handler(
    axum::extract::State(main): axum::extract::State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    axum::extract::Query(q): axum::extract::Query<PdfQuery>,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::http::StatusCode;
    let download = q.dl.is_some();
    if let Err(r) = pdf_guard(&headers, download).await {
        return r;
    }
    let pool = crate::server::databases::routing::pool_or("tiec", &main);
    match read_layout_pdf(&pool, id).await {
        Ok(Some(bytes)) => pdf_ok(bytes, "layout.pdf", download),
        Ok(None) => match super::don_file::phieu_qua_cu(&pool, id).await {
            Ok(true) => pdf_error(StatusCode::GONE, crate::event_visual::api::FILE_QUA_CU),
            _ => pdf_error(StatusCode::NOT_FOUND, "Không tìm thấy file layout của tiệc này."),
        },
        Err(e) => {
            tracing::error!("đọc PDF layout: {e}");
            pdf_error(StatusCode::INTERNAL_SERVER_ERROR, PDF_READ_ERROR)
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum UpsertResult {
    Inserted,
    Updated,
    /// Phiếu cũ hơn bản đã lưu nên bỏ qua.
    SkippedOlder,
}

/// Khóa nhận diện tiệc: số hợp đồng; nếu thiếu thì dùng ngày + giờ + vị trí.
pub fn event_key(b: &Beo) -> String {
    match &b.contract_no {
        Some(c) if !c.trim().is_empty() => c.trim().to_uppercase(),
        _ => format!(
            "nokey|{}|{}|{}",
            b.event_date,
            b.event_start.map(|t| t.format("%H:%M").to_string()).unwrap_or_default(),
            b.location.to_uppercase()
        ),
    }
}

pub fn slot_of(b: &Beo) -> i32 {
    let t: NaiveTime = b
        .event_start
        .or(b.setup_start)
        .unwrap_or_else(|| NaiveTime::from_hms_opt(11, 0, 0).unwrap());
    beo_parser::slot_for(t) as i32
}

/// Thêm mới, hoặc ghi đè nếu trùng số hợp đồng và phiếu mới có LẦN >= bản đã lưu.
pub async fn upsert(
    pool: &PgPool,
    b: &Beo,
    pdf: Option<&[u8]>,
) -> Result<UpsertResult, sqlx::Error> {
    let row: Option<(bool,)> = sqlx::query_as(
        "INSERT INTO events (event_key, contract_no, appendix_no, revision, event_date, slot, \
            event_type, event_name, guide_info, setup_time, event_time, event_start, event_end, \
            location, technical, pdf, banner, layout_code, guests_guaranteed, guests_reserve, \
            menu_text, drinks_text, arrangement_text, service_text, specifics_text, beo_ban_doc) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$26) \
         ON CONFLICT (event_key) DO UPDATE SET \
            contract_no = EXCLUDED.contract_no, appendix_no = EXCLUDED.appendix_no, \
            revision = EXCLUDED.revision, event_date = EXCLUDED.event_date, slot = EXCLUDED.slot, \
            event_type = EXCLUDED.event_type, event_name = EXCLUDED.event_name, \
            guide_info = EXCLUDED.guide_info, setup_time = EXCLUDED.setup_time, \
            event_time = EXCLUDED.event_time, event_start = EXCLUDED.event_start, \
            event_end = EXCLUDED.event_end, location = EXCLUDED.location, \
            technical = EXCLUDED.technical, pdf = COALESCE(EXCLUDED.pdf, events.pdf), \
            banner = EXCLUDED.banner, layout_code = EXCLUDED.layout_code, \
            guests_guaranteed = EXCLUDED.guests_guaranteed, guests_reserve = EXCLUDED.guests_reserve, \
            menu_text = EXCLUDED.menu_text, drinks_text = EXCLUDED.drinks_text, \
            arrangement_text = EXCLUDED.arrangement_text, service_text = EXCLUDED.service_text, \
            specifics_text = EXCLUDED.specifics_text, beo_ban_doc = EXCLUDED.beo_ban_doc, \
            updated_at = now() \
         WHERE events.revision <= EXCLUDED.revision \
         RETURNING (xmax = 0)",
    )
    .bind(event_key(b))
    .bind(&b.contract_no)
    .bind(&b.appendix_no)
    .bind(b.revision)
    .bind(b.event_date)
    .bind(slot_of(b))
    .bind(&b.event_type)
    .bind(&b.event_name)
    .bind(&b.guide_info)
    .bind(&b.setup_time)
    .bind(&b.event_time)
    .bind(b.event_start)
    .bind(b.event_end)
    .bind(&b.location)
    .bind(&b.technical)
    .bind(pdf)
    .bind(&b.banner)
    .bind(&b.layout_code)
    .bind(b.guests_guaranteed)
    .bind(b.guests_reserve)
    .bind(&b.menu)
    .bind(&b.drinks)
    .bind(&b.arrangement)
    .bind(&b.service_style)
    .bind(&b.specifics)
    .bind(beo_parser::BAN_DOC)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        Some((true,)) => UpsertResult::Inserted,
        Some((false,)) => UpsertResult::Updated,
        None => UpsertResult::SkippedOlder,
    })
}

/// Phiếu lệch (theo dòng Layout) hay không.
pub fn is_skewed(b: &Beo) -> bool {
    b.layout_code
        .as_deref()
        .and_then(beo_parser::LayoutCode::from_stored)
        .map(|c| c.skew() != beo_parser::Skew::Standard)
        .unwrap_or(false)
}

/// Lưu file layout PDF của phiếu (ghi đè bản cũ) cùng số đo đọc được từ bản vẽ.
/// `read` là kết quả đọc bản vẽ; không đọc được thì vẫn lưu file để người dùng mở xem.
pub async fn store_layout(
    pool: &PgPool,
    b: &Beo,
    file_name: &str,
    pdf: &[u8],
    read: Option<&beo_parser::drawing::LayoutRead>,
) -> Result<bool, sqlx::Error> {
    let Some(id) = sqlx::query_scalar::<_, i64>("SELECT id FROM events WHERE event_key = $1")
        .bind(event_key(b))
        .fetch_optional(pool)
        .await?
    else {
        return Ok(false);
    };
    let stage = read.and_then(|r| r.stage);
    let catwalk = read.and_then(|r| r.catwalk);
    let gap = read.and_then(|r| r.gap.as_ref());
    let gap_side = gap.and_then(|g| g.side.key()).map(String::from);
    sqlx::query(
        "INSERT INTO event_layouts (event_id, file_name, pdf, stage_w, stage_l, catwalk_w, catwalk_l, gap_side, gap_m) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) \
         ON CONFLICT (event_id) DO UPDATE SET file_name = EXCLUDED.file_name, pdf = EXCLUDED.pdf, \
            stage_w = EXCLUDED.stage_w, stage_l = EXCLUDED.stage_l, catwalk_w = EXCLUDED.catwalk_w, \
            catwalk_l = EXCLUDED.catwalk_l, gap_side = EXCLUDED.gap_side, gap_m = EXCLUDED.gap_m, saved_at = now()",
    )
    .bind(id)
    .bind(file_name)
    .bind(pdf)
    .bind(stage.map(|d| d.width))
    .bind(stage.map(|d| d.length))
    .bind(catwalk.map(|d| d.width))
    .bind(catwalk.map(|d| d.length))
    .bind(gap_side)
    .bind(gap.map(|g| g.meters))
    .execute(pool)
    .await?;
    Ok(true)
}

#[cfg(test)]
pub(super) use tests::{beo as mau_beo, scratch_pool as db_scratch};

#[cfg(test)]
mod tests {
    use super::*;

    pub(in crate::event_visual::server) fn beo(contract: Option<&str>) -> Beo {
        Beo {
            contract_no: contract.map(String::from),
            appendix_no: None,
            revision: 1,
            event_date: NaiveDate::from_ymd_opt(2026, 11, 29).unwrap(),
            event_type: "HAPPY WEDDING".into(),
            event_name: String::new(),
            guide_info: String::new(),
            setup_time: String::new(),
            setup_start: None,
            event_time: String::new(),
            event_start: NaiveTime::from_hms_opt(18, 0, 0),
            event_end: None,
            location: "Felix 1".into(),
            technical: String::new(),
            banner: String::new(),
            layout_code: None,
            guests_guaranteed: Some(300),
            guests_reserve: Some(20),
            specifics: String::new(),
            menu: String::new(),
            drinks: String::new(),
            arrangement: String::new(),
            service_style: String::new(),
            warnings: vec![],
        }
    }

    #[test]
    fn key_prefers_contract() {
        assert_eq!(event_key(&beo(Some(" pe/261129/007 "))), "PE/261129/007");
        assert_eq!(event_key(&beo(None)), "nokey|2026-11-29|18:00|FELIX 1");
    }

    #[test]
    fn slot_defaults() {
        assert_eq!(slot_of(&beo(None)), 18);
    }

    #[test]
    fn week_clamp_and_nav() {
        // 2027 không có tuần 53
        assert_eq!(clamp_week(2027, 53), (2027, 52));
        // 2026 có tuần 53
        assert_eq!(clamp_week(2026, 53), (2026, 53));
        // 29/11/2026 là Chủ nhật tuần 48 (ISO)
        assert_eq!(iso(NaiveDate::from_ymd_opt(2026, 11, 29).unwrap()), (2026, 48));
    }

    // ---- Thử với PostgreSQL thật (chỉ chạy khi có TEST_DATABASE_URL). Dùng schema riêng, không đụng bảng của test khác.

    pub(in crate::event_visual::server) async fn scratch_pool(schema: &str) -> Option<PgPool> {
        let url = std::env::var("TEST_DATABASE_URL").ok()?;
        let admin = sqlx::postgres::PgPoolOptions::new().max_connections(1).connect(&url).await.ok()?;
        sqlx::query(&format!("DROP SCHEMA IF EXISTS {schema} CASCADE")).execute(&admin).await.ok()?;
        sqlx::query(&format!("CREATE SCHEMA {schema}")).execute(&admin).await.ok()?;
        let path = format!("SET search_path TO {schema}");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(1)
            .after_connect(move |c, _| {
                let path = path.clone();
                Box::pin(async move {
                    sqlx::query(&path).execute(&mut *c).await?;
                    Ok(())
                })
            })
            .connect(&url)
            .await
            .ok()?;
        for sql in [
            include_str!("../../../migrations/0008_event_visual.sql"),
            include_str!("../../../migrations/0016_stage_layout.sql"),
            include_str!("../../../migrations_nhom/tiec/0002_so_khach_beo.sql"),
            include_str!("../../../migrations_nhom/tiec/0003_o_beo_bep_fb.sql"),
            include_str!("../../../migrations_nhom/tiec/0004_o_beo_cu_the.sql"),
            include_str!("../../../migrations_nhom/tiec/0005_ban_doc_beo.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&pool).await.ok()?;
        }
        Some(pool)
    }

    #[tokio::test]
    async fn skewed_beo_keeps_banner_code_and_layout_with_measurements() {
        let Some(pool) = scratch_pool("t_stage_layout").await else {
            eprintln!("bỏ qua: không có TEST_DATABASE_URL");
            return;
        };
        let bytes: &[u8] = include_bytes!("../../../crates/beo-parser/tests/fixtures/layout-right.pdf");
        let read = beo_parser::drawing::read_layout(bytes).expect("đọc layout mẫu");

        let mut b = beo(Some("PE/261219/001"));
        b.technical = "- Sân khấu: 6m x 3m6 x 0.6m\n- Catwalk: 1m2 x 4m8 x 0.4m".into();
        b.banner = "Phông màn sân khấu vôn trắng".into();
        b.layout_code = Some("4766_667".into());
        assert!(is_skewed(&b));
        assert_eq!(upsert(&pool, &b, Some(b"%PDF-beo")).await.unwrap(), UpsertResult::Inserted);
        assert!(store_layout(&pool, &b, "Layout.pdf", bytes, Some(&read)).await.unwrap());

        let (id, banner, code): (i64, String, Option<String>) =
            sqlx::query_as("SELECT id, banner, layout_code FROM events").fetch_one(&pool).await.unwrap();
        assert_eq!((banner.as_str(), code.as_deref()), ("Phông màn sân khấu vôn trắng", Some("4766_667")));
        let guests: (Option<i32>, Option<i32>) =
            sqlx::query_as("SELECT guests_guaranteed, guests_reserve FROM events").fetch_one(&pool).await.unwrap();
        assert_eq!(guests, (Some(300), Some(20)));

        let infos = super::super::stage_info::load_with(&pool, &[id]).await.unwrap();
        let i = &infos[&id];
        assert_eq!(i.skew_key().as_deref(), Some("right"));
        assert!(i.has_layout && i.from_layout);
        assert_eq!(i.gap.as_ref().map(|g| (g.side.as_str(), g.meters)), Some(("right", read.gap.as_ref().unwrap().meters)));
        assert_eq!(i.tiles.stage.as_ref().map(|t| (t.large, t.small)), Some((7, 1)));

        // Lưu lại lần nữa (quét lại) ghi đè, không nhân đôi.
        assert_eq!(upsert(&pool, &b, Some(b"%PDF-beo")).await.unwrap(), UpsertResult::Updated);
        assert!(store_layout(&pool, &b, "Layout2.pdf", bytes, Some(&read)).await.unwrap());
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM event_layouts").fetch_one(&pool).await.unwrap();
        assert_eq!(n, 1);

        // Phiếu chuẩn: không lệch, không có layout.
        let mut std_beo = beo(Some("PE/261219/002"));
        std_beo.layout_code = Some("6665_5665".into());
        assert!(!is_skewed(&std_beo));
        upsert(&pool, &std_beo, None).await.unwrap();
        let sid: i64 = sqlx::query_scalar("SELECT id FROM events WHERE contract_no = 'PE/261219/002'").fetch_one(&pool).await.unwrap();
        let s = &super::super::stage_info::load_with(&pool, &[sid]).await.unwrap()[&sid];
        assert!(s.skew.is_none() && !s.has_layout);

        // Xóa phiếu thì layout đi theo.
        sqlx::query("DELETE FROM events WHERE id = $1").bind(id).execute(&pool).await.unwrap();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM event_layouts").fetch_one(&pool).await.unwrap();
        assert_eq!(n, 0);
        sqlx::query("DROP SCHEMA t_stage_layout CASCADE").execute(&pool).await.unwrap();
    }
}

/// Kiểm thử tích hợp với database thật (cần DATABASE_URL và samples/beo-sample-29-11.pdf).
/// Chạy: cargo test -p event-visual --features ssr -- --ignored --nocapture
#[cfg(test)]
mod db_tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn import_sample_and_override_by_revision() {
        let _ = dotenvy::dotenv();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
        sqlx::migrate!("../../migrations").run(&pool).await.unwrap();

        let path = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("samples/beo-sample-29-11.pdf");
        let bytes = std::fs::read(path).unwrap();
        let sample = beo_parser::parse_beo_pdf(&bytes).unwrap();
        assert_eq!(sample.revision, 3);

        // Dọn bản cũ của chính tiệc này để test lặp lại được.
        sqlx::query("DELETE FROM events WHERE event_key = $1")
            .bind(event_key(&sample)).execute(&pool).await.unwrap();

        assert_eq!(upsert(&pool, &sample, Some(bytes.as_slice())).await.unwrap(), UpsertResult::Inserted);

        // Phiếu LẦN 2 (cũ hơn lần 3 đã lưu) phải bị bỏ qua.
        let mut older = sample.clone();
        older.revision = 2;
        older.event_type = "BAN CU".into();
        assert_eq!(upsert(&pool, &older, Some(bytes.as_slice())).await.unwrap(), UpsertResult::SkippedOlder);

        // Phiếu LẦN 4 ghi đè, không tạo thêm dòng.
        let mut newer = sample.clone();
        newer.revision = 4;
        newer.event_name = "TEN MOI".into();
        assert_eq!(upsert(&pool, &newer, Some(bytes.as_slice())).await.unwrap(), UpsertResult::Updated);
        let (n, name, rev): (i64, String, i32) = sqlx::query_as(
            "SELECT count(*) OVER (), event_name, revision FROM events WHERE event_key = $1",
        ).bind(event_key(&sample)).fetch_one(&pool).await.unwrap();
        assert_eq!((n, name.as_str(), rev), (1, "TEN MOI", 4));

        // Tiệc khác hợp đồng, cùng ngày cùng giờ: thêm mới.
        let mut other = sample.clone();
        other.contract_no = Some("TEST/OTHER/001".into());
        assert_eq!(upsert(&pool, &other, Some(bytes.as_slice())).await.unwrap(), UpsertResult::Inserted);
        sqlx::query("DELETE FROM events WHERE event_key = 'TEST/OTHER/001'").execute(&pool).await.unwrap();

        // Cuối cùng nạp lại đúng dữ liệu thật (lần 3) để dùng thử trên web: lần 3 < 4 nên xóa trước.
        sqlx::query("DELETE FROM events WHERE event_key = $1").bind(event_key(&sample)).execute(&pool).await.unwrap();
        assert_eq!(upsert(&pool, &sample, Some(bytes.as_slice())).await.unwrap(), UpsertResult::Inserted);
        println!("OK: đã nạp phiếu 29/11 vào database");
    }
}

pub async fn get_stage(id: i64) -> Result<crate::event_visual::api::StageView, ServerFnError> {
    use crate::event_visual::api::{DimsDto, StageView};
    let e = get_event(id).await?;
    let info = super::stage_info::load_one(id).await?;
    let dto = |d: beo_parser::Dims| DimsDto {
        width: d.width,
        length: d.length,
        height: d.height,
    };
    let title = if e.event_name.is_empty() {
        e.event_type.clone()
    } else {
        format!("{} · {}", e.event_type, e.event_name)
    };
    Ok(StageView {
        id: e.id,
        title,
        date: e.date,
        location: e.location,
        stage: info.stage.map(dto),
        catwalk: info.catwalk.map(dto),
        sources: info.sources,
        skew: info.skew.and_then(|s| s.key()).map(String::from),
        layout_code: info.layout_code.clone(),
        has_layout: info.has_layout,
        from_layout: info.from_layout,
        gap: info.gap,
        tiles: info.tiles,
        layout_rows: info
            .layout_code
            .as_deref()
            .and_then(beo_parser::LayoutCode::from_stored)
            .map(|c| (c.rows().0 as u32, c.rows().1 as u32)),
    })
}
// lấy thông tin từ google sheet banquet