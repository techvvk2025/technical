//! Numbers of the home card "Bảo trì" (current month).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceSummary {
    /// "Tháng 12/2026" (the current month, Vietnam time)
    pub label: String,
    pub done: i64,
    pub upcoming: i64,
    pub late: i64,
}

impl MaintenanceSummary {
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

/// Home card "Bảo trì": the current month. `None` = the user may not use `maintenance.overview` (card hidden).
#[server(name = GetMaintenanceSummary, prefix = "/api/maintenance")]
pub async fn maintenance_summary() -> Result<Option<MaintenanceSummary>, ServerFnError> {
    use crate::api::auth::{feature_allowed, require_user};
    use crate::components::ui::day::Day;
    use crate::components::ui::period::PeriodQuery;
    use crate::server::{auto_plan, db, maintenance_summary as counting};

    let user = require_user().await?;
    // Called during SSR the HTTP guard does not run: check the feature here too.
    if !feature_allowed(&user, "maintenance.overview").await? {
        return Ok(None);
    }
    let today = auto_plan::today_vn();
    let period = PeriodQuery::default().resolve(Day::from(today));
    let counts = counting::load(db::pool(), period, today).await.map_err(db_error)?;
    Ok(Some(MaintenanceSummary { label: period.label(), done: counts.done, upcoming: counts.upcoming, late: counts.late }))
}
