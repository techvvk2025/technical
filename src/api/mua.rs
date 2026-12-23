//! Giao diện theo mùa: danh mục mùa, luật chọn mùa theo ngày, server function. Vẽ ở `components/mua.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// `yearly`: lặp hằng năm, ngày dạng "MM-DD". Không lặp (theo âm lịch): Admin nhập "YYYY-MM-DD", rỗng = chưa hiện.
pub struct Season {
    pub key: &'static str,
    pub name: &'static str,
    pub yearly: bool,
    pub from: &'static str,
    pub to: &'static str,
    pub text: &'static str,
    pub shape: &'static str,
}

/// Kiểu hình rơi: (khóa, tên). Vẽ ở `components::mua::shapes`.
pub const SHAPES: &[(&str, &str)] =
    &[("tuyet", "Sao và tuyết"), ("phao_giay", "Pháo giấy"), ("hoa", "Hoa mai, hoa đào"), ("long_den", "Lồng đèn"), ("sao", "Sao vàng, sao đỏ")];

/// Khóa của ngày lễ Admin tự thêm bắt đầu bằng đoạn này.
pub const OWN: &str = "rieng_";

/// Các mùa có sẵn. Ngày lễ khác thì Admin tự thêm trong app, không cần sửa code.
pub const SEASONS: &[Season] = &[
    Season { key: "giang_sinh", name: "Giáng Sinh", yearly: true, from: "12-15", to: "12-26", text: "Giáng Sinh An Lành", shape: "tuyet" },
    Season { key: "nam_moi", name: "Năm mới", yearly: true, from: "12-30", to: "01-02", text: "Chúc Mừng Năm Mới", shape: "phao_giay" },
    Season { key: "tet", name: "Tết Nguyên đán", yearly: false, from: "", to: "", text: "Chúc Mừng Năm Mới", shape: "hoa" },
    Season { key: "le_30_4", name: "30/4 – 1/5", yearly: true, from: "04-28", to: "05-01", text: "Mừng ngày lễ lớn", shape: "sao" },
    Season { key: "quoc_khanh", name: "Quốc khánh", yearly: true, from: "08-31", to: "09-02", text: "Mừng Quốc khánh 2/9", shape: "sao" },
    Season { key: "trung_thu", name: "Trung thu", yearly: false, from: "", to: "", text: "Trung Thu Vui Vẻ", shape: "long_den" },
];

pub const TEXT_MAX: usize = 40;

pub fn find(key: &str) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.key == key)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonSetting {
    pub key: String,
    pub name: String,
    pub yearly: bool,
    pub shape: String,
    pub on: bool,
    pub from: String,
    pub to: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonSettings {
    /// Công tắc cho cả app
    pub on: bool,
    /// Đủ mọi mùa có sẵn, đúng thứ tự `SEASONS`, rồi tới ngày lễ tự thêm
    pub list: Vec<SeasonSetting>,
}

impl SeasonSetting {
    pub fn is_own(&self) -> bool {
        self.key.starts_with(OWN)
    }
}

impl From<&Season> for SeasonSetting {
    fn from(s: &Season) -> Self {
        SeasonSetting { key: s.key.into(), name: s.name.into(), yearly: s.yearly, shape: s.shape.into(), on: true, from: s.from.into(), to: s.to.into(), text: s.text.into() }
    }
}

impl Default for SeasonSettings {
    fn default() -> Self {
        SeasonSettings { on: true, list: SEASONS.iter().map(SeasonSetting::from).collect() }
    }
}

/// Mùa đang hiện, gửi xuống trình duyệt (cả trang đăng nhập): chỉ có kiểu hình và câu chúc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonNow {
    pub shape: String,
    pub text: String,
}

impl SeasonSettings {
    /// Mùa của ngày `today` ("YYYY-MM-DD"). Trùng ngày thì ngày lễ tự thêm được ưu tiên.
    pub fn at(&self, today: &str) -> Option<SeasonNow> {
        if !self.on {
            return None;
        }
        let hit = |own: bool| self.list.iter().find(|s| s.is_own() == own && s.on && in_range(s, today));
        hit(true).or_else(|| hit(false)).map(|s| SeasonNow { shape: s.shape.clone(), text: s.text.clone() })
    }
}

fn in_range(s: &SeasonSetting, today: &str) -> bool {
    if s.from.is_empty() || s.to.is_empty() {
        return false;
    }
    let (from, to) = (s.from.as_str(), s.to.as_str());
    let day = if s.yearly { today.get(5..).unwrap_or("") } else { today };
    // Khoảng vắt qua năm mới (30/12 – 02/01)
    if from <= to { from <= day && day <= to } else { day >= from || day <= to }
}

fn valid_md(md: &str) -> bool {
    let Some((m, d)) = md.split_once('-') else { return false };
    let (Ok(m), Ok(d)) = (m.parse::<u32>(), d.parse::<u32>()) else { return false };
    let days = match m {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    md.len() == 5 && (1..=days).contains(&d)
}

fn valid_ymd(s: &str) -> bool {
    s.len() == 10 && s.is_char_boundary(5) && s.as_bytes()[4] == b'-' && s[..4].parse::<u32>().is_ok() && valid_md(&s[5..])
}

/// "15/12" hoặc "5/1" → "12-15", "01-05".
pub fn md_from_text(text: &str) -> Option<String> {
    let (d, m) = text.trim().split_once('/')?;
    let md = format!("{:02}-{:02}", m.trim().parse::<u32>().ok()?, d.trim().parse::<u32>().ok()?);
    valid_md(&md).then_some(md)
}

/// "12-15" → "15/12"
pub fn md_to_text(md: &str) -> String {
    md.split_once('-').map(|(m, d)| format!("{d}/{m}")).unwrap_or_default()
}

fn tidy(text: &str, what: &str) -> Result<String, String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() || text.chars().count() > TEXT_MAX {
        return Err(format!("{what} từ 1 đến {TEXT_MAX} ký tự."));
    }
    Ok(text)
}

/// Kiểm một dòng trước khi lưu (trình duyệt và máy chủ dùng chung). Khóa rỗng = ngày lễ mới.
pub fn clean(s: &SeasonSetting) -> Result<SeasonSetting, String> {
    // Mùa có sẵn: tên và kiểu lặp theo danh mục
    let (name, yearly) = match find(&s.key) {
        Some(def) => (def.name.to_string(), def.yearly),
        None if s.key.is_empty() || s.is_own() => (tidy(&s.name, "Tên ngày lễ")?, s.yearly),
        None => return Err("Ngày lễ không hợp lệ.".into()),
    };
    let text = tidy(&s.text, "Câu chúc")?;
    if !SHAPES.iter().any(|h| h.0 == s.shape) {
        return Err("Chọn hình rơi.".into());
    }
    if yearly {
        if !valid_md(&s.from) || !valid_md(&s.to) {
            return Err("Ngày ghi dạng ngày/tháng, ví dụ 15/12.".into());
        }
    } else if !(find(&s.key).is_some() && s.from.is_empty() && s.to.is_empty()) {
        if !valid_ymd(&s.from) || !valid_ymd(&s.to) {
            return Err("Chọn đủ ngày bắt đầu và ngày kết thúc.".into());
        }
        if s.from > s.to {
            return Err("Ngày kết thúc phải sau ngày bắt đầu.".into());
        }
    }
    Ok(SeasonSetting { name, yearly, text, ..s.clone() })
}

/// Mùa đang hiện hôm nay (giờ Việt Nam). Trang đăng nhập cũng dùng nên không đòi phiên; chỉ trả câu chúc, không có dữ liệu
/// của app. Lỗi đọc thì coi như không có mùa: phần trang trí không được làm hỏng trang.
#[server]
pub async fn mua_hien_tai() -> Result<Option<SeasonNow>, ServerFnError> {
    Ok(crate::server::mua::now().await)
}

#[server]
pub async fn mua_cai_dat() -> Result<SeasonSettings, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::mua::settings().await
}

/// Công tắc cho cả app.
#[server]
pub async fn mua_bat_chung(on: bool) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::save_master(&user, on).await
}

/// Lưu một dòng; `key` rỗng = thêm ngày lễ mới.
#[server]
pub async fn mua_luu(row: SeasonSetting) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::save(&user, row).await
}

/// Xóa một ngày lễ tự thêm (mùa có sẵn thì chỉ tắt được).
#[server]
pub async fn mua_xoa(key: String) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::delete(&user, &key).await
}

/// Tự tắt / bật giao diện theo mùa cho chính tài khoản đang đăng nhập.
#[server]
pub async fn mua_tat_rieng(off: bool) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::server::mua::save_personal(user.id, off).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chon_mua_theo_ngay() {
        let mut s = SeasonSettings::default();
        let key = |s: &SeasonSettings, d: &str| s.at(d).map(|n| n.shape).unwrap_or_default();
        for (day, want) in [
            ("2026-12-14", ""), ("2026-12-15", "tuyet"), ("2026-12-26", "tuyet"), ("2026-12-27", ""),
            ("2026-12-30", "phao_giay"), ("2027-01-01", "phao_giay"), ("2027-01-02", "phao_giay"), ("2027-01-03", ""),
            ("2027-02-06", ""), ("2027-05-01", "sao"), ("2027-09-02", "sao"),
        ] {
            assert_eq!(key(&s, day), want, "{day}");
        }
        s.list[2].from = "2027-02-01".into();
        s.list[2].to = "2027-02-12".into();
        assert_eq!((key(&s, "2027-02-06"), key(&s, "2028-02-06")), ("hoa".to_string(), String::new()));
        // Ngày lễ tự thêm trùng ngày với mùa có sẵn thì được ưu tiên
        s.list.push(SeasonSetting { key: "rieng_1".into(), name: "Kỷ niệm".into(), yearly: true, shape: "phao_giay".into(), on: true, from: "12-24".into(), to: "12-24".into(), text: "a".into() });
        assert_eq!((key(&s, "2026-12-24"), key(&s, "2026-12-25")), ("phao_giay".to_string(), "tuyet".to_string()));
        s.list.pop();
        s.list[0].on = false;
        assert_eq!(key(&s, "2026-12-24"), "");
        s.on = false;
        assert_eq!(key(&s, "2027-01-01"), "");
    }

    #[test]
    fn kiem_dong_truoc_khi_luu() {
        let row = |key: &str, from: &str, to: &str, text: &str| SeasonSetting { key: key.into(), name: "Lễ".into(), yearly: true, shape: "sao".into(), on: true, from: from.into(), to: to.into(), text: text.into() };
        assert_eq!(clean(&row("giang_sinh", "12-20", "12-26", "  Noel   vui ")).unwrap().text, "Noel vui");
        assert!(clean(&row("giang_sinh", "13-20", "12-26", "a")).is_err());
        assert!(clean(&row("giang_sinh", "", "", "a")).is_err());
        assert!(clean(&row("giang_sinh", "12-20", "12-26", " ")).is_err());
        assert!(clean(&row("giang_sinh", "12-20", "12-26", &"a".repeat(41))).is_err());
        assert!(clean(&row("tet", "", "", "a")).is_ok());
        assert!(clean(&row("tet", "2027-02-01", "", "a")).is_err());
        assert!(clean(&row("tet", "2027-02-10", "2027-02-01", "a")).is_err());
        assert!(clean(&row("tet", "2027-é2-1", "2027-02-01", "a")).is_err());
        assert!(clean(&row("", "03-08", "03-08", "a")).is_ok());
        assert!(clean(&SeasonSetting { name: " ".into(), ..row("", "03-08", "03-08", "a") }).is_err());
        assert!(clean(&SeasonSetting { yearly: false, ..row("rieng_1", "", "", "a") }).is_err());
        assert!(clean(&SeasonSetting { shape: "x".into(), ..row("tet", "", "", "a") }).is_err());
        assert!(clean(&row("xyz", "12-20", "12-26", "a")).is_err());
        assert_eq!((md_from_text(" 5/1 "), md_from_text("31/4"), md_to_text("12-15")), (Some("01-05".into()), None, "15/12".to_string()));
        for s in SeasonSettings::default().list {
            clean(&s).unwrap();
        }
    }
}
