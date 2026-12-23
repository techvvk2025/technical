//! Cài đặt nguồn dữ liệu và nhật ký của Hồ sơ kỹ thuật (bảng `ho_so_settings`, `ho_so_log`).

use sqlx::PgPool;
use sqlx::types::Uuid;

use crate::ho_so::logic::parse_folder_input;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub sheet_id: String,
    pub tab_name: String,
    pub folder_id: String,
    pub soon_days: i64,
}

impl Settings {
    /// Đã khai báo Sheet chưa (thiếu thì không có dữ liệu để hiện).
    pub fn has_sheet(&self) -> bool {
        !self.sheet_id.is_empty()
    }
    pub fn has_folder(&self) -> bool {
        !self.folder_id.is_empty()
    }
}

/// Kiểm và chuẩn hóa dữ liệu form cài đặt (hàm thuần). Thư mục có thể để trống (chỉ xem danh sách, không có file).
pub fn validate(sheet: &str, tab: &str, folder: &str, soon_days: i64) -> Result<Settings, String> {
    let sheet_id = if sheet.trim().is_empty() { String::new() } else { crate::server::sheets::parse_sheet_input(sheet)? };
    let tab_name: String = tab.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string();
    if tab_name.is_empty() || tab_name.chars().count() > 100 {
        return Err("Tên tab không được để trống và không dài quá 100 ký tự.".into());
    }
    let folder_id = if folder.trim().is_empty() { String::new() } else { parse_folder_input(folder)? };
    if !(1..=365).contains(&soon_days) {
        return Err("Ngưỡng \"sắp hết hạn\" phải từ 1 đến 365 ngày.".into());
    }
    Ok(Settings { sheet_id, tab_name, folder_id, soon_days })
}

pub async fn load(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let (sheet_id, tab_name, folder_id, soon_days): (String, String, String, i32) =
        sqlx::query_as("SELECT sheet_id, tab_name, folder_id, soon_days FROM ho_so_settings WHERE id").fetch_one(pool).await?;
    Ok(Settings { sheet_id, tab_name, folder_id, soon_days: soon_days as i64 })
}

pub async fn save(pool: &PgPool, user: Uuid, s: &Settings) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE ho_so_settings SET sheet_id = $1, tab_name = $2, folder_id = $3, soon_days = $4, updated_by = $5, updated_at = now() WHERE id")
        .bind(&s.sheet_id)
        .bind(&s.tab_name)
        .bind(&s.folder_id)
        .bind(s.soon_days as i32)
        .bind(user)
        .execute(pool)
        .await
        .map(|_| ())
}

/// Bong bóng thông báo: file, hạng mục người khác thêm sau `tu`.
pub async fn bong_bong(user: Uuid, tu: chrono::DateTime<chrono::Utc>) -> Result<i64, leptos::prelude::ServerFnError> {
    sqlx::query_scalar("SELECT count(*) FROM ho_so_log WHERE created_at > $1 AND user_id IS DISTINCT FROM $2")
        .bind(tu)
        .bind(user)
        .fetch_one(&crate::server::databases::routing::pool("ho_so"))
        .await
        .map_err(|e| leptos::prelude::ServerFnError::new(e.to_string()))
}

pub struct LogEntry<'a> {
    pub user_id: Uuid,
    pub username: &'a str,
    /// "renew" | "new_item"
    pub action: &'a str,
    pub kind: &'a str,
    pub item: &'a str,
    pub file_name: &'a str,
    pub drive_file_id: &'a str,
    pub sheet_row: i32,
}

pub async fn log(pool: &PgPool, e: &LogEntry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO ho_so_log (user_id, username, action, kind, item, file_name, drive_file_id, sheet_row) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(e.user_id)
    .bind(e.username)
    .bind(e.action)
    .bind(e.kind)
    .bind(e.item)
    .bind(e.file_name)
    .bind(e.drive_file_id)
    .bind(e.sheet_row)
    .execute(pool)
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHEET: &str = "TEST_sheet_id_0123456789abcdefABCDEF";
    const FOLDER: &str = "TEST_folder_id_0123456789abcdef";

    #[test]
    fn settings_form_is_validated() {
        let ok = validate(&format!("https://docs.google.com/spreadsheets/d/{SHEET}/edit"), " DANH MỤC HỒ SƠ ", &format!("https://drive.google.com/drive/folders/{FOLDER}?x=1"), 60).unwrap();
        assert_eq!((ok.sheet_id.as_str(), ok.tab_name.as_str(), ok.folder_id.as_str(), ok.soon_days), (SHEET, "DANH MỤC HỒ SƠ", FOLDER, 60));
        assert!(ok.has_sheet() && ok.has_folder());
        // thư mục trống được; Sheet trống thì coi là chưa khai báo
        let e = validate("", "Tab", "", 30).unwrap();
        assert!(!e.has_sheet() && !e.has_folder());
        assert!(validate("hello", "Tab", "", 60).is_err());
        assert!(validate(SHEET, "   ", "", 60).is_err());
        assert!(validate(SHEET, "Tab", "not a folder", 60).is_err());
        assert!(validate(SHEET, "Tab", "", 0).is_err());
        assert!(validate(SHEET, "Tab", "", 366).is_err());
        assert!(validate(SHEET, "Tab", "", 365).is_ok());
    }
}
