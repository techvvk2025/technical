//! Kiểu dữ liệu và hàm server (`/api/hoso/...`) của trang Hướng dẫn vận hành. Lộ ra ngoài qua `crate::ho_so::api`.
//! Quyền: xem = "Hướng dẫn vận hành" (`hoso.guide`), thêm = "Thêm hướng dẫn" (`hoso.guide_add`); mỗi hàm tự kiểm.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Một hướng dẫn (một dòng của tab "HUONG DAN VAN HANH").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HdRow {
    /// `r<số dòng Sheet>`: dùng cho nút "+ File".
    pub key: String,
    pub name: String,
    /// Chữ trong ô Nhóm.
    pub group: String,
    /// Tên nhóm của Danh sách thiết bị khớp với ô Nhóm, hoặc `~khac` khi không khớp nhóm nào.
    pub group_key: String,
    /// Mã thiết bị (ô Mã thiết bị).
    pub device: String,
    /// Tên thiết bị trong Danh sách thiết bị (rỗng khi không thấy mã).
    pub device_name: String,
    pub version: String,
    /// dd/mm/yyyy
    pub updated: String,
    /// ID file Drive của ô File.
    pub file_id: Option<String>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HdView {
    /// false: chưa khai báo Sheet của Hồ sơ.
    pub configured: bool,
    /// Lý do không đọc được (chưa có tab, thiếu cột, thiếu quyền…).
    pub problem: Option<String>,
    pub rows: Vec<HdRow>,
    /// Nhóm của Danh sách thiết bị có hướng dẫn, kèm số hướng dẫn.
    pub groups: Vec<(String, usize)>,
    /// Số hướng dẫn có nhóm không nằm trong Danh sách thiết bị.
    pub other: usize,
    /// Thiết bị có trong các hướng dẫn: (mã, chữ hiện).
    pub devices: Vec<(String, String)>,
    pub can_add: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HdDevice {
    pub code: String,
    pub name: String,
    pub group: String,
}

/// Dữ liệu cho cửa sổ "Thêm hướng dẫn".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HdOptions {
    /// Nhóm thiết bị của Danh sách thiết bị.
    pub groups: Vec<String>,
    pub devices: Vec<HdDevice>,
    pub max_mb: usize,
}

/// File để mở bằng trình xem.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HdFile {
    pub id: String,
    pub name: String,
    /// "pdf", "anh", "word", "bang" hoặc "" (không xem được trong app).
    pub xem: String,
}

/// Danh sách hướng dẫn, nhóm và thiết bị để lọc.
#[server(prefix = "/api/hoso")]
pub async fn hoso_hd_list() -> Result<HdView, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    crate::ho_so::huong_dan::server::list(&user).await
}

/// Nhóm và thiết bị của Danh sách thiết bị cho cửa sổ "Thêm hướng dẫn".
#[server(prefix = "/api/hoso")]
pub async fn hoso_hd_options() -> Result<HdOptions, ServerFnError> {
    let user = crate::ho_so::server::auth::editor().await?;
    crate::ho_so::huong_dan::server::options(&user).await
}

/// Tên và trình xem của một file hướng dẫn (chỉ file nằm dưới thư mục gốc Hồ sơ).
#[server(prefix = "/api/hoso")]
pub async fn hoso_hd_file(id: String) -> Result<HdFile, ServerFnError> {
    let user = crate::ho_so::server::auth::viewer().await?;
    crate::ho_so::huong_dan::server::file(&user, &id).await
}
