//! Một lỗi / cảnh báo khi đọc dữ liệu từ Google Sheet (dùng chung cho các trang nguồn).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IssueDto {
    /// Số dòng trong file CSV (khớp số dòng khi mở bằng Excel); 0 = vấn đề của cả file.
    pub line: usize,
    /// "ERROR" | "WARNING" | "INFO"
    pub severity: String,
    pub message: String,
    /// Ô trong sheet ("D37"); rỗng nếu không xác định (TASK-182).
    #[serde(default)]
    pub cell: String,
    /// Nội dung ô đọc được (đã cắt); rỗng nếu không có.
    #[serde(default)]
    pub content: String,
    /// Mã loại lỗi (`IssueCode::as_str`), "other" nếu không phân loại.
    #[serde(default)]
    pub code: String,
    /// Gợi ý "Cách sửa" theo mã lỗi.
    #[serde(default)]
    pub hint: String,
}
