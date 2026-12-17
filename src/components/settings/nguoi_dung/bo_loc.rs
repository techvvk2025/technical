//! Pure filter rules of the Người dùng tab: search text, role, department and the status buttons (with their counts).
//! No signals here, so the rules are unit tested and behave the same on the server and in the browser.

use crate::api::settings::{AccountItem, ROLES};
use crate::components::ui::text_fold::fold;

/// Query value of `?bo_phan=` that selects the accounts without a department (link from the Bộ phận tab).
pub(super) const UNASSIGNED_PARAM: &str = "chua-phan";

/// The five status buttons, in the order of the desktop mock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StatusChip {
    Active,
    Locked,
    MustChange,
    NeverLoggedIn,
    All,
}

impl StatusChip {
    /// Desktop order; index = position in `chip_counts`.
    pub(super) const ALL: [StatusChip; 5] = [
        StatusChip::Active,
        StatusChip::Locked,
        StatusChip::MustChange,
        StatusChip::NeverLoggedIn,
        StatusChip::All,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            StatusChip::Active => "Hoạt động",
            StatusChip::Locked => "Đã khóa",
            StatusChip::MustChange => "Chưa đặt mật khẩu",
            StatusChip::NeverLoggedIn => "Chưa từng đăng nhập",
            StatusChip::All => "Tổng tài khoản",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum DeptFilter {
    All,
    Unassigned,
    Id(String),
}

impl DeptFilter {
    /// Value of the matching `<option>`: "" = all, "chua-phan" = no department, otherwise the department id.
    pub(super) fn option_value(&self) -> String {
        match self {
            DeptFilter::All => String::new(),
            DeptFilter::Unassigned => UNASSIGNED_PARAM.to_string(),
            DeptFilter::Id(id) => id.clone(),
        }
    }

    pub(super) fn from_option_value(v: &str) -> DeptFilter {
        match v {
            "" => DeptFilter::All,
            UNASSIGNED_PARAM => DeptFilter::Unassigned,
            id => DeptFilter::Id(id.to_string()),
        }
    }
}

pub(super) fn in_chip(a: &AccountItem, chip: StatusChip) -> bool {
    match chip {
        StatusChip::Active => a.is_active,
        StatusChip::Locked => !a.is_active,
        // No password yet (new / reset by Admin) or still on an old temporary password
        StatusChip::MustChange => a.is_active && (a.password_unset || a.must_change_password),
        StatusChip::NeverLoggedIn => a.is_active && a.last_login.is_empty(),
        StatusChip::All => true,
    }
}

/// Search + role + department. `text_folded` is already trimmed and folded; `role` "" = every role.
pub(super) fn base_match(a: &AccountItem, text_folded: &str, role: &str, dept: &DeptFilter) -> bool {
    let text_ok = text_folded.is_empty()
        || fold(&a.full_name).contains(text_folded)
        || fold(&a.username).contains(text_folded);
    let role_ok = role.is_empty() || a.role == role;
    let dept_ok = match dept {
        DeptFilter::All => true,
        DeptFilter::Unassigned => a.department_id.is_empty(),
        DeptFilter::Id(id) => &a.department_id == id,
    };
    text_ok && role_ok && dept_ok
}

/// Counts for the five buttons, over the rows that pass `base_match` (not over the chosen button).
pub(super) fn chip_counts(list: &[AccountItem], text_folded: &str, role: &str, dept: &DeptFilter) -> [usize; 5] {
    let mut counts = [0usize; 5];
    for a in list.iter().filter(|a| base_match(a, text_folded, role, dept)) {
        for (i, chip) in StatusChip::ALL.iter().enumerate() {
            if in_chip(a, *chip) {
                counts[i] += 1;
            }
        }
    }
    counts
}

/// Rows to show, in the order the server gave them.
pub(super) fn filtered(
    list: Vec<AccountItem>,
    text_folded: &str,
    role: &str,
    dept: &DeptFilter,
    chip: StatusChip,
) -> Vec<AccountItem> {
    list.into_iter()
        .filter(|a| base_match(a, text_folded, role, dept) && in_chip(a, chip))
        .collect()
}

/// Roles (in `ROLES` order) of the accounts that pass the other filters: search, department and status button.
/// The role box itself is not applied to its own list.
pub(super) fn role_facets(list: &[AccountItem], text_folded: &str, dept: &DeptFilter, chip: StatusChip) -> Vec<&'static str> {
    ROLES
        .iter()
        .copied()
        .filter(|code| {
            list.iter()
                .any(|a| a.role == *code && base_match(a, text_folded, "", dept) && in_chip(a, chip))
        })
        .collect()
}

/// Departments of the accounts that pass the other filters (search, role, status button): (id, name) sorted by
/// folded name, and whether some of those accounts have no department. The department box is not applied to itself.
pub(super) fn dept_facets(
    list: &[AccountItem],
    text_folded: &str,
    role: &str,
    chip: StatusChip,
) -> (Vec<(String, String)>, bool) {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut has_unassigned = false;
    for a in list.iter().filter(|a| base_match(a, text_folded, role, &DeptFilter::All) && in_chip(a, chip)) {
        if a.department_id.is_empty() {
            has_unassigned = true;
        } else if !out.iter().any(|(id, _)| *id == a.department_id) {
            out.push((a.department_id.clone(), a.department_name.clone()));
        }
    }
    out.sort_by_key(|(_, name)| fold(name));
    (out, has_unassigned)
}

/// The chosen department stays in the box even when no account passes the other filters any more.
pub(super) fn keep_selected_dept(list: &[AccountItem], opts: &mut Vec<(String, String)>, dept: &DeptFilter) {
    if let DeptFilter::Id(id) = dept {
        if !opts.iter().any(|(o, _)| o == id) {
            let name = list
                .iter()
                .find(|a| &a.department_id == id)
                .map(|a| a.department_name.clone())
                .unwrap_or_else(|| id.clone());
            opts.push((id.clone(), name));
        }
    }
}

/// A department filter whose department no longer has any account (the last one was deleted or moved) goes back to
/// "all", otherwise the select would show an empty box and the table nothing.
pub(super) fn settle_dept(list: &[AccountItem], dept: &DeptFilter) -> DeptFilter {
    match dept {
        DeptFilter::Id(id) if !list.iter().any(|a| &a.department_id == id) => DeptFilter::All,
        other => other.clone(),
    }
}

/// "?tab=users&bo_phan=chua-phan" (any parameter order) -> `Unassigned`; anything else -> `All`.
pub(super) fn dept_from_search(search: &str) -> DeptFilter {
    let found = search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .any(|(k, v)| k == "bo_phan" && v == UNASSIGNED_PARAM);
    if found {
        DeptFilter::Unassigned
    } else {
        DeptFilter::All
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acc(name: &str, user: &str, role: &str, dept: (&str, &str), active: bool, must: bool, login: &str) -> AccountItem {
        AccountItem {
            id: user.to_string(),
            username: user.to_string(),
            full_name: name.to_string(),
            role: role.to_string(),
            must_change_password: false,
            password_unset: must,
            is_active: active,
            last_login: login.to_string(),
            created: String::new(),
            is_me: false,
            lock_minutes: 0,
            department_id: dept.0.to_string(),
            department_name: dept.1.to_string(),
            department_color: String::new(),
            is_head: false,
            open_repairs: 0,
        }
    }

    /// Seven accounts like the mock: one locked, one without a password yet (never logged in).
    fn sample() -> Vec<AccountItem> {
        let kt = ("d-kt", "Kỹ thuật");
        let bp = ("d-bp", "Buồng phòng");
        let bep = ("d-bep", "Bếp");
        let none = ("", "");
        let mut temp_locked = acc("Đỗ Văn Nam", "namdv", "EDITOR", kt, true, false, "13/12/2026 10:00");
        temp_locked.lock_minutes = 12;
        vec![
            acc("Lê Minh Quân", "quanlm", "ADMIN", kt, true, false, "14/12/2026 08:12"),
            acc("Phạm Thu Hà", "hapt", "EDITOR", kt, true, false, "14/12/2026 07:55"),
            temp_locked,
            acc("Hoàng Đức Trí", "tridh", "VIEWER", kt, true, false, "12/12/2026 09:00"),
            acc("Nguyễn Thị Bếp", "bepnt", "VIEWER", bep, false, false, "01/12/2026 09:00"),
            acc("Trần Văn Phòng", "phongtv", "VIEWER", bp, true, false, "10/12/2026 09:00"),
            acc("Vũ Mới Tạo", "moivt", "VIEWER", none, true, true, ""),
        ]
    }

    #[test]
    fn old_temporary_password_counts_as_not_set() {
        let mut l = sample();
        l[1].must_change_password = true; // hapt still on an old temporary password
        assert_eq!(chip_counts(&l, "", "", &DeptFilter::All)[2], 2);
        l[1].is_active = false; // locked accounts are not counted
        assert_eq!(chip_counts(&l, "", "", &DeptFilter::All)[2], 1);
    }

    #[test]
    fn tc01_counts() {
        let l = sample();
        assert_eq!(chip_counts(&l, "", "", &DeptFilter::All), [6, 1, 1, 1, 7]);
        // VIEWER only: tri, bep(locked), phong, moi(new)
        assert_eq!(chip_counts(&l, "", "VIEWER", &DeptFilter::All), [3, 1, 1, 1, 4]);
        assert_eq!(chip_counts(&l, "", "", &DeptFilter::Id("d-kt".into())), [4, 0, 0, 0, 4]);
        assert_eq!(chip_counts(&l, "", "", &DeptFilter::Unassigned), [1, 0, 1, 1, 1]);
        assert_eq!(chip_counts(&l, "", "ADMIN", &DeptFilter::Unassigned), [0, 0, 0, 0, 0]);
    }

    #[test]
    fn tc02_search_folds_accents_and_case() {
        let l = sample();
        let tri = &l[3];
        for q in ["tri", "TRI", "trí", "tridh", "  tri  "] {
            let t = fold(q.trim());
            assert!(base_match(tri, &t, "", &DeptFilter::All), "{q}");
        }
        assert!(!l.iter().any(|a| base_match(a, "xyz", "", &DeptFilter::All)));
        // "tri" must not match unrelated people
        assert_eq!(filtered(sample(), "tri", "", &DeptFilter::All, StatusChip::All).len(), 1);
    }

    #[test]
    fn tc03_chips_keep_server_order() {
        let ids = |c| {
            filtered(sample(), "", "", &DeptFilter::All, c).into_iter().map(|a| a.username).collect::<Vec<_>>()
        };
        assert_eq!(ids(StatusChip::All).len(), 7);
        assert_eq!(ids(StatusChip::Active), ["quanlm", "hapt", "namdv", "tridh", "phongtv", "moivt"]);
        assert_eq!(ids(StatusChip::Locked), ["bepnt"]);
        assert_eq!(ids(StatusChip::MustChange), ["moivt"]);
        assert_eq!(ids(StatusChip::NeverLoggedIn), ["moivt"]);
    }

    #[test]
    fn tc04_dept_from_search() {
        assert_eq!(dept_from_search("?tab=users&bo_phan=chua-phan"), DeptFilter::Unassigned);
        assert_eq!(dept_from_search("?bo_phan=chua-phan&tab=users"), DeptFilter::Unassigned);
        assert_eq!(dept_from_search("?tab=users"), DeptFilter::All);
        assert_eq!(dept_from_search(""), DeptFilter::All);
        assert_eq!(dept_from_search("?bo_phan=khac"), DeptFilter::All);
    }

    #[test]
    fn tc05_dept_facets_unique_sorted() {
        let (opts, unassigned) = dept_facets(&sample(), "", "", StatusChip::All);
        let names: Vec<_> = opts.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names, ["Bếp", "Buồng phòng", "Kỹ thuật"]);
        assert!(unassigned);
    }

    /// A: EDITOR/Bếp, B: VIEWER/Kỹ thuật, C: ADMIN/no department (AC-01..03 of TASK-214)
    fn abc() -> Vec<AccountItem> {
        vec![
            acc("A", "a", "EDITOR", ("d-bep", "Bếp"), true, false, "x"),
            acc("B", "b", "VIEWER", ("d-kt", "Kỹ thuật"), true, false, "x"),
            acc("C", "c", "ADMIN", ("", ""), true, false, "x"),
        ]
    }

    #[test]
    fn tc01_role_facets_follow_department() {
        let l = abc();
        assert_eq!(role_facets(&l, "", &DeptFilter::All, StatusChip::All), ["ADMIN", "EDITOR", "VIEWER"]);
        assert_eq!(role_facets(&l, "", &DeptFilter::Id("d-bep".into()), StatusChip::All), ["EDITOR"]);
        assert_eq!(role_facets(&l, "", &DeptFilter::Unassigned, StatusChip::All), ["ADMIN"]);
    }

    #[test]
    fn tc01_dept_facets_follow_role() {
        let l = abc();
        let (o, u) = dept_facets(&l, "", "VIEWER", StatusChip::All);
        assert_eq!(o, [("d-kt".to_string(), "Kỹ thuật".to_string())]);
        assert!(!u);
        let (o, u) = dept_facets(&l, "", "ADMIN", StatusChip::All);
        assert!(o.is_empty());
        assert!(u);
    }

    #[test]
    fn tc01_chip_and_text_narrow_both_boxes() {
        let mut l = abc();
        l[1].is_active = false; // only B locked
        assert_eq!(role_facets(&l, "", &DeptFilter::All, StatusChip::Locked), ["VIEWER"]);
        let (o, u) = dept_facets(&l, "", "", StatusChip::Locked);
        assert_eq!(o.len(), 1);
        assert!(!u);
        // text "a" matches the full name / user name of A only
        assert_eq!(role_facets(&l, "a", &DeptFilter::All, StatusChip::All), ["EDITOR"]);
        // the role box ignores itself: chip "All" with department Kỹ thuật still lists VIEWER only
        assert_eq!(role_facets(&l, "", &DeptFilter::Id("d-kt".into()), StatusChip::All), ["VIEWER"]);
    }

    #[test]
    fn keep_selected_dept_appends_missing() {
        let l = abc();
        let (mut o, _) = dept_facets(&l, "", "VIEWER", StatusChip::All);
        keep_selected_dept(&l, &mut o, &DeptFilter::Id("d-bep".into()));
        assert_eq!(o.len(), 2);
        assert_eq!(o[1].1, "Bếp");
    }

    #[test]
    fn settle_dept_resets_vanished_department() {
        let l = sample();
        assert_eq!(settle_dept(&l, &DeptFilter::Id("d-kt".into())), DeptFilter::Id("d-kt".into()));
        assert_eq!(settle_dept(&l, &DeptFilter::Id("d-gone".into())), DeptFilter::All);
        assert_eq!(settle_dept(&l, &DeptFilter::Unassigned), DeptFilter::Unassigned);
        assert_eq!(settle_dept(&l, &DeptFilter::All), DeptFilter::All);
    }

    #[test]
    fn dept_option_value_round_trip() {
        for d in [DeptFilter::All, DeptFilter::Unassigned, DeptFilter::Id("x".into())] {
            assert_eq!(DeptFilter::from_option_value(&d.option_value()), d);
        }
    }
}
