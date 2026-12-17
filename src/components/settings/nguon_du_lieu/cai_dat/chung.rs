//! Shared types, texts and pure helpers of the Cài đặt tab (key list, app list, class constants).

use leptos::prelude::*;

use crate::api::google_keys::{AppKeyItem, GoogleKeyItem};

/// Section letter (`a`..`e`) to open from `?muc=` of the URL. Missing, empty or unknown => `None` (all closed).
pub(super) fn muc_from_search(search: &str) -> Option<char> {
    let value = search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("muc="))?;
    let mut chars = value.chars();
    let c = chars.next()?.to_ascii_lowercase();
    (chars.next().is_none() && ('a'..='e').contains(&c)).then_some(c)
}

pub(super) type Loaded<T> = Resource<Result<T, ServerFnError>>;

/// The two key lists of the tab, read once per view of Nguồn dữ liệu (created in `DataSourcesPanel`) and shared by
/// the button dot, section A, section B and TASK-217. `keys_rev` += 1 reloads both.
#[derive(Clone, Copy)]
pub(in crate::components::settings::nguon_du_lieu) struct KeysCtx {
    pub keys: Loaded<Vec<GoogleKeyItem>>,
    pub app_keys: Loaded<Vec<AppKeyItem>>,
    pub keys_rev: RwSignal<u32>,
}

/// A key dialog opened from section A.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum KeyDialog {
    Add,
    Replace(GoogleKeyItem),
}

/// Delete confirmation target: the key plus the Default key (apps move to it).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DeleteTarget {
    pub item: GoogleKeyItem,
    pub default_key: Option<GoogleKeyItem>,
}

/// App codes (same as `google_keys::GoogleApp::as_str`) with the label shown to the user, in display order.
pub(super) const APPS: &[(&str, &str)] = &[
    ("maintenance", "Bảo trì"),
    ("suachua", "MAINTENANCE REQUIRED"),
    ("events", "Lịch tiệc"),
    ("hoso", "Hồ sơ"),
    ("nangluong", "Năng Lượng"),
    ("common_data", "Dữ liệu chung"),
];

/// TASK-199 (Dữ liệu chung) sets this to `true` when the app exists in main.
const COMMON_DATA_READY: bool = false;

/// Is the app part of the product now? The first four always; Năng Lượng when `apps.rs` has it; Dữ liệu chung with TASK-199.
pub(super) fn app_present(code: &str) -> bool {
    match code {
        "maintenance" | "suachua" | "events" | "hoso" => true,
        "nangluong" => crate::apps::find("nangluong").is_some(),
        "common_data" => COMMON_DATA_READY,
        _ => false,
    }
}

pub(super) fn app_label(code: &str) -> &'static str {
    APPS.iter().find(|(c, _)| *c == code).map(|(_, l)| *l).unwrap_or("Ứng dụng khác")
}

/// Codes of the apps that exist now, in display order.
pub(super) fn present_apps() -> impl Iterator<Item = (&'static str, &'static str)> {
    APPS.iter().copied().filter(|(c, _)| app_present(c))
}

/// Labels of the apps (only the ones that exist now), in display order.
pub(super) fn app_labels(codes: &[String]) -> Vec<&'static str> {
    present_apps().filter(|(c, _)| codes.iter().any(|x| x == c)).map(|(_, l)| l).collect()
}

/// Date part of a `dd/mm/yyyy HH:MM` text.
pub(super) fn date_part(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

/// Status of a key as shown in the table: pill class, pill text, small line under the pill.
pub(super) fn status_text(k: &GoogleKeyItem) -> (&'static str, &'static str, String) {
    match k.ok {
        Some(false) => {
            let since = if k.error_since.is_empty() { String::new() } else { format!("từ {}", k.error_since) };
            ("bg-ui-late-bg text-ui-late-ink", "✖ Lỗi", since)
        }
        Some(true) => ("bg-[#e5f2ea] text-[#1d5e37]", "✔ Kết nối được", k.last_ok_at.clone()),
        None => ("bg-ui-chip text-ui-muted", "Chưa kiểm tra", String::new()),
    }
}

/// Small line of a phone card: "Kiểm tra <t> · Tải lên <date> · <who>" or "Lỗi từ <t> · Tải lên …".
pub(super) fn card_line(k: &GoogleKeyItem) -> String {
    let first = match k.ok {
        Some(false) if !k.error_since.is_empty() => format!("Lỗi từ {}", k.error_since),
        Some(false) => "Lỗi".to_string(),
        Some(true) if !k.last_ok_at.is_empty() => format!("Kiểm tra {}", k.last_ok_at),
        _ => "Chưa kiểm tra".to_string(),
    };
    let mut line = format!("{first} · Tải lên {}", date_part(&k.uploaded_at));
    if !k.uploaded_by_name.is_empty() {
        line.push_str(" · ");
        line.push_str(&k.uploaded_by_name);
    }
    line
}

/// "hai ứng dụng này" style count for the delete warning.
pub(super) fn apps_phrase(n: usize) -> String {
    match n {
        1 => "ứng dụng này".to_string(),
        2 => "hai ứng dụng này".to_string(),
        n => format!("{n} ứng dụng này"),
    }
}

pub(super) const SMALL_BTN: &str = "min-h-[30px] whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink transition hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const ACCENT_BTN: &str = "min-h-[30px] whitespace-nowrap rounded-lg border-0 bg-ui-accent-2 px-2.5 text-xs font-semibold text-ui-surface transition hover:bg-ui-accent disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const ADD_BTN: &str = "min-h-[30px] whitespace-nowrap rounded-lg border border-ui-accent-2 bg-ui-surface px-2.5 text-xs font-semibold text-ui-accent transition hover:bg-ui-accent-bg-soft";
pub(super) const APP_CHIP: &str = "inline-flex h-[22px] items-center whitespace-nowrap rounded-full bg-ui-chip px-2 text-[11px] text-ui-ink";
pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";
pub(super) const LABEL: &str = "mb-1 block text-[13px] font-semibold text-ui-ink";
pub(super) const FIELD: &str = "h-10 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink focus:border-ui-accent-2 focus:outline-none";
pub(super) const CANCEL_BTN: &str = "h-10 rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink-3 hover:bg-ui-chip-soft";
pub(super) const MAIN_BTN: &str = "h-10 rounded-[10px] bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface transition hover:bg-ui-accent disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const DANGER_BTN: &str = "h-10 rounded-[10px] bg-[#b42318] px-5 text-sm font-semibold text-ui-surface transition hover:bg-[#912018] disabled:cursor-not-allowed disabled:opacity-60";
pub(super) const ERROR_BOX: &str = "m-0 rounded-lg bg-ui-late-bg px-3.5 py-2.5 text-sm text-ui-late-ink";

#[cfg(test)]
mod tests {
    use super::*;

    fn key(ok: Option<bool>) -> GoogleKeyItem {
        GoogleKeyItem {
            id: "k".into(),
            name: "Khóa chính".into(),
            email: "a@fake.test".into(),
            is_default: true,
            ok,
            last_ok_at: "14/12/2026 14:05".into(),
            last_error: if ok == Some(false) { "invalid_grant".into() } else { String::new() },
            error_since: if ok == Some(false) { "14/12/2026 09:12".into() } else { String::new() },
            fail_count: 3,
            apps: vec!["maintenance".into(), "hoso".into()],
            uploaded_at: "02/12/2026 09:15".into(),
            uploaded_by_name: "Tuấn".into(),
        }
    }

    #[test]
    fn muc_from_search_cases() {
        assert_eq!(muc_from_search("?tab=sources&o=cai-dat&muc=e"), Some('e'));
        assert_eq!(muc_from_search("?muc=a&o=cai-dat"), Some('a'));
        assert_eq!(muc_from_search("muc=C"), Some('c'));
        assert_eq!(muc_from_search("?o=cai-dat"), None);
        assert_eq!(muc_from_search("?muc="), None);
        assert_eq!(muc_from_search("?muc=x"), None);
        assert_eq!(muc_from_search("?muc=ab"), None);
        assert_eq!(muc_from_search("?xmuc=e"), None);
    }

    #[test]
    fn apps_present_and_labels() {
        assert!(app_present("maintenance") && app_present("suachua") && app_present("events") && app_present("hoso"));
        assert_eq!(app_present("nangluong"), crate::apps::find("nangluong").is_some());
        assert!(!app_present("common_data"));
        assert!(!app_present("khac"));
        assert_eq!(app_label("suachua"), "MAINTENANCE REQUIRED");
        assert_eq!(app_label("khac"), "Ứng dụng khác");
        let codes = vec!["hoso".to_string(), "maintenance".to_string(), "common_data".to_string()];
        assert_eq!(app_labels(&codes), vec!["Bảo trì", "Hồ sơ"]);
    }

    #[test]
    fn status_three_states() {
        assert_eq!(status_text(&key(Some(true))).1, "✔ Kết nối được");
        assert_eq!(status_text(&key(Some(true))).2, "14/12/2026 14:05");
        let (_, t, sub) = status_text(&key(Some(false)));
        assert_eq!((t, sub.as_str()), ("✖ Lỗi", "từ 14/12/2026 09:12"));
        assert_eq!(status_text(&key(None)).1, "Chưa kiểm tra");
    }

    #[test]
    fn card_line_and_phrase() {
        assert_eq!(card_line(&key(Some(true))), "Kiểm tra 14/12/2026 14:05 · Tải lên 02/12/2026 · Tuấn");
        assert_eq!(card_line(&key(Some(false))), "Lỗi từ 14/12/2026 09:12 · Tải lên 02/12/2026 · Tuấn");
        let mut k = key(None);
        k.uploaded_by_name.clear();
        assert_eq!(card_line(&k), "Chưa kiểm tra · Tải lên 02/12/2026");
        assert_eq!(apps_phrase(1), "ứng dụng này");
        assert_eq!(apps_phrase(2), "hai ứng dụng này");
        assert_eq!(apps_phrase(3), "3 ứng dụng này");
    }
}
