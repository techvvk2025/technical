//! Bộ phận và trưởng bộ phận (migration 0018).
//!
//! Quy tắc:
//! - Mỗi người thuộc tối đa MỘT bộ phận; mỗi bộ phận có thể có nhiều trưởng.
//! - Chỉ người đã có bộ phận mới được làm trưởng, và trưởng phải từ Người quản trị (EDITOR) trở lên (cơ sở dữ liệu cũng chặn).
//! - Chỉ Admin tạo/sửa/ngừng/xóa bộ phận, xếp người và đặt cờ trưởng. Xóa bộ phận chỉ khi không còn thành viên.
//! - Trưởng bộ phận chỉ THÊM người CHƯA có bộ phận vào bộ phận của mình và GỠ thành viên (không phải trưởng) của mình.
//!   Không đổi vai trò, không tạo tài khoản. Quyền trưởng được kiểm trong cơ sở dữ liệu ở mỗi lần gọi, không dựa vào bộ nhớ đệm phiên.
//! - Người chưa có bộ phận xét theo vai trò, trừ tính năng có giới hạn bộ phận (bị chặn — QT15, `server::apps::evaluate`).

use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::users::UserError;
use crate::api::departments::{CandidateItem, DepartmentItem, MemberItem, OwnDepartment};
use crate::api::settings::role_label;

#[derive(Clone, Debug)]
pub struct DeptInput {
    pub name: String,
    pub code: String,
    pub description: String,
    pub color: String,
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Chuẩn hóa và kiểm tra dữ liệu nhập (cơ sở dữ liệu có ràng buộc tương ứng).
pub fn validate(input: &DeptInput) -> Result<DeptInput, String> {
    let name = collapse(&input.name);
    if name.is_empty() || name.chars().count() > 60 {
        return Err("Tên bộ phận từ 1 đến 60 ký tự.".to_string());
    }
    let code = input.code.trim().to_uppercase();
    if code.is_empty() || code.len() > 12 || !code.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        return Err("Mã ngắn gồm chữ không dấu, số hoặc dấu gạch dưới, tối đa 12 ký tự (ví dụ KT, BEP).".to_string());
    }
    let description = collapse(&input.description);
    if description.chars().count() > 200 {
        return Err("Mô tả tối đa 200 ký tự.".to_string());
    }
    let color = input.color.trim().to_lowercase();
    let ok_color = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if !ok_color {
        return Err("Màu phải có dạng #rrggbb.".to_string());
    }
    Ok(DeptInput { name, code, description, color })
}

fn is_unique_violation(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(d) if d.code().as_deref() == Some("23505"))
}

async fn log(conn: &mut PgConnection, actor: Uuid, entity_type: &str, entity_id: Uuid, action: &str, summary: &str, before: Value, after: Value) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(actor)
    .bind(entity_type)
    .bind(entity_id)
    .bind(action)
    .bind(summary)
    .bind(Some(before))
    .bind(Some(after))
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn list(pool: &PgPool) -> Result<Vec<DepartmentItem>, sqlx::Error> {
    type Row = (Uuid, String, String, String, String, bool, i64, Vec<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT d.id, d.name, d.code, d.description, d.color, d.is_active, count(u.id), \
                coalesce(array_agg(u.full_name ORDER BY u.full_name) FILTER (WHERE u.is_department_head), '{}') \
         FROM departments d LEFT JOIN users u ON u.department_id = d.id \
         GROUP BY d.id ORDER BY d.is_active DESC, d.sort_order, lower(d.name)",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, code, description, color, is_active, members, heads)| DepartmentItem {
            id: id.to_string(),
            name,
            code,
            description,
            color,
            is_active,
            members,
            heads,
        })
        .collect())
}

pub async fn create(pool: &PgPool, actor: Uuid, input: DeptInput) -> Result<(Uuid, String), UserError> {
    let v = validate(&input).map_err(UserError::Invalid)?;
    let mut tx = pool.begin().await?;
    let res: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO departments (name, code, description, color, sort_order) \
         VALUES ($1, $2, $3, $4, COALESCE((SELECT max(sort_order) + 1 FROM departments), 0)) RETURNING id",
    )
    .bind(&v.name)
    .bind(&v.code)
    .bind(&v.description)
    .bind(&v.color)
    .fetch_one(&mut *tx)
    .await;
    let id = match res {
        Ok(id) => id,
        Err(e) if is_unique_violation(&e) => return Err(UserError::Invalid("Tên hoặc mã bộ phận này đã có.".to_string())),
        Err(e) => return Err(e.into()),
    };
    log(&mut tx, actor, "department", id, "CREATE", &format!("Thêm bộ phận {}", v.name), json!({}), json!({ "name": v.name, "code": v.code })).await?;
    tx.commit().await?;
    Ok((id, format!("Đã thêm bộ phận {}", v.name)))
}

pub async fn update(pool: &PgPool, actor: Uuid, id: Uuid, input: DeptInput) -> Result<String, UserError> {
    let v = validate(&input).map_err(UserError::Invalid)?;
    let mut tx = pool.begin().await?;
    let old: Option<(String, String, String, String)> =
        sqlx::query_as("SELECT name, code, description, color FROM departments WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((oname, ocode, odesc, ocolor)) = old else {
        return Err(UserError::Invalid("Không tìm thấy bộ phận.".to_string()));
    };
    if (oname.as_str(), ocode.as_str(), odesc.as_str(), ocolor.as_str()) == (v.name.as_str(), v.code.as_str(), v.description.as_str(), v.color.as_str()) {
        return Err(UserError::Invalid("Không có thay đổi nào để lưu.".to_string()));
    }
    let res = sqlx::query("UPDATE departments SET name = $2, code = $3, description = $4, color = $5, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(&v.name)
        .bind(&v.code)
        .bind(&v.description)
        .bind(&v.color)
        .execute(&mut *tx)
        .await;
    match res {
        Ok(_) => {}
        Err(e) if is_unique_violation(&e) => return Err(UserError::Invalid("Tên hoặc mã bộ phận này đã có.".to_string())),
        Err(e) => return Err(e.into()),
    }
    log(
        &mut tx,
        actor,
        "department",
        id,
        "UPDATE",
        &format!("Sửa bộ phận {}", v.name),
        json!({ "name": oname, "code": ocode, "description": odesc, "color": ocolor }),
        json!({ "name": v.name, "code": v.code, "description": v.description, "color": v.color }),
    )
    .await?;
    tx.commit().await?;
    Ok(format!("Đã cập nhật bộ phận {}", v.name))
}

/// Ngừng hoặc bật lại. Bộ phận ngừng không nhận thêm người; thành viên hiện có giữ nguyên.
pub async fn set_active(pool: &PgPool, actor: Uuid, id: Uuid, active: bool) -> Result<String, UserError> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, bool)> = sqlx::query_as("SELECT name, is_active FROM departments WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((name, was)) = row else { return Err(UserError::Invalid("Không tìm thấy bộ phận.".to_string())) };
    if was == active {
        return Err(UserError::Invalid("Bộ phận đã ở trạng thái này.".to_string()));
    }
    sqlx::query("UPDATE departments SET is_active = $2, updated_at = now() WHERE id = $1").bind(id).bind(active).execute(&mut *tx).await?;
    let verb = if active { "Bật lại" } else { "Ngừng" };
    log(&mut tx, actor, "department", id, "UPDATE", &format!("{verb} bộ phận {name}"), json!({ "is_active": was }), json!({ "is_active": active })).await?;
    tx.commit().await?;
    Ok(format!("Đã {} bộ phận {name}", if active { "bật lại" } else { "ngừng" }))
}

/// Xóa hẳn bộ phận, chỉ khi không còn thành viên (khóa ngoại cũng chặn ở cơ sở dữ liệu).
pub async fn delete(pool: &PgPool, actor: Uuid, id: Uuid) -> Result<String, UserError> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, String)> = sqlx::query_as("SELECT name, code FROM departments WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((name, code)) = row else { return Err(UserError::Invalid("Không tìm thấy bộ phận.".to_string())) };
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE department_id = $1").bind(id).fetch_one(&mut *tx).await?;
    if members > 0 {
        return Err(UserError::Invalid(format!("Bộ phận {name} còn {members} thành viên. Hãy chuyển hoặc gỡ hết thành viên trước, hoặc chỉ Ngừng bộ phận.")));
    }
    // Phần 2 (B7 a): bộ phận còn phiếu yêu cầu dùng tới thì chỉ ngưng, không xóa (khóa ngoại giữa nhóm đã gỡ)
    let tickets: i64 = sqlx::query_scalar("SELECT count(*) FROM facility_repairs WHERE department_id = $1")
        .bind(id)
        .fetch_one(&crate::server::databases::routing::pool_or("phieu_yeu_cau", pool))
        .await?;
    if tickets > 0 {
        return Err(UserError::Invalid(format!("Bộ phận {name} còn {tickets} phiếu yêu cầu sửa chữa. Không xóa được, chỉ Ngừng bộ phận.")));
    }
    let technical: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM facility_repair_settings WHERE technical_department_id = $1)").bind(id).fetch_one(&mut *tx).await?;
    if technical {
        return Err(UserError::Invalid(format!("{name} đang là bộ phận kỹ thuật của MAINTENANCE REQUIRED. Chọn bộ phận khác ở Cài đặt ứng dụng trước khi xóa.")));
    }
    sqlx::query("UPDATE feature_settings SET allowed_departments = array_remove(allowed_departments, $1) WHERE $1 = ANY(allowed_departments)").bind(id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM departments WHERE id = $1").bind(id).execute(&mut *tx).await?;
    log(&mut tx, actor, "department", id, "DELETE", &format!("Xóa bộ phận {name}"), json!({ "name": name, "code": code }), json!({})).await?;
    tx.commit().await?;
    crate::server::apps::invalidate();
    Ok(format!("Đã xóa bộ phận {name}"))
}

/// Admin xếp một người vào bộ phận (`dept` = None: bỏ bộ phận) và đặt cờ trưởng.
/// Bỏ bộ phận thì cờ trưởng tự mất. Làm trưởng cần vai trò từ Người quản trị trở lên.
pub async fn set_user_department(pool: &PgPool, actor: Uuid, user_id: Uuid, dept: Option<Uuid>, is_head: bool) -> Result<String, UserError> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, String, String, Option<Uuid>, bool)> =
        sqlx::query_as("SELECT username, full_name, role, department_id, is_department_head FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((username, _full_name, role, old_dept, old_head)) = row else {
        return Err(UserError::Invalid("Không tìm thấy tài khoản.".to_string()));
    };
    let is_head = is_head && dept.is_some();
    if is_head && role == "VIEWER" {
        return Err(UserError::Invalid("Trưởng bộ phận phải từ Người quản trị trở lên. Hãy nâng vai trò trước.".to_string()));
    }
    let dept_name: Option<String> = match dept {
        Some(d) => {
            let r: Option<(String, bool)> = sqlx::query_as("SELECT name, is_active FROM departments WHERE id = $1 FOR SHARE").bind(d).fetch_optional(&mut *tx).await?;
            let Some((name, active)) = r else { return Err(UserError::Invalid("Không tìm thấy bộ phận.".to_string())) };
            if !active && old_dept != Some(d) {
                return Err(UserError::Invalid(format!("Bộ phận {name} đang ngừng, hãy bật lại trước khi xếp người vào.")));
            }
            Some(name)
        }
        None => None,
    };
    if old_dept == dept && old_head == is_head {
        return Err(UserError::Invalid("Không có thay đổi nào để lưu.".to_string()));
    }
    sqlx::query("UPDATE users SET department_id = $2, is_department_head = $3 WHERE id = $1").bind(user_id).bind(dept).bind(is_head).execute(&mut *tx).await?;
    let summary = match (&dept_name, is_head) {
        (Some(n), true) => format!("Xếp {username} vào bộ phận {n} (trưởng bộ phận)"),
        (Some(n), false) => format!("Xếp {username} vào bộ phận {n}"),
        (None, _) => format!("Bỏ bộ phận của {username}"),
    };
    log(
        &mut tx,
        actor,
        "user",
        user_id,
        "UPDATE",
        &summary,
        json!({ "username": username, "department_id": old_dept.map(|d| d.to_string()), "is_department_head": old_head }),
        json!({ "username": username, "department_id": dept.map(|d| d.to_string()), "is_department_head": is_head }),
    )
    .await?;
    tx.commit().await?;
    crate::server::auth::session::clear_cache();
    Ok(format!("Đã cập nhật bộ phận của {username}"))
}

/// Thông tin trưởng bộ phận của một người, đọc thẳng từ cơ sở dữ liệu: (bộ phận, tên, đang dùng?). None nếu không phải trưởng.
async fn head_of(conn: &mut PgConnection, user_id: Uuid) -> Result<Option<(Uuid, String, bool)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.id, d.name, d.is_active FROM users u JOIN departments d ON d.id = u.department_id \
         WHERE u.id = $1 AND u.is_active AND u.is_department_head",
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await
}

const NOT_HEAD: &str = "Bạn không phải trưởng bộ phận.";

/// Trưởng bộ phận thêm một người CHƯA có bộ phận vào bộ phận của mình (không kéo người từ bộ phận khác).
pub async fn head_add_member(pool: &PgPool, head: Uuid, user_id: Uuid) -> Result<String, UserError> {
    let mut tx = pool.begin().await?;
    let Some((dept, dept_name, dept_active)) = head_of(&mut tx, head).await? else { return Err(UserError::Invalid(NOT_HEAD.to_string())) };
    if !dept_active {
        return Err(UserError::Invalid(format!("Bộ phận {dept_name} đang ngừng nên không thêm người được.")));
    }
    if user_id == head {
        return Err(UserError::Invalid("Bạn đã thuộc bộ phận này.".to_string()));
    }
    let row: Option<(String, bool, Option<Uuid>, String)> = sqlx::query_as("SELECT username, is_active, department_id, role FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE").bind(user_id).fetch_optional(&mut *tx).await?;
    let Some((username, active, current, target_role)) = row else { return Err(UserError::Invalid("Không tìm thấy tài khoản.".to_string())) };
    if target_role == "ADMIN" {
        return Err(UserError::Invalid("Trưởng bộ phận không thêm được Admin. Chỉ Admin xếp Admin vào bộ phận.".to_string()));
    }
    if !active {
        return Err(UserError::Invalid("Tài khoản này đang bị khóa.".to_string()));
    }
    if current.is_some() {
        return Err(UserError::Invalid("Người này đã thuộc một bộ phận. Chỉ Admin mới chuyển được bộ phận.".to_string()));
    }
    sqlx::query("UPDATE users SET department_id = $2, is_department_head = FALSE WHERE id = $1").bind(user_id).bind(dept).execute(&mut *tx).await?;
    log(&mut tx, head, "user", user_id, "UPDATE", &format!("Trưởng bộ phận thêm {username} vào bộ phận {dept_name}"), json!({ "username": username, "department_id": null }), json!({ "username": username, "department_id": dept.to_string() })).await?;
    tx.commit().await?;
    crate::server::auth::session::clear_cache();
    Ok(format!("Đã thêm {username} vào bộ phận {dept_name}"))
}

/// Trưởng bộ phận gỡ một thành viên (không phải trưởng) khỏi bộ phận của mình.
pub async fn head_remove_member(pool: &PgPool, head: Uuid, user_id: Uuid) -> Result<String, UserError> {
    let mut tx = pool.begin().await?;
    let Some((dept, dept_name, _)) = head_of(&mut tx, head).await? else { return Err(UserError::Invalid(NOT_HEAD.to_string())) };
    if user_id == head {
        return Err(UserError::Invalid("Trưởng bộ phận không tự gỡ mình. Hãy nhờ Admin.".to_string()));
    }
    let row: Option<(String, Option<Uuid>, bool, String)> = sqlx::query_as("SELECT username, department_id, is_department_head, role FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE").bind(user_id).fetch_optional(&mut *tx).await?;
    let Some((username, current, is_head, target_role)) = row else { return Err(UserError::Invalid("Không tìm thấy tài khoản.".to_string())) };
    if target_role == "ADMIN" {
        return Err(UserError::Invalid("Trưởng bộ phận không gỡ được Admin. Chỉ Admin đổi được.".to_string()));
    }
    if current != Some(dept) {
        return Err(UserError::Invalid("Người này không thuộc bộ phận của bạn.".to_string()));
    }
    if is_head {
        return Err(UserError::Invalid("Không gỡ được trưởng bộ phận. Chỉ Admin đổi được.".to_string()));
    }
    sqlx::query("UPDATE users SET department_id = NULL, is_department_head = FALSE WHERE id = $1").bind(user_id).execute(&mut *tx).await?;
    log(&mut tx, head, "user", user_id, "UPDATE", &format!("Trưởng bộ phận gỡ {username} khỏi bộ phận {dept_name}"), json!({ "username": username, "department_id": dept.to_string() }), json!({ "username": username, "department_id": null })).await?;
    tx.commit().await?;
    crate::server::auth::session::clear_cache();
    Ok(format!("Đã gỡ {username} khỏi bộ phận {dept_name}"))
}

/// Bộ phận của một người; thành viên chỉ có khi người đó là trưởng bộ phận.
pub async fn mine(pool: &PgPool, user_id: Uuid) -> Result<Option<OwnDepartment>, sqlx::Error> {
    let row: Option<(Uuid, String, String, bool, bool)> = sqlx::query_as(
        "SELECT d.id, d.name, d.color, d.is_active, u.is_department_head FROM users u JOIN departments d ON d.id = u.department_id WHERE u.id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let Some((id, name, color, is_active, is_head)) = row else { return Ok(None) };
    let members = if is_head {
        let rows: Vec<(Uuid, String, String, String, bool, bool)> = sqlx::query_as(
            "SELECT id, username, full_name, role, is_active, is_department_head FROM users WHERE department_id = $1 AND deleted_at IS NULL \
             ORDER BY is_department_head DESC, full_name",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        rows.into_iter()
            .map(|(id, username, full_name, role, is_active, is_head)| MemberItem { id: id.to_string(), username, full_name, role: role_label(&role).to_string(), is_active, is_head })
            .collect()
    } else {
        Vec::new()
    };
    Ok(Some(OwnDepartment { id: id.to_string(), name, color, is_active, is_head, members }))
}

/// Người chưa có bộ phận và đang hoạt động: chỉ trưởng bộ phận được xem (không phải trưởng thì trả danh sách rỗng).
pub async fn candidates(pool: &PgPool, user_id: Uuid) -> Result<Vec<CandidateItem>, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    if head_of(&mut conn, user_id).await?.is_none() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Uuid, String, String, String)> =
        sqlx::query_as("SELECT id, username, full_name, role FROM users WHERE department_id IS NULL AND is_active AND role <> 'ADMIN' AND id <> $1 ORDER BY full_name")
            .bind(user_id)
            .fetch_all(&mut *conn)
            .await?;
    Ok(rows.into_iter().map(|(id, username, full_name, role)| CandidateItem { id: id.to_string(), username, full_name, role: role_label(&role).to_string() }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, code: &str, color: &str) -> DeptInput {
        DeptInput { name: name.into(), code: code.into(), description: String::new(), color: color.into() }
    }

    #[test]
    fn validates_department_input() {
        let ok = validate(&input("  Kỹ   thuật ", "kt", "#38BDF8")).unwrap();
        assert_eq!((ok.name.as_str(), ok.code.as_str(), ok.color.as_str()), ("Kỹ thuật", "KT", "#38bdf8"));
        assert!(validate(&input("", "KT", "#38bdf8")).is_err());
        assert!(validate(&input("A", "", "#38bdf8")).is_err());
        assert!(validate(&input("A", "KỸ", "#38bdf8")).is_err());
        assert!(validate(&input("A", "K T", "#38bdf8")).is_err());
        assert!(validate(&input("A", "ABCDEFGHIJKLM", "#38bdf8")).is_err());
        assert!(validate(&input("A", "KT", "red")).is_err());
        assert!(validate(&input("A", "KT", "#12345")).is_err());
        assert!(validate(&DeptInput { description: "x".repeat(201), ..input("A", "KT", "#38bdf8") }).is_err());
    }
}
