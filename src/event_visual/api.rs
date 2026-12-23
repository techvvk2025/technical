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


/// Số tấm sàn của sân khấu hoặc catwalk (tấm 1,2 m x 2,4 m và tấm 1,2 m x 1,2 m).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PartTiles {
    pub large: u32,
    pub small: u32,
    /// false: số đo không chia hết cho 1,2 m nên chưa tính được (large và small bằng 0).
    pub divisible: bool,
    /// "6 × 3,6 m"
    pub size: String,
}

/// Số tấm của một tiệc; phần nào phiếu không ghi số đo thì `None`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct StageTiles {
    pub stage: Option<PartTiles>,
    pub catwalk: Option<PartTiles>,
}

/// Tổng số tấm một hạng mục (sân khấu hoặc catwalk) của các tiệc trong ngày, tách theo buổi: chỉ số 0 = sáng, 1 = chiều.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PartSum {
    pub large: [u32; 2],
    pub small: [u32; 2],
}

/// Tổng số tấm của các tiệc trong một ngày (chỉ cộng phần tính được). `None` = không tiệc nào có số đo hạng mục đó.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct DayTotals {
    pub stage: Option<PartSum>,
    pub catwalk: Option<PartSum>,
}

/// Dòng ghi chú chèn dưới một dòng của mục KỸ THUẬT (số tấm của sân khấu / catwalk).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TechNote {
    /// Thứ tự dòng (từ 0) trong `technical.lines()`.
    pub line: usize,
    pub text: String,
}

/// Khoảng cách từ cạnh sân khấu tới tường, đọc từ file layout.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GapDto {
    /// "left" hoặc "right": phía có khoảng cách được ghi.
    pub side: String,
    pub meters: f64,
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
    /// Ngày tiệc đã quá thời gian lưu file BEO, layout (`FILE_GIU_NGAY`): file bị xoá, thông tin phiếu vẫn còn.
    pub file_qua_cu: bool,
    /// (năm, tuần) để quay lại lịch đúng tuần
    pub week: (i32, u32),
    /// Mục "BIỂU NGỮ & PHÔNG MÀN" của phiếu (rỗng nếu phiếu không có).
    pub banner: String,
    /// "left" / "right" nếu phiếu ghi sân khấu lệch; `None` nếu chuẩn hoặc phiếu không ghi dòng Layout.
    pub skew: Option<String>,
    /// Đã lưu file layout PDF của tiệc này.
    pub has_layout: bool,
    /// Các dòng đỏ "số đo BEO khác layout" (rỗng nếu giống nhau hoặc chưa có layout).
    pub layout_diffs: Vec<String>,
    pub tiles: StageTiles,
    /// Ghi chú số tấm chèn dưới dòng sân khấu và dòng catwalk của mục KỸ THUẬT.
    pub tech_notes: Vec<TechNote>,
}

// ---------------------------------------------------------------- Lịch Tiệc (Lịch Tháng + Lịch Tuần)

/// Phiếu BEO đã ghép với một tiệc Banquet.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PartyBeo {
    pub id: i64,
    /// Điểm khớp 0..=100.
    pub score: u32,
    /// Admin đã ghim thủ công (không cần đạt ngưỡng).
    pub manual: bool,
}

/// Một tiệc trong Lịch Tháng (từ Google Sheet), kèm phiếu BEO nếu đã ghép được.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Party {
    /// Khóa ổn định của tiệc (dùng cho thao tác của quản trị viên).
    pub key: String,
    /// YYYY-MM-DD
    pub date: String,
    pub day: u32,
    /// "11:00 - 14:00" như trong sheet
    pub time_text: String,
    /// Bắt đầu trước 14:30
    pub morning: bool,
    /// Tên hiển thị: tên trên BEO nếu đã ghép (tên chính thức), nếu không là tên dự kiến của Banquet.
    pub name: String,
    pub planned_name: String,
    /// "FELIX 3", "NORA 1,2"
    pub hall_label: String,
    /// "6 LINES · TẦNG 2"
    pub hall_detail: String,
    pub guests: i64,
    pub beo: Option<PartyBeo>,
    /// "left" / "right" nếu phiếu BEO đã ghép ghi sân khấu lệch.
    pub skew: Option<String>,
}

/// Lịch Tháng: số liệu từng ngày + danh sách tiệc của cả tháng (đã sắp: ngày, buổi, Felix trước Nora sau).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PartyMonth {
    pub month: MonthView,
    pub parties: Vec<Party>,
    /// YYYY-MM-DD: nearest day AFTER today that has a Banquet row (any month); `None` when there is none.
    pub next_party: Option<String>,
}

/// Một phiếu BEO trong Lịch Tuần.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BeoCard {
    pub id: i64,
    /// "11:00–14:00"
    pub time: String,
    /// "Happy Wedding · Hữu Tài & Thanh Xuân"
    pub title: String,
    pub hall_label: String,
    pub hall_detail: String,
    pub morning: bool,
    /// "left" / "right" nếu sân khấu lệch.
    pub skew: Option<String>,
    pub tiles: StageTiles,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BeoDay {
    /// YYYY-MM-DD
    pub date: String,
    /// "Thứ 7", "CN"
    pub label: String,
    /// "12/12"
    pub display: String,
    pub is_today: bool,
    /// Đã sắp: buổi sáng trước, rồi Felix trước Nora sau.
    pub cards: Vec<BeoCard>,
    /// Tổng số tấm sân khấu và catwalk của các tiệc trong ngày; `None` nếu không tiệc nào có số đo.
    pub totals: Option<DayTotals>,
}

/// Lịch Tuần từ mail BEO. Xem được mọi tuần: thông tin phiếu giữ lâu dài, chỉ file BEO và layout bị xoá khi quá cũ.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BeoWeek {
    pub year: i32,
    pub week: u32,
    /// "07/12" và "13/12/2026"
    pub from: String,
    pub to: String,
    pub prev: (i32, u32),
    pub next: (i32, u32),
    /// Hôm nay (giờ Việt Nam, YYYY-MM-DD): ngày nhỏ hơn thì là ngày đã qua (thu gọn mặc định).
    pub today: String,
    /// Chỉ gồm ngày có phiếu và ngày hôm nay.
    pub days: Vec<BeoDay>,
    pub total: i64,
}

/// Một dòng so sánh trong bảng "khớp %" của quản trị viên.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MatchRow {
    pub label: String,
    pub banquet: String,
    pub beo: String,
    /// "20/20", "✓"
    pub points: String,
    pub full: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MatchCurrent {
    pub id: i64,
    pub title: String,
    pub total: u32,
    pub manual: bool,
    pub rows: Vec<MatchRow>,
}

/// Một phiếu cùng ngày có thể chọn thủ công.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MatchCandidate {
    pub id: i64,
    pub title: String,
    pub hall_label: String,
    pub time: String,
    pub score: u32,
    /// Phiếu đang ghép với một tiệc khác (tên tiệc đó).
    pub taken_by: Option<String>,
    pub current: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PartyMatchInfo {
    pub key: String,
    pub planned_name: String,
    pub current: Option<MatchCurrent>,
    pub candidates: Vec<MatchCandidate>,
}

/// Tổng hợp ghép tiệc của một tháng, cho quản trị viên.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PartyMatchSummary {
    pub year: i32,
    pub month: u32,
    pub total: i64,
    pub unmatched: Vec<Party>,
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

/// Cấu hình hộp thư cho giao diện. Không có trường mật khẩu: chỉ cờ `has_password`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MailSettingsView {
    pub host: String,
    pub port: u32,
    /// `ssl` | `starttls` | `none`
    pub tls: String,
    pub user: String,
    pub subject_prefix: String,
    pub initial_days: i64,
    pub accept_invalid_certs: bool,
    pub has_password: bool,
    /// Đã có dòng cấu hình trong database.
    pub configured: bool,
    /// `None` = chưa kiểm tra kể từ lần lưu cuối.
    pub last_check_ok: Option<bool>,
    /// `dd/mm/yyyy HH:MM` giờ Việt Nam; rỗng nếu chưa kiểm tra.
    pub last_check_label: String,
    pub last_check_message: String,
}

/// Dữ liệu Admin gửi lên khi lưu. `password` rỗng = giữ mật khẩu cũ.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct MailSettingsInput {
    pub host: String,
    pub port: u32,
    pub tls: String,
    pub user: String,
    pub subject_prefix: String,
    pub initial_days: i64,
    pub accept_invalid_certs: bool,
    pub password: String,
}

// Không derive Debug: struct này mang mật khẩu, không được lọt vào log.
impl std::fmt::Debug for MailSettingsInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MailSettingsInput").field("host", &self.host).field("user", &self.user).finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MailActionResult {
    pub ok: bool,
    pub message: String,
}

/// Đọc cấu hình hộp thư (chỉ admin gốc). Không bao giờ trả mật khẩu.
#[server]
pub async fn mail_settings_get() -> Result<MailSettingsView, ServerFnError> {
    crate::api::auth::require_root_admin().await?;
    crate::event_visual::server::mail_settings::view(&crate::event_visual::server::main_pool())
        .await
        .map_err(crate::event_visual::server::mail_settings::db_err)
}

/// Lưu cấu hình hộp thư (chỉ admin gốc). Mật khẩu để trống = giữ mật khẩu cũ.
#[server]
pub async fn mail_settings_save(input: MailSettingsInput) -> Result<MailActionResult, ServerFnError> {
    let admin = crate::api::auth::require_root_admin().await?;
    let r = crate::event_visual::server::mail_settings::save(&crate::event_visual::server::main_pool(), Some(admin.id), &input).await;
    Ok(match r {
        Ok(()) => MailActionResult { ok: true, message: "Đã lưu cấu hình mail".into() },
        Err(message) => MailActionResult { ok: false, message },
    })
}

/// Kiểm tra kết nối hộp thư (chỉ admin gốc): đăng nhập + STAT, không đọc/xóa mail.
#[server]
pub async fn mail_settings_check() -> Result<MailActionResult, ServerFnError> {
    crate::api::auth::require_root_admin().await?;
    let (ok, message) = crate::event_visual::server::mail::check_connection().await;
    Ok(MailActionResult { ok, message })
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
    /// "left" / "right" nếu sân khấu lệch.
    pub skew: Option<String>,
    /// Dòng Layout trong phiếu, ví dụ "4766_667".
    pub layout_code: Option<String>,
    pub has_layout: bool,
    /// Số đo `stage`/`catwalk` lấy từ file layout (true) hay từ mục KỸ THUẬT (false).
    pub from_layout: bool,
    pub gap: Option<GapDto>,
    pub tiles: StageTiles,
    /// (số dãy bàn bên trái, bên phải) theo dòng Layout của phiếu.
    pub layout_rows: Option<(u32, u32)>,
}

#[server(prefix = "/api/events")]
pub async fn get_stage(id: i64) -> Result<StageView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::events::get_stage(id).await
}

/// Lịch tháng của trang Lịch và trang chủ, dựng từ bảng tiệc Banquet (số tiệc, khách, sáng/chiều, sảnh theo ngày).
/// Thuộc tính năng "Lịch tháng" (`events.month`).
#[server(prefix = "/api/events")]
pub async fn load_banquet_month(year: Option<i32>, month: Option<u32>) -> Result<MonthView, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::month_view(year, month).await
}

/// Lịch Tháng của mục LỊCH TIỆC: tiệc từ Google Sheet kèm phiếu BEO đã ghép (khớp trên 80%).
#[server(prefix = "/api/events")]
pub async fn load_party_month(year: Option<i32>, month: Option<u32>) -> Result<PartyMonth, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::parties::party_month(year, month).await
}

/// Lịch Tuần của mục LỊCH TIỆC: phiếu BEO từ mail, tuần nào cũng xem được.
#[server(prefix = "/api/events")]
pub async fn load_beo_week(year: Option<i32>, week: Option<u32>) -> Result<BeoWeek, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::parties::beo_week(year, week).await
}

/// Admin bấm "khớp %": so sánh từng tiêu chí và danh sách phiếu cùng ngày.
#[server(prefix = "/api/events")]
pub async fn match_detail(key: String) -> Result<PartyMatchInfo, ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::parties::match_detail(key).await
}

/// Ghim phiếu đang được ghép tự động của tiệc này (xác nhận thủ công).
#[server(prefix = "/api/events")]
pub async fn confirm_party_match(key: String) -> Result<(), ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::parties::confirm_match(key).await
}

/// Ghim thủ công một phiếu khác cho tiệc này (không cần đạt ngưỡng 80%).
#[server(prefix = "/api/events")]
pub async fn set_party_match(key: String, event_id: i64) -> Result<(), ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::parties::set_match(key, event_id).await
}

/// Bỏ ghim thủ công, tiệc quay về ghép tự động.
#[server(prefix = "/api/events")]
pub async fn clear_party_match(key: String) -> Result<(), ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::parties::clear_match(key).await
}

/// Các tiệc của một tháng chưa có phiếu BEO (trong Cài đặt, chỉ quản trị viên).
#[server(prefix = "/api/events")]
pub async fn match_overview(year: Option<i32>, month: Option<u32>) -> Result<PartyMatchSummary, ServerFnError> {
    crate::event_visual::server::auth::require_admin().await?;
    crate::event_visual::server::parties::overview(year, month).await
}

/// Numbers of the home card "Lịch tiệc" (dates in Vietnam time).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventsSummary {
    pub today: i64,
    /// today .. today + 6 (7 days, today included)
    pub next_7_days: i64,
    /// today .. end of the current month
    pub rest_of_month: i64,
    /// current month number (label "Tháng 12")
    pub month: u32,
    /// parties in the 7-day window whose matched BEO has a skewed stage or sizes that differ from the layout
    pub stage_check: i64,
}

/// Home card "Lịch tiệc". `None` = the user may not use `events.overview` (card hidden).
#[server(name = GetEventsSummary, prefix = "/api/events")]
pub async fn events_summary() -> Result<Option<EventsSummary>, ServerFnError> {
    // AuthUser is needed for the feature check; SSR calls do not pass through the HTTP guard.
    let user = crate::api::auth::require_user().await?;
    if !crate::api::auth::feature_allowed(&user, "events.overview").await? {
        return Ok(None);
    }
    crate::event_visual::server::summary::summary().await.map(Some)
}

/// Việc cho ô "Cần xử lý hôm nay" ở Trang chủ (chỉ gọi trong server).
#[cfg(feature = "ssr")]
pub use crate::event_visual::server::tong_quan::{bong_bong, viec_hom_nay};

/// Số ngày giữ file BEO và layout kể từ ngày tiệc (người dùng 23/12/2026: xoá file, giữ thông tin).
pub const FILE_GIU_NGAY: i64 = 30;
/// Câu báo khi mở file BEO, layout đã quá thời gian lưu.
pub const FILE_QUA_CU: &str = "Không hiển thị file do quá cũ.";

/// Một ô của khung "Tiệc theo ngày" (chọn tháng) hoặc "Tiệc theo tháng" (chọn quý).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartyCell {
    /// "23" hoặc "Tháng 12"
    pub nhan: String,
    pub so: i64,
    /// Ô chứa hôm nay
    pub hom_nay: bool,
}

/// Trang Tổng quan Lịch tiệc: mọi số đều của KỲ ĐANG CHỌN, đếm phiếu BEO như Lịch tuần (người dùng 23/12/2026).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EventsOverview {
    /// "Tháng 12/2026" / "Quý 4/2026"
    pub ky: String,
    /// Đã diễn ra + Hôm nay + Sắp tới
    pub tong: i64,
    pub da_dien_ra: i64,
    /// `None` = kỳ không chứa hôm nay
    pub hom_nay: Option<i64>,
    pub sap_toi: i64,
    pub stage_check: i64,
    /// Chọn tháng: số ô trống trước ngày 1 (tuần bắt đầu từ thứ 2). Chọn quý: `None`
    pub o_trong: Option<u32>,
    pub cells: Vec<PartyCell>,
    /// Ngày giờ · Sảnh · Tiệc · Sân khấu
    pub rows: Vec<crate::components::ui::OverviewRow>,
}

/// `None` = không được dùng `events.overview`. `ky`, `nam` lấy nguyên từ địa chỉ trang.
#[server(name = GetEventsOverview, prefix = "/api/events")]
pub async fn events_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<EventsOverview>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    if !crate::api::auth::feature_allowed(&user, "events.overview").await? {
        return Ok(None);
    }
    crate::event_visual::server::tong_quan::load(crate::components::ui::PeriodQuery::from_raw(ky.as_deref(), nam)).await.map(Some)
}

/// Tiệc Banquet trong `days` ngày tới (kể từ hôm nay, giờ Việt Nam), cho trang chủ.
#[server(prefix = "/api/events")]
pub async fn upcoming_banquet(days: i32) -> Result<Vec<EventSummary>, ServerFnError> {
    crate::event_visual::server::auth::require_user().await?;
    crate::event_visual::server::banquet::upcoming(days).await
}

/// Xem trước đồng bộ lịch Banquet từ một nguồn Google Sheet loại `banquet` (chỉ ADMIN). Không ghi gì.
#[server(prefix = "/api/events")]
pub async fn preview_banquet_sync(source_id: String) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    crate::event_visual::server::banquet::run_for_source(source_id, false).await
}

/// Đồng bộ thật: đọc lại sheet, kiểm tra lại từ đầu rồi xóa và nạp lại phần lịch Banquet của nguồn này (chỉ ADMIN).
#[server(prefix = "/api/events")]
pub async fn commit_banquet_sync(source_id: String) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    crate::event_visual::server::banquet::run_for_source(source_id, true).await
}
/// CHECKS-CC-DC: kiểu dữ liệu và hàm server của thẻ (file riêng `api/ccdc.rs`).
pub mod ccdc;
