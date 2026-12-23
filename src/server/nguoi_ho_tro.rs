//! Bộ phận kỹ thuật và người hỗ trợ: Bảo trì thiết bị (ô "Người hỗ trợ") và Sửa chữa cùng dùng.

use sqlx::PgPool;

/// Bộ phận kỹ thuật đang chọn (None = chưa chọn: mọi Người quản trị là kỹ thuật như trước).
pub async fn tech_department(pool: &PgPool) -> Result<Option<sqlx::types::Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT technical_department_id FROM facility_repair_settings WHERE id").fetch_one(pool).await
}

/// Bộ phận Admin chọn riêng cho ô "Người hỗ trợ" của form Bảo trì thiết bị (None = theo Bộ phận kỹ thuật).
pub async fn support_department(pool: &PgPool) -> Result<Option<sqlx::types::Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT support_department_id FROM facility_repair_settings WHERE id").fetch_one(pool).await
}

/// Bộ phận mặc định của ô "Người hỗ trợ": Bộ phận kỹ thuật đã chọn; chưa chọn thì bộ phận đang dùng duy nhất có tên chứa "kỹ thuật".
pub async fn default_support_department(pool: &PgPool) -> Result<Option<(sqlx::types::Uuid, String)>, sqlx::Error> {
    let tech = tech_department(pool).await?;
    let all: Vec<(sqlx::types::Uuid, String)> = sqlx::query_as("SELECT id, name FROM departments WHERE is_active OR id = $1").bind(tech).fetch_all(pool).await?;
    if tech.is_some() {
        return Ok(all.into_iter().find(|(id, _)| Some(*id) == tech));
    }
    let mut hit = all.into_iter().filter(|(_, n)| crate::components::ui::text_fold::fold(n).contains("ky thuat"));
    Ok(match (hit.next(), hit.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    })
}

/// Tên những người đang dùng tài khoản thuộc bộ phận hỗ trợ. `None` = chưa có bộ phận nào để lấy.
pub async fn support_people(pool: &PgPool) -> Result<Option<Vec<String>>, sqlx::Error> {
    let dept = match support_department(pool).await? {
        Some(d) => Some(d),
        None => default_support_department(pool).await?.map(|(id, _)| id),
    };
    let Some(dept) = dept else { return Ok(None) };
    sqlx::query_scalar("SELECT DISTINCT full_name FROM users WHERE department_id = $1 AND is_active AND deleted_at IS NULL ORDER BY full_name").bind(dept).fetch_all(pool).await.map(Some)
}
