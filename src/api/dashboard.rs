//! Shared types kept from the old overview page (the page and `dashboard_data` were replaced by TASK-122).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupCount {
    pub name: String,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecentItem {
    pub summary: Option<String>,
    pub when: String,
    pub who: Option<String>,
}
