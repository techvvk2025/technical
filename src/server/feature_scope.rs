//! Giới hạn tính năng theo bộ phận và ngoại lệ theo người (Cài đặt → Ứng dụng). Luật xét quyền nằm ở
//! `server::apps::evaluate`; file này chỉ đọc/ghi dữ liệu và ghi nhật ký thay đổi.

use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::apps::{self, FeatureDef, ROLES};
use crate::server::apps::{evaluate, invalidate, snapshot, AppError, Verdict, Who};

fn find_feature(key: &str) -> Result<&'static FeatureDef, AppError> {
    apps::find_feature(key).ok_or_else(|| AppError::Invalid("Không có tính năng này".into()))
}

fn label(def: &FeatureDef) -> String {
    let app = apps::find(def.app()).map(|a| a.name).unwrap_or(def.app());
    format!("{app} › {}", def.name)
}

fn rank(role: &str) -> usize {
    ROLES.iter().position(|r| *r == role).unwrap_or(ROLES.len())
}

/// Ngoại lệ "Luôn hiện" đặt được cho vai trò `role` ở tính năng `def` không: vai trò phải đạt mức tối thiểu trong code,
/// trừ các tính năng trong `EXCEPTION_ABOVE_ROLE` (chỉ khi `min_role = EDITOR`; read.md L019, L027).
fn show_allowed(role: &str, def: &FeatureDef) -> bool {
    rank(role) <= rank(def.min_role)
        || (crate::server::apps::EXCEPTION_ABOVE_ROLE.contains(&def.key) && def.min_role == "EDITOR")
}

async fn log(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    summary: String,
    before: serde_json::Value,
    after: serde_json::Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', $2, $3, $4)",
    )
    .bind(actor)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Đặt các bộ phận được dùng một tính năng. `None` hoặc đủ mọi bộ phận hiện có = không giới hạn (bộ phận tạo sau cũng được dùng).
/// Admin luôn được dùng. Trả về tên tính năng.
pub async fn set_feature_departments(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    departments: Option<Vec<Uuid>>,
) -> Result<&'static str, AppError> {
    let def = find_feature(key)?;
    let mut tx = pool.begin().await?;
    let all: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM departments ORDER BY id").fetch_all(&mut *tx).await?;
    let wanted: Option<Vec<Uuid>> = match departments {
        None => None,
        Some(mut list) => {
            list.sort();
            list.dedup();
            if let Some(bad) = list.iter().find(|d| !all.contains(d)) {
                return Err(AppError::Invalid(format!("Không có bộ phận {bad}")));
            }
            if !all.is_empty() && list == all {
                None
            } else {
                Some(list)
            }
        }
    };
    // đảm bảo có dòng cài đặt (tính năng mới chưa có dòng nào)
    let roles: Vec<String> = def.default_roles().iter().map(|r| r.to_string()).collect();
    sqlx::query("INSERT INTO feature_settings (feature_key, allowed_roles) VALUES ($1, $2) ON CONFLICT (feature_key) DO NOTHING")
        .bind(def.key)
        .bind(&roles)
        .execute(&mut *tx)
        .await?;
    let before: Option<Vec<Uuid>> =
        sqlx::query_scalar("SELECT allowed_departments FROM feature_settings WHERE feature_key = $1 FOR UPDATE")
            .bind(def.key)
            .fetch_one(&mut *tx)
            .await?;
    if before != wanted {
        sqlx::query("UPDATE feature_settings SET allowed_departments = $2, updated_by = $3, updated_at = now() WHERE feature_key = $1")
            .bind(def.key)
            .bind(&wanted)
            .bind(actor)
            .execute(&mut *tx)
            .await?;
        let names = |ids: &Option<Vec<Uuid>>| ids.as_ref().map(|v| v.iter().map(|i| i.to_string()).collect::<Vec<_>>());
        let shown = match &wanted {
            None => "mọi bộ phận".to_string(),
            Some(v) if v.is_empty() => "không bộ phận nào".to_string(),
            Some(v) => format!("{} bộ phận", v.len()),
        };
        log(
            &mut tx,
            actor,
            format!("Đổi bộ phận được dùng tính năng {}: {shown}", label(def)),
            json!({ "feature": def.key, "allowed_departments": names(&before) }),
            json!({ "feature": def.key, "allowed_departments": names(&wanted) }),
        )
        .await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Đặt hoặc gỡ ngoại lệ theo người. `mode`: Some("SHOW") luôn hiện, Some("HIDE") luôn ẩn, None gỡ ngoại lệ.
/// Không đặt ngoại lệ cho Admin (Admin luôn thấy tất cả). "Luôn hiện" không cho vượt quyền tối thiểu trong code.
pub async fn set_override(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    user_id: Uuid,
    mode: Option<&str>,
    reason: &str,
) -> Result<String, AppError> {
    let def = find_feature(key)?;
    let reason = reason.trim();
    let mut tx = pool.begin().await?;
    let user: Option<(String, String)> = sqlx::query_as("SELECT username, role FROM users WHERE id = $1 AND deleted_at IS NULL FOR UPDATE").bind(user_id).fetch_optional(&mut *tx).await?;
    let Some((username, role)) = user else { return Err(AppError::Invalid("Không tìm thấy tài khoản.".into())) };
    let old: Option<(String, String)> =
        sqlx::query_as("SELECT mode, reason FROM feature_user_overrides WHERE feature_key = $1 AND user_id = $2 FOR UPDATE")
            .bind(def.key)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?;
    let msg = match mode {
        None => {
            sqlx::query("DELETE FROM feature_user_overrides WHERE feature_key = $1 AND user_id = $2").bind(def.key).bind(user_id).execute(&mut *tx).await?;
            if old.is_some() {
                log(&mut tx, actor, format!("Gỡ ngoại lệ của {username} ở {}", label(def)), json!({ "user": username, "mode": old.as_ref().map(|o| o.0.clone()) }), json!({ "user": username, "mode": null })).await?;
            }
            format!("Đã gỡ ngoại lệ của {username}")
        }
        Some(m) => {
            if m != "SHOW" && m != "HIDE" {
                return Err(AppError::Invalid("Kiểu ngoại lệ không hợp lệ.".into()));
            }
            if role == "ADMIN" {
                return Err(AppError::Invalid("Admin luôn thấy mọi chức năng, không đặt ngoại lệ cho Admin.".into()));
            }
            if reason.is_empty() || reason.chars().count() > 200 {
                return Err(AppError::Invalid("Ghi lý do ngoại lệ (1 đến 200 ký tự).".into()));
            }
            if m == "SHOW" && !show_allowed(&role, def) {
                return Err(AppError::Invalid(format!(
                    "Chức năng này trong code chỉ dành cho vai trò từ {} trở lên; ngoại lệ không mở rộng hơn mức đó. Hãy nâng vai trò của {username} trước.",
                    crate::api::settings::role_label(def.min_role)
                )));
            }
            sqlx::query(
                "INSERT INTO feature_user_overrides (feature_key, user_id, mode, reason, updated_by, updated_at) \
                 VALUES ($1, $2, $3, $4, $5, now()) \
                 ON CONFLICT (feature_key, user_id) DO UPDATE SET mode = EXCLUDED.mode, reason = EXCLUDED.reason, \
                     updated_by = EXCLUDED.updated_by, updated_at = now()",
            )
            .bind(def.key)
            .bind(user_id)
            .bind(m)
            .bind(reason)
            .bind(actor)
            .execute(&mut *tx)
            .await?;
            let verb = if m == "SHOW" { "luôn hiện" } else { "luôn ẩn" };
            log(
                &mut tx,
                actor,
                format!("Ngoại lệ {verb} cho {username} ở {}: {reason}", label(def)),
                json!({ "user": username, "mode": old.as_ref().map(|o| o.0.clone()) }),
                json!({ "user": username, "mode": m, "reason": reason }),
            )
            .await?;
            format!("Đã lưu ngoại lệ ({verb}) cho {username}")
        }
    };
    tx.commit().await?;
    invalidate();
    Ok(msg)
}

#[derive(Debug, Clone)]
pub struct OverrideRow {
    pub feature_key: String,
    pub user_id: Uuid,
    pub username: String,
    pub full_name: String,
    pub mode: String,
    pub reason: String,
}

pub async fn list_overrides(pool: &PgPool) -> Result<Vec<OverrideRow>, sqlx::Error> {
    let rows: Vec<(String, Uuid, String, String, String, String)> = sqlx::query_as(
        "SELECT o.feature_key, o.user_id, u.username, u.full_name, o.mode, o.reason \
         FROM feature_user_overrides o JOIN users u ON u.id = o.user_id \
         ORDER BY o.feature_key, u.username",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(feature_key, user_id, username, full_name, mode, reason)| OverrideRow { feature_key, user_id, username, full_name, mode, reason }).collect())
}

/// Các tính năng một người được dùng theo đúng luật thật (cùng hàm `evaluate` với lớp chặn). Dùng cho "Xem thử như…":
/// chỉ liệt kê, không đăng nhập thay ai.
pub async fn features_of_user(pool: &PgPool, user_id: Uuid) -> Result<Option<Vec<String>>, sqlx::Error> {
    let row: Option<(String, Option<Uuid>)> = sqlx::query_as("SELECT role, department_id FROM users WHERE id = $1 AND deleted_at IS NULL").bind(user_id).fetch_optional(pool).await?;
    let Some((role, department)) = row else { return Ok(None) };
    let snap = snapshot(pool).await?;
    let who = Who { id: user_id, role: &role, department };
    Ok(Some(
        apps::FEATURES
            .iter()
            .filter(|f| evaluate(&snap, f.app(), Some(f), Some(&who)) == Verdict::Allowed)
            .map(|f| f.key.to_string())
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_above_role_only_for_listed_features() {
        let add = apps::find_feature("maintenance.history_add").unwrap();
        let delete = apps::find_feature("maintenance.history_delete").unwrap();
        assert!(show_allowed("VIEWER", add), "Thêm lần bảo trì: Người theo dõi đặt được Luôn hiện (L027)");
        assert!(show_allowed("EDITOR", add));
        assert!(!show_allowed("VIEWER", delete), "Xóa lần bảo trì vẫn chặn");
        assert!(show_allowed("EDITOR", delete));
        let admin_only = apps::FEATURES.iter().find(|f| f.min_role == "ADMIN").unwrap();
        assert!(!show_allowed("EDITOR", admin_only) && !show_allowed("VIEWER", admin_only), "không vượt mức Admin");
    }
}
