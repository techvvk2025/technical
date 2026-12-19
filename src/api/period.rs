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
/// One function serves four apps, so the app permission is checked inside, not by a URL prefix.
#[server(name = GetPeriodYears)]
pub async fn period_years(app: String) -> Result<PeriodYears, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::components::ui::period::year_range;
    use crate::server::apps::{app_visible, snapshot, Who};
    use crate::server::auto_plan::today_vn;
    use crate::server::db;

    let user = require_user().await?;
    if !["maintenance", "suachua", "events", "hoso"].contains(&app.as_str()) {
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
        "maintenance" => Some(
            "SELECT EXTRACT(YEAR FROM LEAST((SELECT min(performed_on) FROM maintenance_log_entries), \
             (SELECT min(recorded_on) FROM repair_log_entries)))::int",
        ),
        "suachua" => Some(
            "SELECT EXTRACT(YEAR FROM (SELECT min(reported_at) FROM facility_repairs) AT TIME ZONE 'Asia/Ho_Chi_Minh')::int",
        ),
        "events" => Some(
            "SELECT EXTRACT(YEAR FROM LEAST((SELECT min(event_date) FROM events), \
             (SELECT min(event_date) FROM banquet_events)))::int",
        ),
        // Technical records live in Google Drive; the database has no record dates.
        _ => None,
    };
    // Lịch tiệc's tables belong to the data group "tiec", which may live on another database (Cài đặt › D)
    let events_pool = crate::server::databases::routing::pool_or("tiec", pool);
    let read_pool = if app == "events" { &events_pool } else { pool };
    let earliest = match earliest_sql {
        Some(sql) => sqlx::query_scalar::<_, Option<i32>>(sql).fetch_one(read_pool).await.map_err(db_error)?,
        None => None,
    };
    Ok(PeriodYears { years: year_range(earliest, today.year), today })
}
