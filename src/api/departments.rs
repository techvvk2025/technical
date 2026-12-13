//! Bộ phận và trưởng bộ phận: kiểu dữ liệu và hàm server. Logic ở `server/auth/departments.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::equipment::MutationResult;

/// Một bộ phận trong danh sách của Admin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DepartmentItem {
    pub id: String,
    pub name: String,
    pub code: String,
    pub description: String,
    /// Màu dạng #rrggbb
    pub color: String,
    pub is_active: bool,
    pub members: i64,
    /// Họ tên các trưởng bộ phận.
    pub heads: Vec<String>,
}

/// Một thành viên trong "Bộ phận của tôi".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemberItem {
    pub id: String,
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub is_active: bool,
    pub is_head: bool,
}

/// Người chưa có bộ phận (để thêm vào bộ phận).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CandidateItem {
    pub id: String,
    pub username: String,
    pub full_name: String,
    pub role: String,
}

/// Bộ phận của người đang đăng nhập.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnDepartment {
    pub id: String,
    pub name: String,
    pub color: String,
    pub is_active: bool,
    /// Người này là trưởng bộ phận.
    pub is_head: bool,
    /// Chỉ có khi là trưởng bộ phận.
    pub members: Vec<MemberItem>,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ Admin được thực hiện thao tác này, hoặc phiên đăng nhập đã hết hạn.";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

#[cfg(feature = "ssr")]
fn parse_id(text: &str) -> Result<sqlx::types::Uuid, String> {
    text.trim().parse::<sqlx::types::Uuid>().map_err(|_| "Mã không hợp lệ.".to_string())
}

#[cfg(feature = "ssr")]
fn outcome(r: Result<String, crate::server::auth::users::UserError>) -> Result<MutationResult, ServerFnError> {
    use crate::server::auth::users::UserError;
    match r {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Danh sách bộ phận (kể cả đang ngừng). Chỉ Admin.
#[server]
pub async fn list_departments() -> Result<Vec<DepartmentItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments;
    use crate::server::db;

    require_admin().await?;
    departments::list(db::pool()).await.map_err(db_error)
}

#[server]
pub async fn create_department(name: String, code: String, description: String, color: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments::{self, DeptInput};
    use crate::server::db;

    let Ok(me) = require_admin().await else { return Ok(MutationResult::failure(DENIED)) };
    // `code` của kết quả mang mã bộ phận vừa tạo (để giao diện xếp người vào ngay)
    use crate::server::auth::users::UserError;
    match departments::create(db::pool(), me.id, DeptInput { name, code, description, color }).await {
        Ok((id, message)) => Ok(MutationResult { ok: true, message, code: id.to_string() }),
        Err(UserError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn update_department(id: String, name: String, code: String, description: String, color: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments::{self, DeptInput};
    use crate::server::db;

    let Ok(me) = require_admin().await else { return Ok(MutationResult::failure(DENIED)) };
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    outcome(departments::update(db::pool(), me.id, id, DeptInput { name, code, description, color }).await)
}

/// Ngừng hoặc bật lại một bộ phận. Chỉ Admin.
#[server]
pub async fn set_department_active(id: String, active: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments;
    use crate::server::db;

    let Ok(me) = require_admin().await else { return Ok(MutationResult::failure(DENIED)) };
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    outcome(departments::set_active(db::pool(), me.id, id, active).await)
}

/// Xóa bộ phận (chỉ khi không còn thành viên). Chỉ Admin.
#[server]
pub async fn delete_department(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments;
    use crate::server::db;

    let Ok(me) = require_admin().await else { return Ok(MutationResult::failure(DENIED)) };
    let id = match parse_id(&id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    outcome(departments::delete(db::pool(), me.id, id).await)
}

/// Xếp một người vào bộ phận (hoặc bỏ bộ phận) và đặt cờ trưởng. `department_id` rỗng = chưa phân bộ phận. Chỉ Admin.
#[server]
pub async fn set_account_department(user_id: String, department_id: String, is_head: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::auth::departments;
    use crate::server::db;

    let Ok(me) = require_admin().await else { return Ok(MutationResult::failure(DENIED)) };
    let user = match parse_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    let dept = if department_id.trim().is_empty() {
        None
    } else {
        match parse_id(&department_id) {
            Ok(id) => Some(id),
            Err(m) => return Ok(MutationResult::failure(m)),
        }
    };
    outcome(departments::set_user_department(db::pool(), me.id, user, dept, is_head).await)
}

/// Bộ phận của người đang đăng nhập (None nếu chưa có). Chỉ trưởng bộ phận mới nhận danh sách thành viên.
#[server]
pub async fn my_department() -> Result<Option<OwnDepartment>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auth::departments;
    use crate::server::db;

    let me = require_user().await?;
    departments::mine(db::pool(), me.id).await.map_err(db_error)
}

/// Người chưa có bộ phận mà trưởng bộ phận có thể thêm vào. Chỉ trưởng bộ phận (kiểm trong cơ sở dữ liệu).
#[server]
pub async fn head_candidates() -> Result<Vec<CandidateItem>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auth::departments;
    use crate::server::db;

    let me = require_user().await?;
    departments::candidates(db::pool(), me.id).await.map_err(db_error)
}

/// Trưởng bộ phận thêm một người CHƯA có bộ phận vào bộ phận của mình.
#[server]
pub async fn head_add_member(user_id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auth::departments;
    use crate::server::db;

    let me = require_user().await?;
    let user = match parse_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    outcome(departments::head_add_member(db::pool(), me.id, user).await)
}

/// Trưởng bộ phận gỡ một thành viên (không phải trưởng) khỏi bộ phận của mình.
#[server]
pub async fn head_remove_member(user_id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auth::departments;
    use crate::server::db;

    let me = require_user().await?;
    let user = match parse_id(&user_id) {
        Ok(id) => id,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    outcome(departments::head_remove_member(db::pool(), me.id, user).await)
}
