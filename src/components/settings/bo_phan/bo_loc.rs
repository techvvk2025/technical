//! Pure logic of the Bộ phận tab: search, filter, counts, palette. No Resource, no signals (unit tested).

use crate::api::departments::DepartmentItem;
use crate::api::settings::AccountItem;
use crate::components::ui::text_fold::fold;
use super::chung::PALETTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DeptFilter {
    Active,
    Stopped,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Counts {
    pub active: usize,
    pub stopped: usize,
    pub all: usize,
}

/// `folded` is the search text already passed through `fold`; empty = everything matches.
pub(super) fn matches_text(d: &DepartmentItem, folded: &str) -> bool {
    folded.is_empty() || fold(&d.name).contains(folded) || fold(&d.code).contains(folded)
}

/// Counts after the search (the filter button does not change them).
pub(super) fn counts(list: &[DepartmentItem], folded: &str) -> Counts {
    let found: Vec<&DepartmentItem> = list.iter().filter(|d| matches_text(d, folded)).collect();
    let active = found.iter().filter(|d| d.is_active).count();
    Counts { active, stopped: found.len() - active, all: found.len() }
}

/// Departments to show, server order kept.
pub(super) fn visible(list: Vec<DepartmentItem>, folded: &str, f: DeptFilter) -> Vec<DepartmentItem> {
    list.into_iter()
        .filter(|d| matches_text(d, folded))
        .filter(|d| match f {
            DeptFilter::Active => d.is_active,
            DeptFilter::Stopped => !d.is_active,
            DeptFilter::All => true,
        })
        .collect()
}

/// Accounts that belong to no department, locked ones included: the number must equal the rows the Người dùng tab
/// shows after the "chưa phân" link (that tab lists every account).
pub(super) fn unassigned(accounts: &[AccountItem]) -> usize {
    accounts.iter().filter(|a| a.department_id.is_empty()).count()
}

/// The 7 palette colours, plus `current` at the end when it is none of them (old data).
pub(super) fn palette_with(current: &str) -> Vec<String> {
    let mut list: Vec<String> = PALETTE.iter().map(|c| c.to_string()).collect();
    if !current.is_empty() && !PALETTE.iter().any(|c| c.eq_ignore_ascii_case(current)) {
        list.push(current.to_string());
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dept(name: &str, code: &str, active: bool) -> DepartmentItem {
        DepartmentItem {
            id: code.to_string(),
            name: name.to_string(),
            code: code.to_string(),
            description: String::new(),
            color: "#0f7c80".to_string(),
            is_active: active,
            members: 0,
            heads: vec![],
        }
    }

    fn sample() -> Vec<DepartmentItem> {
        vec![dept("Bếp", "BEP", true), dept("Kỹ thuật", "KT", true), dept("Kho cũ", "KHO", false)]
    }

    #[test]
    fn search_ignores_accents_case_and_matches_code() {
        let list = sample();
        assert!(matches_text(&list[0], &fold("bep")));
        assert!(matches_text(&list[0], &fold("BẾP")));
        assert!(matches_text(&list[1], &fold("kt")));
        assert!(matches_text(&list[1], &fold("ky thuat")));
        assert!(!matches_text(&list[0], &fold("zzz")));
        assert!(matches_text(&list[0], ""));
    }

    #[test]
    fn counts_follow_search() {
        let list = sample();
        let c = counts(&list, "");
        assert_eq!((c.active, c.stopped, c.all), (2, 1, 3));
        let c = counts(&list, "k");
        assert_eq!((c.active, c.stopped, c.all), (1, 1, 2));
    }

    #[test]
    fn visible_filters_each_group_and_keeps_order() {
        let names = |f| visible(sample(), "", f).into_iter().map(|d| d.code).collect::<Vec<_>>();
        assert_eq!(names(DeptFilter::Active), ["BEP", "KT"]);
        assert_eq!(names(DeptFilter::Stopped), ["KHO"]);
        assert_eq!(names(DeptFilter::All), ["BEP", "KT", "KHO"]);
        assert!(visible(sample(), "zzz", DeptFilter::All).is_empty());
    }

    #[test]
    fn palette_adds_unknown_colour_only() {
        assert_eq!(palette_with("#38bdf8").len(), 8);
        assert_eq!(palette_with("#38bdf8")[7], "#38bdf8");
        assert_eq!(palette_with("#0F7C80").len(), 7);
        assert_eq!(palette_with("").len(), 7);
    }

    fn account(active: bool, dept: &str) -> AccountItem {
        AccountItem {
            id: "u".into(),
            username: "u".into(),
            full_name: "U".into(),
            role: "VIEWER".into(),
            must_change_password: false,
            is_active: active,
            password_unset: false,
            last_login: String::new(),
            created: String::new(),
            is_me: false,
            lock_minutes: 0,
            department_id: dept.into(),
            department_name: String::new(),
            department_color: String::new(),
            is_head: false,
            open_repairs: 0,
        }
    }

    #[test]
    fn unassigned_counts_locked_skips_assigned() {
        let list = vec![account(true, ""), account(true, ""), account(false, ""), account(true, "d1")];
        assert_eq!(unassigned(&list), 3);
    }
}
