//! Shared UI building blocks (one file each). Pages assemble them; they do not belong to any single page.

pub mod day;
pub mod period;
pub mod period_select;

pub use period::{Ky, Period, PeriodQuery};
pub use period_select::{use_period_query, PeriodSelect};
