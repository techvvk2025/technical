//! Trang mở ra khi quét mã QR (`/q/<mẫu>?m=<mã>`). Thuộc phần lõi: người quét không cần quyền Tool hỗ trợ.
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Form có sẵn gắn được vào mẫu QR: (khóa, tên, quyền của người quét phải có).
pub const FORM: [(&str, &str, &str); 2] = [("bao_sua", "Báo sửa chữa", "suachua.report"), ("bao_tri", "Ghi bảo trì", "maintenance.history_add")];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quet {
    /// Vì sao không mở được; rỗng = được
    pub loi: String,
    pub mau: String,
    pub ma: String,
    pub ten: String,
    /// (tên form, đường dẫn), chỉ các form người quét được dùng
    pub form: Vec<(String, String)>,
}

/// Người đã đăng nhập vừa quét mã: ghi lịch sử, trả các form được dùng.
#[server]
pub async fn quet_qr(mau: String, ma: String) -> Result<Quet, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let mut duoc = Vec::new();
    for (khoa, _, quyen) in FORM {
        if crate::api::auth::feature_allowed(&me, quyen).await? {
            duoc.push(khoa);
        }
    }
    crate::server::quet_qr::quet(crate::server::db::pool(), &me, &mau, &ma, &duoc).await.map_err(|e| {
        leptos::logging::error!("quét mã QR: {e}");
        ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
    })
}
