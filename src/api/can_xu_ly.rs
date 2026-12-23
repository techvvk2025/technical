//! Trang chủ, ô "Cần xử lý hôm nay": việc gom từ các ứng dụng và cài đặt dùng chung (chỉ Admin sửa).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::ui::OverviewRow;

/// Một ứng dụng trong ô và các loại việc: (khóa ứng dụng, tên hiện trong ô, quyền phải có, [(khóa loại, tên, bật sẵn)]).
/// Thứ tự ở đây là thứ tự khi chọn "Theo ứng dụng". Bật sẵn = việc gấp (người dùng chọn 1a, 23/12/2026).
pub struct TodoApp {
    pub key: &'static str,
    pub name: &'static str,
    pub feature: &'static str,
    pub kinds: &'static [(&'static str, &'static str, bool)],
}

pub const TODO_APPS: &[TodoApp] = &[
    TodoApp {
        key: "maintenance",
        name: "Bảo trì",
        feature: "maintenance.overview",
        kinds: &[("maintenance.late", "Trễ hạn", true), ("maintenance.today", "Đến hạn hôm nay", true)],
    },
    TodoApp {
        key: "suachua",
        name: crate::apps::SUACHUA_NAME,
        feature: "suachua.view",
        kinds: &[("suachua.overdue", "Quá hạn", true), ("suachua.open", "Chờ xử lý", false), ("suachua.waiting", "Đang chờ duyệt", false)],
    },
    TodoApp {
        key: "events",
        name: "Lịch tiệc",
        feature: "events.month",
        kinds: &[("events.stage", "Cần kiểm tra sân khấu", true), ("events.no_beo", "Chưa có BEO", false)],
    },
    TodoApp {
        key: "hoso",
        name: "Hồ sơ",
        feature: "hoso.view",
        kinds: &[("hoso.expired", "Hết hạn", true), ("hoso.soon", "Sắp hết hạn", false)],
    },
];

pub const ROW_COUNT_MAX: i32 = 50;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TodoSettings {
    /// Số dòng hiện trước khi bấm "Xem cả N việc"
    pub row_count: i32,
    /// false = Theo hạn (trễ lâu nhất lên đầu), true = Theo ứng dụng
    pub by_app: bool,
    /// Các loại việc được tick
    pub kinds: Vec<String>,
    /// Ứng dụng tắt "Đưa vào" (vẫn nhớ các ô đã tick)
    pub apps_off: Vec<String>,
}

impl Default for TodoSettings {
    fn default() -> Self {
        let kinds = TODO_APPS.iter().flat_map(|a| a.kinds).filter(|k| k.2).map(|k| k.0.to_string()).collect();
        TodoSettings { row_count: 5, by_app: false, kinds, apps_off: Vec::new() }
    }
}

impl TodoSettings {
    /// Loại việc của một ứng dụng đang được đưa vào ô.
    pub fn kinds_of(&self, app: &TodoApp) -> Vec<&'static str> {
        if self.apps_off.iter().any(|a| a == app.key) {
            return Vec::new();
        }
        app.kinds.iter().map(|k| k.0).filter(|k| self.kinds.iter().any(|s| s == k)).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TodoBox {
    pub row_count: usize,
    pub total: i64,
    /// Ứng dụng · Việc · Hạn · Trạng thái
    pub rows: Vec<OverviewRow>,
    /// Ứng dụng không đọc được số liệu (chỉ gửi cho Admin)
    pub failed: Vec<String>,
}

/// Việc cần xử lý trong phạm vi người dùng được xem. `None` = người này không dùng được ứng dụng nào trong ô.
#[server]
pub async fn can_xu_ly() -> Result<Option<TodoBox>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::server::can_xu_ly::load(&user).await
}

#[server]
pub async fn can_xu_ly_cai_dat() -> Result<TodoSettings, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::can_xu_ly::settings().await
}

/// `kinds`, `apps_off`: các khóa cách nhau bằng dấu phẩy (danh sách rỗng không gửi được dạng Vec qua form).
#[server]
pub async fn can_xu_ly_luu(row_count: i32, by_app: bool, kinds: String, apps_off: String) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::can_xu_ly::save(&user, row_count, by_app, &kinds, &apps_off).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_dinh_chi_viec_gap_va_tat_ung_dung() {
        let mut s = TodoSettings::default();
        assert_eq!(s.kinds, ["maintenance.late", "maintenance.today", "suachua.overdue", "events.stage", "hoso.expired"]);
        assert_eq!(s.kinds_of(&TODO_APPS[1]), ["suachua.overdue"]);
        s.apps_off.push("suachua".into());
        assert!(s.kinds_of(&TODO_APPS[1]).is_empty());
        for a in TODO_APPS {
            assert!(crate::apps::find(a.key).is_some() && crate::apps::FEATURES.iter().any(|f| f.key == a.feature), "{}", a.key);
        }
    }
}
