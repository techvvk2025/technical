//! Section D: names of the data groups (renamed ones live in `data_groups`) and their size. The list of groups and
//! their tables is `GROUPS` in src/api/databases.rs.

use std::collections::HashMap;

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::databases::{group, GROUPS, GROUP_NAME_MAX, SYSTEM_GROUP};

const SYSTEM_ERROR: &str = "Lỗi hệ thống, vui lòng thử lại.";

fn db_err(e: sqlx::Error) -> String {
    tracing::error!("lỗi cơ sở dữ liệu (data_groups): {e}");
    SYSTEM_ERROR.to_string()
}

/// Names the user gave (code → name). Groups not in the map use their default name.
pub async fn names(pool: &PgPool) -> Result<HashMap<String, String>, String> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT code, name FROM data_groups").fetch_all(pool).await.map_err(db_err)?;
    Ok(rows.into_iter().collect())
}

/// Name shown now for `code`.
pub fn shown_name(code: &str, names: &HashMap<String, String>) -> String {
    names.get(code).cloned().or_else(|| group(code).map(|g| g.default_name.to_string())).unwrap_or_default()
}

/// Size in bytes of each table (table, indexes, TOAST) on the main database. A table that does not exist counts 0.
pub async fn table_sizes(pool: &PgPool) -> Result<HashMap<String, i64>, String> {
    let tables: Vec<String> = GROUPS.iter().flat_map(|g| g.tables.iter().map(|t| t.to_string())).collect();
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT t, COALESCE(pg_total_relation_size(to_regclass('public.' || quote_ident(t))), 0)::bigint FROM unnest($1::text[]) AS t",
    )
    .bind(&tables)
    .fetch_all(pool)
    .await
    .map_err(db_err)?;
    Ok(rows.into_iter().collect())
}

/// Checks a new name for `code` against the rules and the other groups' names. Ok = trimmed name.
pub fn check_name(code: &str, name: &str, names: &HashMap<String, String>) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Tên nhóm không được để trống.".to_string());
    }
    if n.chars().count() > GROUP_NAME_MAX {
        return Err(format!("Tên nhóm tối đa {GROUP_NAME_MAX} ký tự."));
    }
    let lower = n.to_lowercase();
    if let Some(other) = GROUPS.iter().filter(|g| g.code != code).find(|g| shown_name(g.code, names).to_lowercase() == lower) {
        return Err(format!("Tên này đang dùng cho nhóm \"{}\" (mã {}). Chọn tên khác.", shown_name(other.code, names), other.code));
    }
    Ok(n.to_string())
}

/// Rename a group; the default name = back to the default (row removed). Written to the change log.
pub async fn rename(pool: &PgPool, actor: Option<Uuid>, code: &str, name: &str) -> Result<String, String> {
    let Some(def) = group(code) else {
        return Err("Không có nhóm dữ liệu này.".to_string());
    };
    if def.code == SYSTEM_GROUP {
        return Err("Nhóm Hệ thống không đổi tên được.".to_string());
    }
    let mut tx = pool.begin().await.map_err(db_err)?;
    // one rename at a time: names of the other groups must not change under us
    sqlx::query("LOCK TABLE data_groups IN SHARE ROW EXCLUSIVE MODE").execute(&mut *tx).await.map_err(db_err)?;
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT code, name FROM data_groups").fetch_all(&mut *tx).await.map_err(db_err)?;
    let current: HashMap<String, String> = rows.into_iter().collect();
    let new = check_name(code, name, &current)?;
    let old = shown_name(code, &current);
    if old == new {
        return Ok("Tên không đổi.".to_string());
    }
    if new == def.default_name {
        sqlx::query("DELETE FROM data_groups WHERE code = $1").bind(code).execute(&mut *tx).await.map_err(db_err)?;
    } else {
        sqlx::query(
            "INSERT INTO data_groups (code, name, updated_by) VALUES ($1, $2, $3) \
             ON CONFLICT (code) DO UPDATE SET name = EXCLUDED.name, updated_at = now(), updated_by = EXCLUDED.updated_by",
        )
        .bind(code)
        .bind(&new)
        .bind(actor)
        .execute(&mut *tx)
        .await
        .map_err(db_err)?;
    }
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'data_group', NULL, 'UPDATE', $2, $3, $4)",
    )
    .bind(actor)
    .bind(format!("Đổi tên nhóm dữ liệu \"{old}\" (mã {code}) thành \"{new}\""))
    .bind(serde_json::json!({ "code": code, "name": old }))
    .bind(serde_json::json!({ "code": code, "name": new }))
    .execute(&mut *tx)
    .await
    .map_err(db_err)?;
    tx.commit().await.map_err(db_err)?;
    Ok(if new == def.default_name { format!("Đã về tên gốc \"{new}\".") } else { format!("Đã đổi tên nhóm thành \"{new}\".") })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Every table created by a migration (and not dropped later) is in exactly one group: a new table must be put in
    /// `GROUPS` (src/api/databases.rs), or it would be left behind when its group moves to another database.
    /// Tables made by `migrations_nhom/<group>/` count too, and must belong to that same group.
    #[test]
    fn every_table_has_a_group() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let mut files: Vec<_> = std::fs::read_dir(root.join("migrations")).unwrap().map(|e| e.unwrap().path()).collect();
        files.sort();
        let mut group_files = Vec::new();
        for dir in std::fs::read_dir(root.join("migrations_nhom")).unwrap().map(|e| e.unwrap().path()) {
            let code = dir.file_name().unwrap().to_string_lossy().to_string();
            let mut fs: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).collect();
            fs.sort();
            group_files.extend(fs.into_iter().map(|f| (code.clone(), f)));
        }
        for (code, f) in &group_files {
            let sql = std::fs::read_to_string(f).unwrap().to_lowercase();
            for line in sql.lines().map(str::trim).filter(|l| !l.starts_with("--")) {
                if let Some(rest) = line.strip_prefix("create table if not exists ").or_else(|| line.strip_prefix("create table ")) {
                    let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                    let def = GROUPS.iter().find(|g| g.code == code.as_str()).expect("thư mục migrations_nhom không ứng với nhóm nào");
                    assert!(def.tables.contains(&name.as_str()), "bảng {name} (migrations_nhom/{code}) phải thuộc nhóm {code} trong GROUPS");
                }
            }
        }
        files.extend(group_files.into_iter().map(|(_, f)| f));
        let mut tables = BTreeSet::new();
        for f in files {
            let sql = std::fs::read_to_string(&f).unwrap().to_lowercase();
            for line in sql.lines().map(str::trim).filter(|l| !l.starts_with("--")) {
                for (kw, add) in [("create table if not exists ", true), ("create table ", true), ("drop table if exists ", false), ("drop table ", false)] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                        if !name.is_empty() {
                            if add { tables.insert(name) } else { tables.remove(&name) };
                        }
                        break;
                    }
                }
            }
        }
        let mut seen = BTreeSet::new();
        for g in GROUPS {
            for t in g.tables {
                assert!(seen.insert(t.to_string()), "bảng {t} nằm trong hai nhóm");
            }
        }
        seen.remove("_sqlx_migrations");
        let missing: Vec<_> = tables.difference(&seen).collect();
        let extra: Vec<_> = seen.difference(&tables).collect();
        assert!(missing.is_empty(), "bảng chưa thuộc nhóm nào (thêm vào GROUPS): {missing:?}");
        assert!(extra.is_empty(), "GROUPS có bảng không còn tồn tại: {extra:?}");
    }

    #[test]
    fn codes_are_unique_and_names_checked() {
        let codes: BTreeSet<_> = GROUPS.iter().map(|g| g.code).collect();
        assert_eq!(codes.len(), GROUPS.len());
        let mut names = HashMap::new();
        assert_eq!(check_name("tiec", "  Tiệc cưới ", &names).unwrap(), "Tiệc cưới");
        assert!(check_name("tiec", " ", &names).is_err());
        assert!(check_name("tiec", &"a".repeat(61), &names).is_err());
        // same as another group's default name (any case)
        assert!(check_name("tiec", "hồ sơ", &names).unwrap_err().contains("ho_so"));
        // its own name is fine
        assert!(check_name("tiec", "TIỆC", &names).is_ok());
        names.insert("ho_so".to_string(), "Tài liệu".to_string());
        assert!(check_name("tiec", "Hồ sơ", &names).is_ok());
        assert!(check_name("tiec", "tài liệu", &names).is_err());
        assert_eq!(shown_name("ho_so", &names), "Tài liệu");
        assert_eq!(shown_name("tiec", &names), "Tiệc");
    }
}
