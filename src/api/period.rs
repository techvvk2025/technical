//! Year list + today's date for the shared period select box (`components::ui::PeriodSelect`).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::ui::day::Day;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeriodYears {
    /// Years offered by the year select (earliest year with data .. next year).
    pub years: Vec<i32>,
    /// Today in Vietnam time, taken from the server so the server render and the browser agree on the default period.
    pub today: Day,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Year list for the period select box of one app (spec T14) plus today's date (Vietnam time).
/// One function serves five apps, so the app permission is checked inside, not by a URL prefix.
#[server(name = GetPeriodYears)]
pub async fn period_years(app: String) -> Result<PeriodYears, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::components::ui::period::year_range;
    use crate::server::apps::{app_visible, snapshot, Who};
    use crate::server::auto_plan::today_vn;
    use crate::server::db;

    let user = require_user().await?;
    if !["maintenance", "suachua", "events", "hoso", "nangluong"].contains(&app.as_str()) {
        return Err(ServerFnError::new("Ứng dụng không hợp lệ"));
    }
    let pool = db::pool();
    // Admin always passes `app_visible`, even when the app is switched off.
    let snap = snapshot(pool).await.map_err(db_error)?;
    if !app_visible(&snap, &app, &Who::of(&user)) {
        return Err(ServerFnError::new("Bạn không có quyền dùng ứng dụng này"));
    }
    let today = Day::from(today_vn());

    // `LEAST` ignores NULL; all NULL gives NULL, i.e. no data.
    let earliest_sql = match app.as_str() {
        // Phần 2: hai nhóm có thể ở hai database (`plan_page::earliest_year`)
        "maintenance" => None,
        "suachua" => Some(
            "SELECT EXTRACT(YEAR FROM (SELECT min(reported_at) FROM facility_repairs) AT TIME ZONE 'Asia/Ho_Chi_Minh')::int",
        ),
        "events" => Some(
            "SELECT EXTRACT(YEAR FROM LEAST((SELECT min(event_date) FROM events), \
             (SELECT min(event_date) FROM banquet_events)))::int",
        ),
        "nangluong" => Some("SELECT EXTRACT(YEAR FROM min(ngay))::int FROM nang_luong_ngay"),
        // Technical records live in Google Drive; the database has no record dates.
        _ => None,
    };
    // Lịch tiệc's tables belong to the data group "tiec", which may live on another database (Cài đặt › D)
    let events_pool = crate::server::databases::routing::pool_or("tiec", pool);
    let repairs_pool = crate::server::databases::routing::pool_or("phieu_yeu_cau", pool);
    let energy_pool = crate::server::databases::routing::pool_or("so_lieu_nang_luong", pool);
    let read_pool = match app.as_str() {
        "events" => &events_pool,
        "suachua" => &repairs_pool,
        "nangluong" => &energy_pool,
        _ => pool,
    };
    let earliest = match earliest_sql {
        Some(sql) => sqlx::query_scalar::<_, Option<i32>>(sql).fetch_one(read_pool).await.map_err(db_error)?,
        None if app == "maintenance" => crate::server::plan_page::earliest_year(pool).await.map_err(db_error)?,
        None => None,
    };
    Ok(PeriodYears { years: year_range(earliest, today.year), today })
}
