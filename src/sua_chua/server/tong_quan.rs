//! Số liệu trang Tổng quan MAINTENANCE REQUIRED. Quyền xem và nhóm trạng thái dùng chung với danh sách (`repo.rs`).

use super::repo::{self, Actor};
use crate::components::ui::{OverviewRow, Tone};
use crate::sua_chua::api::{RepairFilter, RepairItem, RepairOverview, TAB_WAITING};
use crate::sua_chua::logic;
use chrono::NaiveDate;
use sqlx::PgPool;

const ROWS_MAX: i64 = crate::components::ui::tong_quan::ROWS_MAX;

pub async fn load(main: &PgPool, a: &Actor, f: &RepairFilter, today: NaiveDate) -> Result<RepairOverview, sqlx::Error> {
    let waiting_tab = RepairFilter { tab: TAB_WAITING.to_string(), ..Default::default() };
    let (sum, closed, pending, (new_total, new)) = tokio::try_join!(
        repo::summary(main, a),
        repo::closed_count(main, a, f),
        repo::export_items(main, a, &waiting_tab, ROWS_MAX),
        repo::reported_items(main, a, f, ROWS_MAX),
    )?;
    let period = repo::period_of(f);
    Ok(RepairOverview {
        waiting: sum.waiting,
        in_progress: sum.in_progress,
        pending_approval: sum.pending_approval,
        ky: period.map(|p| p.ky.label()).unwrap_or_default(),
        label: period.map(|p| p.label()).unwrap_or_default(),
        closed,
        pending_rows: pending.iter().map(|i| OverviewRow { cells: vec![i.code.clone(), content(i), i.location.clone(), i.claimer.clone().unwrap_or_default(), status(i)], tone: tone(&i.status), href: None }).collect(),
        new_total,
        new_rows: new.iter().map(|i| OverviewRow { cells: vec![i.code.clone(), content(i), i.department.clone(), status(i), when(&i.reported_at, today)], tone: tone(&i.status), href: None }).collect(),
    })
}

fn status(i: &RepairItem) -> String {
    logic::status_text(&i.status, i.confirm_status.as_deref(), i.pending.as_deref())
}

/// "Tên thiết bị / chỗ hỏng · mô tả".
fn content(i: &RepairItem) -> String {
    [i.target.trim(), i.description.trim()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn tone(status: &str) -> Tone {
    match status {
        "OPEN" => Tone::Warn,
        "PROPOSE_SCRAP" => Tone::Late,
        "IN_PROGRESS" | "DONE" => Tone::Ok,
        _ => Tone::Plain,
    }
}

/// "dd/mm/yyyy HH:MM" -> hôm nay "HH:MM", năm nay "dd/mm", năm khác "dd/mm/yyyy".
fn when(full: &str, today: NaiveDate) -> String {
    let (date, time) = full.split_once(' ').unwrap_or((full, ""));
    if date == today.format("%d/%m/%Y").to_string() {
        time.to_string()
    } else {
        date.strip_suffix(&today.format("/%Y").to_string()).unwrap_or(date).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luc_bao_ghi_gon() {
        let t = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        assert_eq!(when("23/12/2026 09:12", t), "09:12");
        assert_eq!(when("13/12/2026 09:12", t), "13/12");
        assert_eq!(when("23/12/2025 09:12", t), "23/12/2025");
    }
}
