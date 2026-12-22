//! Numbers of the Maintenance overview page (`/bao-tri/tong-quan`) for one period.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// One column of the completion chart: a week of the month ("Tuần 1") or a month of the quarter ("Tháng 10").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bar {
    pub label: String,
    /// "07/12 – 13/12" for a week (clipped to the month), empty for a month column.
    pub range: String,
    pub done: i64,
    pub upcoming: i64,
    pub late: i64,
}

impl Bar {
    /// Planned jobs of the column.
    pub fn plan(&self) -> i64 {
        self.done + self.upcoming + self.late
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupProgress {
    pub name: String,
    pub done: i64,
    pub plan: i64,
}

/// A late job. `days` = 0 means due today.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LateRow {
    pub code: String,
    pub name: String,
    pub days: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DueRow {
    pub code: String,
    pub name: String,
    /// "dd/mm"
    pub due: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceOverview {
    /// "Tháng 12/2026" | "Quý 4/2026"
    pub label: String,
    pub quarter: bool,
    /// The whole period is after today: the chart shows the plan in sky blue instead of "Sắp đến hạn".
    pub future: bool,
    /// Same numbers as the home card for the same period.
    pub done: i64,
    pub upcoming: i64,
    pub late: i64,
    /// "Thiết bị đang quản lý": every device that is not hidden.
    pub devices: i64,
    pub bars: Vec<Bar>,
    pub groups: Vec<GroupProgress>,
    /// At most `min(late, 300)` rows.
    pub late_rows: Vec<LateRow>,
    pub upcoming_total: i64,
    /// At most 5 rows.
    pub upcoming_rows: Vec<DueRow>,
}

impl MaintenanceOverview {
    /// Planned jobs of the period: done + upcoming + late.
    pub fn plan(&self) -> i64 {
        self.done + self.upcoming + self.late
    }
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Maintenance overview of one period. `ky`/`nam` come raw from the URL and are re-validated here
/// (invalid or missing = current month/year). `None` = the user may not use `maintenance.overview`.
#[server(name = GetMaintenanceOverview, prefix = "/api/maintenance")]
pub async fn maintenance_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<MaintenanceOverview>, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::components::ui::day::Day;
    use crate::components::ui::period::{Ky, PeriodQuery, YEAR_MAX, YEAR_MIN};
    use crate::server::{auto_plan, db, maintenance_overview as overview};

    let user = require_user().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !feature_allowed(&user, "maintenance.overview").await? {
        return Ok(None);
    }
    let today = auto_plan::today_vn();
    let query = PeriodQuery {
        ky: ky.as_deref().and_then(Ky::parse),
        nam: nam.filter(|y| (YEAR_MIN..=YEAR_MAX).contains(y)),
    };
    let period = query.resolve(Day::from(today));
    overview::load(db::pool(), period, today).await.map(Some).map_err(db_error)
}
