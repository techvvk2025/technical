//! Số liệu trang Tổng quan Hồ sơ, tính từ đúng danh sách của trang Danh sách hồ sơ (bảng nhớ tạm 1 giờ).

use crate::components::ui::day::{parse_dmy, Day};
use crate::components::ui::tong_quan::due_label;
use crate::components::ui::{OverviewRow, PeriodQuery, TodoItem, Tone};
use crate::ho_so::api::{ItemRow, ListView, RecordsOverview};
use leptos::prelude::ServerFnError;

/// Kỳ chứa hôm nay: mọi hồ sơ hết hạn + sắp hết hạn (khớp hai ô số). Kỳ khác: hồ sơ có ngày hết hạn trong kỳ đó.
pub fn build(list: &ListView, query: PeriodQuery) -> RecordsOverview {
    let Some(today) = parse_dmy(&list.today) else { return RecordsOverview::default() };
    let period = query.resolve(today);
    let current = period.contains(today);
    let mut renew: Vec<(Day, &ItemRow)> = list
        .rows
        .iter()
        .filter_map(|r| parse_dmy(&r.end).map(|d| (d, r)))
        .filter(|(d, r)| if current { needs_renewal(r) } else { period.contains(*d) })
        .collect();
    renew.sort_by_key(|(d, _)| (d.year, d.month, d.day));
    let mut kinds: Vec<(String, i64, i64)> = Vec::new();
    for r in &list.rows {
        let name = if r.kind.trim().is_empty() { "Chưa ghi loại" } else { r.kind.trim() };
        let i = kinds.iter().position(|k| k.0.to_lowercase() == name.to_lowercase()).unwrap_or_else(|| {
            kinds.push((name.to_string(), 0, 0));
            kinds.len() - 1
        });
        kinds[i].1 += needs_renewal(r) as i64;
        kinds[i].2 += 1;
    }
    kinds.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
    RecordsOverview {
        configured: list.configured,
        problem: list.problem.clone(),
        counts: list.counts.clone(),
        renew_total: renew.len() as i64,
        renew_note: if current { "hết hạn trước".to_string() } else { format!("hết hạn trong {}", period.label()) },
        renew: renew
            .into_iter()
            .take(crate::components::ui::tong_quan::ROWS_MAX as usize)
            .map(|(_, r)| OverviewRow { cells: vec![r.name.clone(), r.kind.clone(), r.end.clone(), r.label.clone()], tone: tone(&r.status), href: Some(format!("/ho-so/{}", r.key)) })
            .collect(),
        kinds,
    }
}

/// Ô "Cần xử lý hôm nay": hồ sơ hết hạn, sắp hết hạn.
pub async fn viec_hom_nay(kinds: &[&str]) -> Result<Vec<TodoItem>, ServerFnError> {
    Ok(super::service::home_list().await?.map(|l| todo(&l, kinds)).unwrap_or_default())
}

fn todo(list: &ListView, kinds: &[&str]) -> Vec<TodoItem> {
    let Some(today) = parse_dmy(&list.today) else { return Vec::new() };
    list.rows
        .iter()
        .filter_map(|r| {
            let (kind, status) = match r.status.as_str() {
                "r" => ("hoso.expired", "Hết hạn"),
                "a" => ("hoso.soon", "Sắp hết hạn"),
                _ => return None,
            };
            let end = parse_dmy(&r.end)?;
            kinds.contains(&kind).then(|| TodoItem {
                at: end.iso(),
                work: r.name.clone(),
                due: due_label(end, today),
                status: status.to_string(),
                tone: tone(&r.status),
                href: Some(format!("/ho-so/{}", r.key)),
            })
        })
        .collect()
}

fn needs_renewal(r: &ItemRow) -> bool {
    matches!(r.status.as_str(), "r" | "a")
}

fn tone(status: &str) -> Tone {
    match status {
        "r" => Tone::Late,
        "a" => Tone::Warn,
        "g" => Tone::Ok,
        _ => Tone::Plain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ho_so::api::Counts;

    fn row(name: &str, kind: &str, end: &str, status: &str) -> ItemRow {
        ItemRow { key: name.into(), stt: String::new(), name: name.into(), kind: kind.into(), priority: String::new(), priority_class: String::new(), freq: String::new(), start: String::new(), end: end.into(), status: status.into(), label: String::new(), days: 0, has_file: false, price: String::new(), note: String::new() }
    }

    #[test]
    fn can_gia_han_theo_ky_va_theo_loai() {
        let rows = vec![row("a", "Kiểm định", "05/01/2027", "a"), row("b", "kiểm định", "28/11/2026", "r"), row("c", "Giấy phép", "10/06/2027", "g"), row("d", "", "", "n")];
        let list = ListView { configured: true, problem: None, today: "23/12/2026".into(), soon_days: 60, counts: Counts { expired: 1, soon: 1, valid: 1, no_date: 1, total: 4 }, rows, kinds: vec![], can_add: false };
        let names = |o: &RecordsOverview| o.renew.iter().map(|r| r.cells[0].clone()).collect::<Vec<_>>();
        let now = build(&list, PeriodQuery::default());
        assert_eq!((names(&now), now.renew_total), (vec!["b".to_string(), "a".to_string()], 2));
        assert_eq!(names(&build(&list, PeriodQuery::from_raw(Some("t6"), Some(2027)))), ["c"]);
        assert!(build(&list, PeriodQuery::from_raw(Some("t3"), Some(2027))).renew.is_empty());
        assert_eq!(now.kinds, [("Kiểm định".to_string(), 2, 2), ("Giấy phép".to_string(), 0, 1), ("Chưa ghi loại".to_string(), 0, 1)]);
        assert_eq!(now.counts.total, 4);
        let t = |k: &[&str]| todo(&list, k).into_iter().map(|t| (t.work, t.due, t.status)).collect::<Vec<_>>();
        assert_eq!(t(&["hoso.expired"]), [("b".to_string(), "28/11".to_string(), "Hết hạn".to_string())]);
        assert_eq!(t(&["hoso.soon"]), [("a".to_string(), "05/01/2027".to_string(), "Sắp hết hạn".to_string())]);
    }
}
