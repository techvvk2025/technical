//! Hằng class, hàm thuần dùng chung cho tab Nguồn dữ liệu (ô chọn từ URL, luật chấm màu, nhãn).

use leptos::prelude::*;
use crate::api::google_keys::{AppKeyItem, GoogleKeyItem};
use crate::api::sheet_sources::{SheetCheckResult, SheetSourceItem};
use crate::ho_so::api::SettingsView as HoSoSettings;
use crate::sua_chua::api::SettingsView as SuaChuaSettings;

pub(super) const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";

pub(super) const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";

pub(super) const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

pub(super) const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const ROW_PRIMARY_CLASS: &str = "h-9 rounded-lg bg-cyan-400 px-3 text-xs font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";

pub(super) const SMALL_BTN_CLASS: &str = "h-9 rounded-lg border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

/// Lưới 5 cột của hàng nguồn và hàng tiêu đề cột (Nguồn · Trạng thái · Tự đồng bộ · Lần gần nhất · nút).
pub(super) const ROW_GRID: &str = "grid grid-cols-[minmax(10.625rem,2fr)_5.625rem_minmax(10.625rem,1.2fr)_minmax(13.75rem,2.2fr)_16.875rem] items-start gap-x-4";

pub(super) const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

pub(super) fn kind_label(kind: &str) -> &'static str {
    match kind {
        "equipment" => "Danh sách thiết bị",
        "maintenance_log" => "Lịch sử bảo trì",
        "repair_log" => "Lịch sử sửa chữa",
        "banquet" => "Lịch Banquet",
        crate::api::du_lieu_chung::KIND => "Dữ liệu chung",
        k => crate::nang_luong::cot::theo_kind(k).map_or("Khác", |f| f.ten),
    }
}

/// ID dài rút gọn cho dễ nhìn: `1AbCdE…xYz9`. ID chỉ gồm ký tự ASCII (đã kiểm tra ở server).
/// Chu kỳ tự đồng bộ cho người đọc.
pub(super) fn interval_label(m: i32) -> String {
    match m {
        m if m < 60 => format!("Mỗi {m} phút"),
        m if m % 1440 == 0 => format!("Mỗi {} ngày", m / 1440),
        m if m % 60 == 0 => format!("Mỗi {} giờ", m / 60),
        m => format!("Mỗi {m} phút"),
    }
}

/// Các chu kỳ cho chọn (phút), khớp `server::sync_schedule::INTERVAL_CHOICES` (file đó chỉ có trên server).
pub(super) const INTERVAL_CHOICES: [i32; 9] = [5, 15, 30, 60, 180, 360, 720, 1440, 10080];

pub(super) fn short_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    if chars.len() <= 14 {
        return id.to_string();
    }
    let head: String = chars[..6].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

/// Các nguồn đang mở "Chi tiết lỗi" (giữ ở ngoài hàng để làm mới danh sách không làm khung tự đóng).
#[derive(Clone, Copy)]
pub(super) struct OpenDetails(pub RwSignal<Vec<String>>);

/// Các nhóm đang mở "Hướng dẫn cài đặt" (theo loại nguồn). Giữ ở ngoài nhóm để làm mới danh sách không làm hướng dẫn tự đóng.
#[derive(Clone, Copy)]
pub(super) struct OpenGuides(pub RwSignal<Vec<&'static str>>);

/// Kết quả "Kiểm tra kết nối" vừa chạy, theo id nguồn. Giữ ở ngoài hàng để làm mới danh sách (đổi chu kỳ của hàng khác...)
/// không làm mất kết quả của các hàng còn lại.
#[derive(Clone, Copy)]
pub(super) struct CheckResults(pub RwSignal<std::collections::HashMap<String, SheetCheckResult>>);

/// Tên tab của vùng đọc ("Sheet1!A:Z" -> "Sheet1"); rỗng nếu vùng không ghi tab (đọc tab đầu).
pub(super) fn tab_of(range: &str) -> String {
    match range.split_once('!') {
        Some((tab, _)) => tab.trim().trim_matches('\'').to_string(),
        None => String::new(),
    }
}

/// Link mở sheet; có gid và ô thì nhảy đúng ô. Sheet ID đã được kiểm ở máy chủ (chỉ ký tự an toàn).
pub(super) fn sheet_url(sheet_id: &str, gid: Option<i64>, cell: &str) -> String {
    let base = format!("https://docs.google.com/spreadsheets/d/{sheet_id}/edit");
    match (gid, cell.is_empty()) {
        (Some(g), false) => format!("{base}#gid={g}&range={cell}"),
        (Some(g), true) => format!("{base}#gid={g}"),
        (None, _) => base,
    }
}

/// Chữ cột của một ô ("D37" -> "D").
pub(super) fn cell_column(cell: &str) -> String {
    cell.chars().take_while(|c| c.is_ascii_alphabetic()).collect()
}

/// Nhãn khớp cột của một nguồn: `None` nếu chưa có kết quả; `Some((ổn?, chữ))`.
/// `key_error`: the key of the app is failing, so an unreadable sheet is the key's fault, not the sheet's.
pub(super) fn match_label(item: &SheetSourceItem, key_error: bool) -> Option<(bool, String)> {
    if item.header_unreadable {
        let text = if key_error { "Khóa của ứng dụng bị lỗi" } else { "Không đọc được sheet" };
        return Some((false, text.to_string()));
    }
    let (expected, matched) = (item.header_expected?, item.header_matched?);
    if item.missing_required.is_empty() {
        Some((
            true,
            if matched == expected { format!("Đủ {expected}/{expected} cột") } else { format!("Đủ cột bắt buộc · {matched}/{expected} cột") },
        ))
    } else {
        Some((false, format!("Thiếu cột {}", item.missing_required.join(", "))))
    }
}

/// Link của chữ lỗi khóa và của "thêm ở tab Cài đặt": mục A (Khóa Google) của tab Cài đặt.
pub(super) const KEYS_TAB_HREF: &str = "/settings?tab=sources&o=cai-dat&muc=a";

/// Chữ thay câu lỗi của lượt đồng bộ/kiểm tra khi lỗi do khóa của ứng dụng.
pub(super) const KEY_ERROR_TEXT: &str = "Khóa của ứng dụng bị lỗi — xem tab Cài đặt";

/// Khóa của ứng dụng đang dùng, để ghi ở dòng nguồn (TASK-217).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShareInfo {
    pub key_name: String,
    pub email: String,
    /// Khóa đang có lỗi (`last_error`): lượt lỗi của nguồn ghi "Khóa của ứng dụng bị lỗi".
    pub key_error: bool,
}

/// Khóa mà ứng dụng `app` (`maintenance`, `events`, ...) đang dùng: khóa đã chọn riêng, hoặc khóa Mặc định.
/// `None` = không có khóa nào dùng được (chưa có khóa). Dùng chung cho các ô MR / Hồ sơ / Năng Lượng / Dữ liệu chung.
pub(crate) fn share_for(app: &str, keys: &[GoogleKeyItem], app_keys: &[AppKeyItem]) -> Option<ShareInfo> {
    let picked = app_keys
        .iter()
        .find(|a| a.app == app)
        .and_then(|a| a.key_id.as_deref())
        .and_then(|id| keys.iter().find(|k| k.id == id));
    // A pick that points to a deleted key falls back to the Default key (as the server does)
    let key = picked.or_else(|| keys.iter().find(|k| k.is_default))?;
    Some(ShareInfo { key_name: key.name.clone(), email: key.email.clone(), key_error: !key.last_error.is_empty() })
}

/// Câu hiện ở cột "Lần gần nhất" cho một lượt (đồng bộ / kiểm tra).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum LineMsg {
    Plain(String),
    /// Lượt lỗi và khóa của ứng dụng đang lỗi: link "✖ Khóa của ứng dụng bị lỗi — xem tab Cài đặt".
    KeyError,
}

/// Lượt lỗi (`ok == Some(false)`) khi khóa của ứng dụng đang lỗi ⇒ `KeyError`; còn lại giữ câu gốc.
pub(super) fn shown_message(ok: Option<bool>, message: &str, key_error: bool) -> LineMsg {
    if ok == Some(false) && key_error {
        LineMsg::KeyError
    } else {
        LineMsg::Plain(message.to_string())
    }
}

/// Ô (ứng dụng) đang chọn trong tab Nguồn dữ liệu, lưu ở `?o=` trên URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AppTab {
    BaoTri,
    Mr,
    LichTiec,
    HoSo,
    NangLuong,
    DuLieuChung,
    CaiDat,
}

impl AppTab {
    pub(super) const ALL: [AppTab; 7] = [AppTab::BaoTri, AppTab::Mr, AppTab::LichTiec, AppTab::HoSo, AppTab::NangLuong, AppTab::DuLieuChung, AppTab::CaiDat];

    pub(super) fn key(self) -> &'static str {
        match self {
            AppTab::BaoTri => "bao-tri",
            AppTab::Mr => "mr",
            AppTab::LichTiec => "lich-tiec",
            AppTab::HoSo => "ho-so",
            AppTab::NangLuong => "nang-luong",
            AppTab::DuLieuChung => "du-lieu-chung",
            AppTab::CaiDat => "cai-dat",
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            AppTab::BaoTri => "Bảo trì",
            AppTab::Mr => "MAINTENANCE REQUIRED",
            AppTab::LichTiec => "Lịch tiệc",
            AppTab::HoSo => "Hồ sơ",
            AppTab::NangLuong => "Năng Lượng",
            AppTab::DuLieuChung => "Dữ liệu chung",
            AppTab::CaiDat => "Cài đặt",
        }
    }
}

/// Đọc `o` từ chuỗi query (có hoặc không có dấu `?` đầu). Thiếu hoặc lạ ⇒ Bảo trì.
pub(super) fn o_from_search(search: &str) -> AppTab {
    let value = search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix("o="))
        .unwrap_or("");
    AppTab::ALL.into_iter().find(|t| t.key() == value).unwrap_or(AppTab::BaoTri)
}

/// Màu chấm trên nút ứng dụng.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dot {
    Red,
    Yellow,
    Green,
}

impl Dot {
    pub(super) fn class(self) -> &'static str {
        match self {
            // Colours of the mockup dots (red / amber / green clearly apart); the white ring keeps them visible on the selected (teal) button
            Dot::Red => "bg-[#c2410c] ring-1 ring-white",
            Dot::Yellow => "bg-[#c98a00] ring-1 ring-white",
            Dot::Green => "bg-[#2f8f57] ring-1 ring-white",
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Dot::Red => "có nguồn lỗi",
            Dot::Yellow => "cần chú ý",
            Dot::Green => "ổn",
        }
    }
}

/// Chấm của ô dùng nguồn Google Sheet. Chỉ tính nguồn đang bật.
/// Đỏ: đồng bộ hoặc kiểm tra gần nhất lỗi. Vàng: có nguồn bật chưa đồng bộ lần nào, hoặc chưa có nguồn bật loại bắt buộc.
pub(super) fn dot_for_sheets(items: &[SheetSourceItem], kinds: &[&str], required_kind: Option<&str>) -> Dot {
    let active: Vec<&SheetSourceItem> = items.iter().filter(|i| i.is_active && kinds.contains(&i.kind.as_str())).collect();
    if active.iter().any(|i| i.last_sync_ok == Some(false) || i.last_check_ok == Some(false)) {
        return Dot::Red;
    }
    let missing_required = required_kind.is_some_and(|k| !active.iter().any(|i| i.kind == k));
    if active.iter().any(|i| i.last_sync_at.is_empty()) || missing_required {
        return Dot::Yellow;
    }
    Dot::Green
}

/// Chấm ô MAINTENANCE REQUIRED.
pub(super) fn dot_for_mr(s: &SuaChuaSettings) -> Dot {
    if s.last_sync_ok == Some(false) {
        Dot::Red
    } else if s.sheet.trim().is_empty() || s.last_sync_at.is_none() {
        Dot::Yellow
    } else {
        Dot::Green
    }
}

/// Chấm ô Hồ sơ.
pub(super) fn dot_for_hoso(s: &HoSoSettings) -> Dot {
    if s.sheet.trim().is_empty() || s.folder.trim().is_empty() {
        Dot::Yellow
    } else {
        Dot::Green
    }
}

/// Chấm nút Cài đặt: không đọc được danh sách khóa ⇒ None (xám); chưa có khóa nào hoặc có khóa đang lỗi ⇒ đỏ; còn lại xanh.
pub(super) fn dot_for_keys<E>(r: &Result<Vec<GoogleKeyItem>, E>) -> Option<Dot> {
    let list = r.as_ref().ok()?;
    Some(if list.is_empty() || list.iter().any(|k| !k.last_error.is_empty()) { Dot::Red } else { Dot::Green })
}

/// Chữ nhắc (title) của chấm đỏ nút Cài đặt.
pub(super) fn keys_dot_title<E>(r: &Result<Vec<GoogleKeyItem>, E>) -> Option<&'static str> {
    match r {
        Ok(l) if l.is_empty() => Some("chưa có khóa"),
        Ok(l) if l.iter().any(|k| !k.last_error.is_empty()) => Some("có khóa lỗi"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(kind: &str, active: bool) -> SheetSourceItem {
        SheetSourceItem {
            id: "i".into(),
            kind: kind.into(),
            label: "l".into(),
            sheet_id: "s".into(),
            sheet_range: "A:Z".into(),
            header_row: 1,
            is_active: active,
            last_check_at: String::new(),
            last_check_ok: None,
            last_check_message: String::new(),
            sync_interval_minutes: None,
            last_sync_at: "01/01/2026 10:00".into(),
            last_sync_ok: Some(true),
            last_sync_message: String::new(),
            last_sync_auto: false,
            next_sync_at: String::new(),
            ..Default::default()
        }
    }

    #[test]
    fn sheet_links_and_labels() {
        assert_eq!(tab_of("Sheet1!A:R"), "Sheet1");
        assert_eq!(tab_of("A:Z"), "");
        assert_eq!(cell_column("D37"), "D");
        assert_eq!(sheet_url("SID", Some(77), "D37"), "https://docs.google.com/spreadsheets/d/SID/edit#gid=77&range=D37");
        assert_eq!(sheet_url("SID", None, "D37"), "https://docs.google.com/spreadsheets/d/SID/edit");
        let mut i = src("equipment", true);
        assert_eq!(match_label(&i, false), None);
        i.header_expected = Some(8);
        i.header_matched = Some(8);
        assert_eq!(match_label(&i, false), Some((true, "Đủ 8/8 cột".to_string())));
        i.header_matched = Some(7);
        assert_eq!(match_label(&i, false).unwrap().1, "Đủ cột bắt buộc · 7/8 cột");
        i.missing_required = vec!["NGÀY BẢO TRÌ".into()];
        assert_eq!(match_label(&i, false), Some((false, "Thiếu cột NGÀY BẢO TRÌ".to_string())));
        i.header_unreadable = true;
        assert_eq!(match_label(&i, false), Some((false, "Không đọc được sheet".to_string())));
        assert_eq!(match_label(&i, true), Some((false, "Khóa của ứng dụng bị lỗi".to_string())));
    }

    fn mr_blank() -> SuaChuaSettings {
        SuaChuaSettings {
            sheet: String::new(),
            tab: String::new(),
            folder: String::new(),
            interval_minutes: None,
            last_sync_at: None,
            last_sync_ok: None,
            last_sync_message: None,
            last_sync_auto: false,
            next_sync_at: None,
            dirty: 0,
            pending_photos: 0,
            sa_email: None,
            categories: vec![],
        }
    }

    fn hs_blank() -> HoSoSettings {
        HoSoSettings { sheet: String::new(), tab: String::new(), folder: String::new(), soon_days: 30, sa_email: None }
    }

    const BT: [&str; 3] = ["equipment", "maintenance_log", "repair_log"];

    #[test]
    fn dot_sheets_branches() {
        let ok = vec![src("equipment", true)];
        assert_eq!(dot_for_sheets(&ok, &BT, Some("equipment")), Dot::Green);
        let mut sync_bad = src("maintenance_log", true);
        sync_bad.last_sync_ok = Some(false);
        assert_eq!(dot_for_sheets(&[src("equipment", true), sync_bad.clone()], &BT, Some("equipment")), Dot::Red);
        let mut check_bad = src("repair_log", true);
        check_bad.last_check_ok = Some(false);
        assert_eq!(dot_for_sheets(&[src("equipment", true), check_bad], &BT, Some("equipment")), Dot::Red);
        // lỗi nhưng nguồn tắt ⇒ không đỏ
        sync_bad.is_active = false;
        assert_eq!(dot_for_sheets(&[src("equipment", true), sync_bad], &BT, Some("equipment")), Dot::Green);
        // nguồn bật chưa đồng bộ
        let mut fresh = src("repair_log", true);
        fresh.last_sync_at.clear();
        fresh.last_sync_ok = None;
        assert_eq!(dot_for_sheets(&[src("equipment", true), fresh], &BT, Some("equipment")), Dot::Yellow);
        // thiếu nhóm bắt buộc (hoặc không có nguồn nào)
        assert_eq!(dot_for_sheets(&[src("repair_log", true)], &BT, Some("equipment")), Dot::Yellow);
        assert_eq!(dot_for_sheets(&[], &BT, Some("equipment")), Dot::Yellow);
        assert_eq!(dot_for_sheets(&[src("equipment", false)], &BT, Some("equipment")), Dot::Yellow);
        // nguồn khác loại bị bỏ qua
        let mut other = src("banquet", true);
        other.last_sync_ok = Some(false);
        assert_eq!(dot_for_sheets(&[src("equipment", true), other.clone()], &BT, Some("equipment")), Dot::Green);
        assert_eq!(dot_for_sheets(&[other], &["banquet"], Some("banquet")), Dot::Red);
    }

    #[test]
    fn dot_mr_and_hoso() {
        let mut mr = mr_blank();
        assert_eq!(dot_for_mr(&mr), Dot::Yellow);
        mr.sheet = "abc".into();
        assert_eq!(dot_for_mr(&mr), Dot::Yellow);
        mr.last_sync_at = Some("x".into());
        mr.last_sync_ok = Some(true);
        assert_eq!(dot_for_mr(&mr), Dot::Green);
        mr.last_sync_ok = Some(false);
        assert_eq!(dot_for_mr(&mr), Dot::Red);
        let mut hs = hs_blank();
        assert_eq!(dot_for_hoso(&hs), Dot::Yellow);
        hs.sheet = "a".into();
        assert_eq!(dot_for_hoso(&hs), Dot::Yellow);
        hs.folder = "b".into();
        assert_eq!(dot_for_hoso(&hs), Dot::Green);
    }

    fn key(error: &str) -> GoogleKeyItem {
        GoogleKeyItem {
            id: "k".into(),
            name: "Khóa".into(),
            email: "a@fake.test".into(),
            is_default: true,
            ok: if error.is_empty() { Some(true) } else { Some(false) },
            last_ok_at: String::new(),
            last_error: error.into(),
            error_since: String::new(),
            fail_count: 0,
            apps: vec![],
            uploaded_at: String::new(),
            uploaded_by_name: String::new(),
        }
    }

    #[test]
    fn dot_keys_branches() {
        let err: Result<Vec<GoogleKeyItem>, ()> = Err(());
        assert_eq!(dot_for_keys(&err), None);
        assert_eq!(dot_for_keys::<()>(&Ok(vec![])), Some(Dot::Red));
        assert_eq!(dot_for_keys::<()>(&Ok(vec![key("")])), Some(Dot::Green));
        assert_eq!(dot_for_keys::<()>(&Ok(vec![key(""), key("invalid_grant")])), Some(Dot::Red));
        assert_eq!(keys_dot_title::<()>(&Ok(vec![])), Some("chưa có khóa"));
        assert_eq!(keys_dot_title::<()>(&Ok(vec![key("x")])), Some("có khóa lỗi"));
        assert_eq!(keys_dot_title::<()>(&Ok(vec![key("")])), None);
    }

    #[test]
    fn o_cai_dat_from_search() {
        assert_eq!(o_from_search("?tab=sources&o=cai-dat"), AppTab::CaiDat);
        assert_eq!(AppTab::ALL.last(), Some(&AppTab::CaiDat));
        assert_eq!(AppTab::CaiDat.label(), "Cài đặt");
    }

    #[test]
    fn o_from_search_cases() {
        assert_eq!(o_from_search(""), AppTab::BaoTri);
        assert_eq!(o_from_search("?tab=sources"), AppTab::BaoTri);
        assert_eq!(o_from_search("?tab=sources&o=mr"), AppTab::Mr);
        assert_eq!(o_from_search("tab=sources&o=lich-tiec"), AppTab::LichTiec);
        assert_eq!(o_from_search("?o=ho-so&tab=sources"), AppTab::HoSo);
        assert_eq!(o_from_search("?tab=sources&o=nang-luong"), AppTab::NangLuong);
        assert_eq!(o_from_search("?tab=sources&o=du-lieu-chung&ds=x"), AppTab::DuLieuChung);
        assert_eq!(o_from_search("?o=la"), AppTab::BaoTri);
        assert_eq!(o_from_search("?foo=o=mr"), AppTab::BaoTri);
    }

    fn named_key(id: &str, name: &str, email: &str, is_default: bool, error: &str) -> GoogleKeyItem {
        GoogleKeyItem { id: id.into(), name: name.into(), email: email.into(), is_default, last_error: error.into(), ..key(error) }
    }

    fn app_key(app: &str, key_id: Option<&str>) -> AppKeyItem {
        AppKeyItem { app: app.into(), label: app.into(), key_id: key_id.map(String::from), effective_key_id: None }
    }

    #[test]
    fn share_for_picks_key() {
        let k1 = named_key("k1", "Khóa chính", "e1@fake.test", true, "");
        let k2 = named_key("k2", "Khóa Hồ sơ", "e2@fake.test", false, "");
        let keys = vec![k1.clone(), k2.clone()];
        let apps = vec![app_key("maintenance", None), app_key("events", Some("k2"))];
        // Default key
        let s = share_for("maintenance", &keys, &apps).unwrap();
        assert_eq!((s.key_name.as_str(), s.email.as_str(), s.key_error), ("Khóa chính", "e1@fake.test", false));
        // Own pick
        let s = share_for("events", &keys, &apps).unwrap();
        assert_eq!((s.key_name.as_str(), s.email.as_str()), ("Khóa Hồ sơ", "e2@fake.test"));
        // An app without a row also uses the Default key
        assert_eq!(share_for("hoso", &keys, &apps).unwrap().email, "e1@fake.test");
        // A pick that points to a deleted key falls back to the Default key
        let stale = vec![app_key("events", Some("gone"))];
        assert_eq!(share_for("events", &keys, &stale).unwrap().email, "e1@fake.test");
        // No key at all
        assert_eq!(share_for("maintenance", &[], &apps), None);
        // Failing key
        let bad = vec![named_key("k1", "Khóa chính", "e1@fake.test", true, "invalid_grant")];
        assert!(share_for("maintenance", &bad, &[]).unwrap().key_error);
    }

    #[test]
    fn shown_message_by_key_state() {
        assert_eq!(shown_message(Some(false), "Sheet chưa được chia sẻ", true), LineMsg::KeyError);
        assert_eq!(shown_message(Some(false), "Sheet chưa được chia sẻ", false), LineMsg::Plain("Sheet chưa được chia sẻ".into()));
        assert_eq!(shown_message(Some(true), "12 dòng", true), LineMsg::Plain("12 dòng".into()));
        assert_eq!(shown_message(None, "", true), LineMsg::Plain(String::new()));
    }
}
