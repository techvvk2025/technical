//! Bong bóng thông báo: số việc mới của từng ứng dụng, chỉ cho tài khoản được Admin chỉ định.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// (ứng dụng, tính năng phải được dùng thì mới có bong bóng)
pub const UNG_DUNG: [(&str, &str); 5] = [
    ("maintenance", "maintenance.history_view"),
    ("suachua", "suachua.view"),
    ("events", "events.week"),
    ("hoso", "hoso.view"),
    ("nangluong", "nangluong.overview"),
];

/// Người nhận của một ứng dụng (màn Cài đặt ứng dụng).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NguoiNhan {
    pub app: String,
    /// ID tài khoản được nhận
    pub nhan: Vec<String>,
    /// ID tài khoản không có quyền xem ứng dụng (chọn cũng không có bong bóng)
    pub khong_quyen: Vec<String>,
}

pub use crate::components::bong_bong::chu;

/// Số mới của các ứng dụng khác, và tin tính năng mới của ứng dụng đang mở (người này chưa xem).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SoMoi {
    pub so: Vec<(String, i64)>,
    pub tin: Vec<String>,
}

/// Số mới của từng ứng dụng (chỉ trả ứng dụng có số > 0). `dang_mo` = ứng dụng đang mở (rỗng = không có): coi như đã xem.
#[server]
pub async fn bong_bong_so(dang_mo: String) -> Result<SoMoi, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::server::bong_bong::so(&user, &dang_mo).await
}

#[server]
pub async fn bong_bong_nguoi_nhan() -> Result<Vec<NguoiNhan>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::bong_bong::nguoi_nhan().await
}

/// `ids`: ID các tài khoản được nhận, cách nhau bằng dấu phẩy (rỗng = không ai nhận).
#[server]
pub async fn bong_bong_luu(app: String, ids: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::bong_bong::luu(&user, &app, &ids).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ung_dung_va_tinh_nang_khop_nhau() {
        for (app, f) in UNG_DUNG {
            assert_eq!(crate::apps::find_feature(f).map(|f| f.app()), Some(app), "{f}");
        }
        assert_eq!((chu(7), chu(99), chu(100)), ("7".into(), "99".into(), "99+".into()));
    }
}
