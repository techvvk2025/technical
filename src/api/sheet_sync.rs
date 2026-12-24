//! TASK-105: server function đồng bộ Google Sheet -> ứng dụng (chỉ ADMIN),
//! và hai hàm đọc dữ liệu đã đồng bộ (Sửa chữa, lịch sử bảo trì của một thiết bị).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

pub use crate::api::import::IssueDto;

/// Số mục tối đa của mỗi danh sách trong bản xem trước (phần còn lại chỉ hiện số lượng).
pub const MAX_LIST: usize = 200;

/// Một cột đã ghép theo tên tiêu đề. `letter` rỗng = không thấy cột này trong sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncColumn {
    pub expected: String,
    pub letter: String,
    pub header: String,
}

/// Cột trong sheet mà ứng dụng chưa có chỗ lưu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncUnsaved {
    pub letter: String,
    pub header: String,
    /// Số dòng có dữ liệu ở cột này.
    pub filled: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncLine {
    pub code: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncChange {
    pub code: String,
    /// Tên các trường đổi, ví dụ "tên, vị trí".
    pub fields: String,
    /// Chi tiết trước -> sau.
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncUnknown {
    pub code: String,
    pub name: String,
    pub location: String,
    pub rows: usize,
}

/// Kết quả xem trước (chạy thử rồi hoàn tác) hoặc kết quả đồng bộ thật (`committed = true`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncPreview {
    /// false = không đồng bộ được; `message` nói lý do.
    pub ok: bool,
    pub message: String,
    pub committed: bool,
    /// "equipment" | "maintenance_log" | "repair_log"
    pub kind: String,
    pub label: String,
    /// Số dòng có dữ liệu trong sheet (không tính dòng trống).
    pub total_rows: usize,
    pub blank_rows: usize,
    pub new_rows: usize,
    pub updated_rows: usize,
    pub unchanged_rows: usize,
    /// Số dòng bị bỏ qua vì lỗi (mỗi lỗi nằm trong `issues`).
    pub error_rows: usize,
    pub columns: Vec<SyncColumn>,
    pub unsaved_columns: Vec<SyncUnsaved>,
    pub new_items: Vec<SyncLine>,
    pub changes: Vec<SyncChange>,
    pub unknown_ids: Vec<SyncUnknown>,
    pub unknown_total: usize,
    /// Thiết bị có trong ứng dụng nhưng không có trong sheet (giữ nguyên, chỉ liệt kê).
    pub not_in_sheet: Vec<String>,
    pub not_in_sheet_total: usize,
    pub issues: Vec<IssueDto>,
    pub issues_truncated: bool,
    /// Equipment that exists only as hidden and was skipped (never re-created).
    pub skipped_hidden: usize,
    /// Non-empty = a large change that needs the admin's tick before it can be committed.
    pub confirm_reason: String,
    /// Fingerprint of the sheet data this result is based on; sent back with the commit.
    pub data_hash: String,
}

impl SyncPreview {
    /// One-line result for `last_sync_message` (manual and scheduled runs).
    pub fn summary_line(&self) -> String {
        let mut s = format!(
            "{} mới, {} cập nhật, {} giữ nguyên, {} lỗi",
            self.new_rows, self.updated_rows, self.unchanged_rows, self.error_rows
        );
        if self.skipped_hidden > 0 {
            s.push_str(&format!(", bỏ qua {} thiết bị đang ẩn", self.skipped_hidden));
        }
        s
    }

    /// Dữ liệu chung: mục không còn trong Sheet chuyển sang "Ngừng" khi đồng bộ (không xóa).
    pub fn stops_missing(&self) -> bool {
        self.kind == crate::api::du_lieu_chung::KIND
    }

    /// Dòng không còn trong Sheet bị xóa khỏi app khi đồng bộ (lịch Banquet, Năng Lượng); loại khác giữ nguyên.
    pub fn removes_missing(&self) -> bool {
        self.kind == "banquet" || crate::nang_luong::cot::la_nang_luong(&self.kind)
    }

    /// Có dòng không còn trong Sheet mà lượt đồng bộ sẽ xóa hoặc ngừng.
    fn missing_counts(&self) -> bool {
        (self.removes_missing() || self.stops_missing()) && self.not_in_sheet_total > 0
    }

    /// Sheet có dữ liệu mới / khác app (nút "Kiểm tra dữ liệu" → "Đồng bộ app" sáng): dòng mới, dòng cập nhật, hoặc
    /// (lịch Banquet, Năng Lượng) dòng trong app không còn trong Sheet sẽ bị xóa khi đồng bộ.
    pub fn has_changes(&self) -> bool {
        self.ok && !self.committed && (self.new_rows > 0 || self.updated_rows > 0 || self.missing_counts())
    }

    /// Câu ngắn sau "Kiểm tra dữ liệu".
    pub fn check_line(&self) -> String {
        if !self.ok {
            return self.message.clone();
        }
        if !self.has_changes() {
            return "Sheet không có dữ liệu mới so với app.".to_string();
        }
        let mut parts = Vec::new();
        if self.new_rows > 0 {
            parts.push(format!("{} mới", self.new_rows));
        }
        if self.updated_rows > 0 {
            parts.push(format!("{} cập nhật", self.updated_rows));
        }
        if self.missing_counts() {
            parts.push(format!("{} không còn trong Sheet", self.not_in_sheet_total));
        }
        format!("Sheet có dữ liệu mới: {}.", parts.join(", "))
    }

    pub fn blocked(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceLogItem {
    pub date: String,
    pub form: String,
    pub content: String,
    pub image_ref: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
async fn run_sync(
    actor: sqlx::types::Uuid,
    source_id: String,
    opts: crate::server::sheet_sync::db::RunOpts,
) -> Result<SyncPreview, ServerFnError> {
    use crate::server::db;
    use crate::server::sheet_sync::db::{run, SyncError};
    let commit = opts.commit;

    let id = match sqlx::types::Uuid::parse_str(source_id.trim()) {
        Ok(v) => v,
        Err(_) => return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ")),
    };
    let result = run(db::pool(), actor, id, &opts).await;
    if commit {
        // Ghi để Cài đặt hiện "lần đồng bộ gần nhất" cả khi đồng bộ bằng tay
        match &result {
            Ok(p) if p.ok => crate::server::sync_schedule::record(db::pool(), id, true, &p.summary_line(), false).await,
            Ok(p) => crate::server::sync_schedule::record(db::pool(), id, false, &p.message, false).await,
            Err(SyncError::Blocked(m)) => crate::server::sync_schedule::record(db::pool(), id, false, m, false).await,
            // Busy is not a failed sync: do not overwrite last_sync_*.
            Err(SyncError::Db(_)) | Err(SyncError::Busy) => {}
        }
    }
    match result {
        Ok(p) => Ok(p),
        Err(SyncError::Blocked(m)) => Ok(SyncPreview::blocked(m)),
        Err(SyncError::Busy) => Ok(SyncPreview::blocked(crate::server::sync_lock::BUSY_MSG)),
        Err(SyncError::Db(e)) => Err(db_error(e)),
    }
}

/// Xem trước: đọc sheet, chạy thử toàn bộ rồi hoàn tác. Chưa ghi gì vào database.
#[server(prefix = "/api/maintenance")]
pub async fn preview_sheet_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(SyncPreview::blocked(DENIED));
    };
    run_sync(me.id, source_id, crate::server::sheet_sync::db::RunOpts::preview()).await
}

/// Đồng bộ thật. Đọc lại sheet và kiểm tra lại từ đầu (sheet có thể đã đổi từ lúc xem trước).
#[server(prefix = "/api/maintenance")]
// One line on purpose: tests/app_isolation.rs scans for lines that start with `#[server`.
pub async fn commit_sheet_sync(source_id: String, #[server(default)] confirm: bool, #[server(default)] expected_hash: String) -> Result<SyncPreview, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(SyncPreview::blocked(DENIED));
    };
    let expected = expected_hash.trim();
    let opts = crate::server::sheet_sync::db::RunOpts {
        commit: true,
        confirmed: confirm,
        expected_hash: (!expected.is_empty()).then(|| expected.to_string()),
    };
    run_sync(me.id, source_id, opts).await
}

/// Lịch sử bảo trì đã đồng bộ của một thiết bị (theo mã thiết bị, không phân biệt hoa thường).
#[server(prefix = "/api/maintenance")]
pub async fn equipment_maintenance_log(code: String) -> Result<Vec<MaintenanceLogItem>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    let code = crate::server::ma_thiet_bi::ma_nay(db::pool(), &code).await.map_err(db_error)?.unwrap_or(code);
    type Row = (String, String, String, String, String, String, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT to_char(performed_on, 'DD/MM/YYYY'), COALESCE(form, ''), COALESCE(content, ''), \
                COALESCE(image_ref, ''), COALESCE(performed_by, ''), COALESCE(helper, ''), COALESCE(note, '') \
         FROM maintenance_log_entries \
         WHERE upper(equipment_code) = upper($1) \
         ORDER BY performed_on DESC, created_at DESC \
         LIMIT 200",
    )
    .bind(code.trim())
    .fetch_all(&crate::server::databases::routing::pool_or("lich_su_bao_tri", db::pool()))
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(|(date, form, content, image_ref, performed_by, helper, note)| MaintenanceLogItem {
            date,
            form,
            content,
            image_ref,
            performed_by,
            helper,
            note,
        })
        .collect())
}

#[cfg(test)]
mod kiem_tra_du_lieu_tests {
    use super::SyncPreview;

    /// "Đồng bộ app" chỉ sáng khi Sheet có dữ liệu mới / khác app (task-ccdc-cai-dat.md, 21/12/2026).
    #[test]
    fn has_changes_only_with_new_updated_or_banquet_removed() {
        let p = |kind: &str, new_rows, updated_rows, gone| SyncPreview { ok: true, kind: kind.into(), new_rows, updated_rows, not_in_sheet_total: gone, ..Default::default() };
        assert!(!p("equipment", 0, 0, 5).has_changes(), "thiết bị không có trong Sheet được giữ nguyên");
        assert!(p("equipment", 1, 0, 0).has_changes() && p("repair_log", 0, 2, 0).has_changes());
        assert!(p("banquet", 0, 0, 1).has_changes());
        assert!(!SyncPreview::blocked("lỗi").has_changes());
        assert_eq!(p("equipment", 0, 0, 0).check_line(), "Sheet không có dữ liệu mới so với app.");
        assert_eq!(p("banquet", 2, 0, 1).check_line(), "Sheet có dữ liệu mới: 2 mới, 1 không còn trong Sheet.");
    }
}
