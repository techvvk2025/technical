//! Shared UI building blocks (one file each). Pages assemble them; they do not belong to any single page.

pub mod card_frame;
mod mau;
pub mod date_input;
pub mod day;
pub mod device_picker;
pub mod dialog;
pub mod export_buttons;
pub mod theo_quyen;
pub mod filter_box;
pub mod load_error;
pub mod missing_groups;
pub mod nut_an_hien;
pub mod period;
pub mod period_select;
pub mod section_card;
pub mod stat_tile;
pub mod text_fold;
pub mod tong_quan;

pub use mau::mau_theo_ten;
pub use card_frame::{APP_CELL, APP_CELL_LABEL, APP_FRAME, APP_STRIP, CardError, CardFrame, CardLoading, CardNote, CardProgress, CardStat, CardStats};
pub use date_input::DateInput;
pub use device_picker::{DeviceChoice, DevicePicker};
pub use dialog::{close_on_escape, Dialog, DialogActions, DialogSize};
pub use export_buttons::ExportButtons;
pub use theo_quyen::TheoQuyen;
pub use filter_box::{FilterBox, FilterBoxPlaceholder};
pub use load_error::{err_text, errors_visible, sees_errors, CardLoadError, LoadError};
pub use missing_groups::MissingGroups;
pub use nut_an_hien::NutAnHien;
pub use period::{Ky, Period, PeriodQuery};
pub use period_select::{provide_period_years, use_period_query, PeriodQueryHandle, PeriodSelect};
pub use section_card::SectionCard;
pub use stat_tile::StatTile;
pub use tong_quan::{overview_page, BlockGrid, OverviewList, OverviewRow, StatGrid, TodoItem, Tone, ROWS_MAX};
