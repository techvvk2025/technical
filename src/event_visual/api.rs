//! Kiểu dữ liệu dùng chung và các server function (gọi từ trình duyệt).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UserInfo {
    pub username: String,
    pub is_admin: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EventSummary {
    pub id: i64,
    /// YYYY-MM-DD
    pub date: String,
    /// 8, 11 hoặc 18
    pub slot: i32,
    pub event_type: String,
    pub event_name: String,
    pub location: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DayCol {
    /// YYYY-MM-DD
    pub date: String,
    /// "Thứ 2" ... "CN"
    pub label: String,
    /// dd/mm/yyyy
    pub display: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WeekView {
    pub year: i32,
    pub week: u32,
    /// YYYY-MM-DD theo giờ Việt Nam
    pub today: String,
    pub days: Vec<DayCol>,
    pub events: Vec<EventSummary>,
    pub prev_week: (i32, u32),
    pub next_week: (i32, u32),
    pub prev_year: (i32, u32),
    pub next_year: (i32, u32),
}

/// Một ngày có tiệc trong lịch tháng.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MonthDay {
    /// 1..=31
    pub day: u32,
    pub events: i64,
    /// Tổng số khách (tiệc không ghi số khách thì tính 0).
    pub guests: i64,
    /// Số tiệc bắt đầu trước 14:30 (SÁNG) và từ 14:30 (CHIỀU).
    pub morning: i64,
    pub afternoon: i64,
    /// Số tiệc theo sảnh (viết hoa), nhiều nhất trước.
    pub halls: Vec<(String, i64)>,
    /// Tuần ISO (năm, tuần) chứa ngày này, để mở trang Banquet theo tuần.
    pub iso_week: (i32, u32),
}

/// Lịch tháng từ bảng tiệc Banquet. `days` chỉ gồm các ngày CÓ tiệc.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MonthView {
    pub year: i32,
    pub month: u32,
    /// YYYY-MM-DD theo giờ Việt Nam
    pub today: String,
    /// Thứ của ngày mùng 1: 0 = Thứ 2 ... 6 = CN
    pub first_weekday: u32,
    pub days_in_month: u32,
    pub days: Vec<MonthDay>,
    pub total_events: i64,
    pub total_guests: i64,
    pub prev: (i32, u32),
    pub next: (i32, u32),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EventDetail {
    pub id: i64,
    pub contract_no: String,
    pub revision: i32,
    /// dd/mm/yyyy
    pub date: String,
    pub weekday: String,
    pub slot: i32,
    pub event_type: String,
    pub event_name: String,
    pub guide_info: String,
    pub setup_time: String,
    pub event_time: String,
    pub location: String,
    pub technical: String,
    pub updated_at: String,
    /// Đã lưu PDF gốc (tiệc nhập trước khi có tính năng này thì chưa có).
    pub has_pdf: bool,
    /// (năm, tuần) để quay lại lịch đúng tuần
    pub week: (i32, u32),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ScanReport {
    pub mails_found: i32,
    pub pdfs_read: i32,
    pub inserted: i32,
    pub updated: i32,
    pub skipped_older: i32,
    pub messages: Vec<String>,
}

#[server(name = EventCurrentUser)]
pub async fn current_user() -> Result<Option<UserInfo>, ServerFnError> {
    crate::event_visual::server::auth::current_user().await
}

#[server(prefix = "/api/events")]
pub async fn load_week(year: Option<i32>, week: Option<u32>) -> Result<WeekView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::events::week_view(year, week).await
}

#[server(prefix = "/api/events")]
pub async fn get_event(id: i64) -> Result<EventDetail, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::events::get_event(id).await
}

/// Quét hộp thư thủ công. `since` (YYYY-MM-DD, có thể để trống) buộc quét lại từ ngày đó.
#[server(prefix = "/api/mail")]
pub async fn scan_mail(since: String) -> Result<ScanReport, ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::mail::scan(since, None).await
}

/// Nút làm mới ở trang lịch: chỉ mail mới trong 3 ngày gần đây.
#[server(prefix = "/api/mail")]
pub async fn refresh_mail() -> Result<ScanReport, ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::mail::scan(String::new(), Some(3)).await
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct DimsDto {
    /// mét
    pub width: f64,
    /// mét (chiều sâu sân khấu / chiều dài catwalk)
    pub length: f64,
    /// mét
    pub height: Option<f64>,
}

/// Dữ liệu cho trang mô phỏng sân khấu.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct StageView {
    pub id: i64,
    pub title: String,
    /// dd/mm/yyyy
    pub date: String,
    pub location: String,
    pub stage: Option<DimsDto>,
    pub catwalk: Option<DimsDto>,
    /// Dòng nguồn trong mục kỹ thuật dùng để suy ra kích thước.
    pub sources: Vec<String>,
}

#[server(prefix = "/api/events")]
pub async fn get_stage(id: i64) -> Result<StageView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::events::get_stage(id).await
}

// Thêm server function load_banquet() vào api.rs
#[server(prefix = "/api/banquet")]
pub async fn load_banquet() -> Result<Vec<Vec<String>>, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::fetch_rows().await
}
#[server(prefix = "/api/banquet")]
pub async fn load_banquet_week(
    year: Option<i32>,
    week: Option<u32>,
) -> Result<WeekView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::week_view_db(year, week).await
}

/// Lịch tháng của trang Lịch và trang chủ, dựng từ bảng tiệc Banquet (số tiệc, khách, sáng/chiều, sảnh theo ngày).
/// Thuộc tính năng "Lịch" (`events.week`), không phải tính năng Banquet.
#[server(prefix = "/api/events")]
pub async fn load_banquet_month(year: Option<i32>, month: Option<u32>) -> Result<MonthView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::month_view(year, month).await
}

/// Tiệc Banquet trong `days` ngày tới (kể từ hôm nay, giờ Việt Nam), cho trang chủ.
#[server(prefix = "/api/banquet")]
pub async fn upcoming_banquet(days: i32) -> Result<Vec<EventSummary>, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::upcoming(days).await
}

/// Xem trước đồng bộ lịch Banquet từ một nguồn Google Sheet loại `banquet` (chỉ ADMIN). Không ghi gì.
#[server(prefix = "/api/banquet")]
pub async fn preview_banquet_sync(source_id: String) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    crate::event_visual::server::banquet::run_for_source(source_id, false).await
}

/// Đồng bộ thật: đọc lại sheet, kiểm tra lại từ đầu rồi xóa và nạp lại bảng lịch Banquet (chỉ ADMIN).
#[server(prefix = "/api/banquet")]
pub async fn commit_banquet_sync(source_id: String) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    crate::event_visual::server::banquet::run_for_source(source_id, true).await
}