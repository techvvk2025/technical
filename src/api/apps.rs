//! Hub ứng dụng: danh sách app người dùng được vào (launcher, menu) và phần quản trị bật/tắt (ADMIN).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// Một app hiện trên launcher / menu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppCard {
    pub key: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub href: String,
    /// `false` = app đang tắt; chỉ quản trị viên nhận được thẻ này (để xem và dùng, các vai trò khác không thấy).
    pub enabled: bool,
}

/// Một app trong màn quản trị (kể cả app đang tắt).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppAdminItem {
    pub key: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub enabled: bool,
    pub allowed_roles: Vec<String>,
    pub features: Vec<FeatureAdminItem>,
}

/// Một tính năng trong một app, trong màn quản trị.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FeatureAdminItem {
    pub key: String,
    pub name: String,
    pub description: String,
    /// Vai trò thấp nhất mà code cho phép; giao diện chỉ cho chọn các vai trò từ mức này trở lên.
    pub min_role: String,
    pub enabled: bool,
    pub allowed_roles: Vec<String>,
    /// `None` = mọi bộ phận được dùng; `Some(danh sách id)` = chỉ các bộ phận này (người chưa có bộ phận bị chặn).
    pub departments: Option<Vec<String>>,
}

/// Một ngoại lệ theo người ("luôn hiện" / "luôn ẩn").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverrideItem {
    pub feature_key: String,
    pub user_id: String,
    pub username: String,
    pub full_name: String,
    /// "SHOW" hoặc "HIDE".
    pub mode: String,
    pub reason: String,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

/// Các TÍNH NĂNG người dùng hiện tại được dùng (app đang bật và đúng vai trò, tính năng đang bật và đúng vai trò).
/// Giao diện dùng để ẩn mục menu, nút và khối trang chủ của tính năng bị tắt. Quyền thật vẫn do server chặn từng hàm.
/// Chỉ đọc bộ nhớ đệm cài đặt nên không tốn truy vấn database.
#[server]
pub async fn my_features() -> Result<Vec<String>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::apps::snapshot;
    use crate::server::db;

    let me = require_user().await?;
    let snap = snapshot(db::pool()).await.map_err(db_error)?;
    Ok(crate::server::apps::allowed_feature_keys(&snap, &crate::server::apps::Who::of(&me)))
}

/// Hoạt động gần đây cho trang chủ: mọi tài khoản đã đăng nhập đều xem được (theo yêu cầu của chủ hệ thống).
#[server]
pub async fn home_recent_activity() -> Result<Vec<crate::api::dashboard::RecentItem>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    crate::server::history::recent_activity(db::pool()).await.map_err(db_error)
}

/// Các app mà người dùng hiện tại được vào (đang bật và đúng vai trò), theo thứ tự trong danh mục.
#[server]
pub async fn my_apps() -> Result<Vec<AppCard>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::apps::{APPS, UNMANAGED_APPS};
    use crate::server::apps::{app_visible, snapshot, Who};
    use crate::server::db;

    let me = require_user().await?;
    let snap = snapshot(db::pool()).await.map_err(db_error)?;
    let map = &snap.apps;
    let who = Who::of(&me);
    Ok(APPS
        .iter()
        // Quét mail không phải một ứng dụng: chỉ Admin dùng, ở Nguồn dữ liệu
        .filter(|a| !UNMANAGED_APPS.contains(&a.key) && app_visible(&snap, a.key, &who))
        .map(|a| AppCard {
            key: a.key.into(),
            name: a.name.into(),
            description: a.description.into(),
            icon: a.icon.into(),
            href: a.href.into(),
            enabled: map.get(a.key).is_some_and(|s| s.enabled),
        })
        .collect())
}

#[server]
pub async fn list_apps_admin() -> Result<Vec<AppAdminItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::apps::{features_of, APPS};
    use crate::server::apps::snapshot;
    use crate::server::db;

    require_admin().await?;
    let snap = snapshot(db::pool()).await.map_err(db_error)?;
    Ok(APPS
        .iter()
        .filter_map(|a| {
            let s = snap.apps.get(a.key)?;
            let features = features_of(a.key)
                .filter_map(|f| {
                    let fs = snap.features.get(f.key)?;
                    Some(FeatureAdminItem {
                        key: f.key.into(),
                        name: f.name.into(),
                        description: f.description.into(),
                        min_role: f.min_role.into(),
                        enabled: fs.enabled,
                        allowed_roles: fs.allowed_roles.clone(),
                        departments: snap.departments.get(f.key).map(|ids| ids.iter().map(|i| i.to_string()).collect()),
                    })
                })
                .collect();
            Some(AppAdminItem {
                key: a.key.into(),
                name: a.name.into(),
                description: a.description.into(),
                icon: a.icon.into(),
                enabled: s.enabled,
                allowed_roles: s.allowed_roles.clone(),
                features,
            })
        })
        .collect())
}

#[server]
pub async fn set_app_enabled(key: String, enabled: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::{self, AppError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match apps::set_enabled(db::pool(), me.id, key.trim(), enabled).await {
        Ok(name) => Ok(MutationResult {
            ok: true,
            message: if enabled { format!("Đã bật {name}") } else { format!("Đã tắt {name}") },
            code: String::new(),
        }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
// One line on purpose (tests/app_isolation.rs scans lines starting with `#[server`); `#[server(default)]` because serde_qs omits empty lists from the form (TASK-255).
pub async fn set_app_roles(key: String, #[server(default)] roles: Vec<String>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::{self, AppError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match apps::set_roles(db::pool(), me.id, key.trim(), &roles).await {
        Ok(name) => Ok(MutationResult { ok: true, message: format!("Đã lưu quyền của {name}"), code: String::new() }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn set_feature_enabled(key: String, enabled: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::{self, AppError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match apps::set_feature_enabled(db::pool(), me.id, key.trim(), enabled).await {
        Ok(name) => Ok(MutationResult {
            ok: true,
            message: if enabled { format!("Đã bật {name}") } else { format!("Đã tắt {name}") },
            code: String::new(),
        }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
// One line on purpose (tests/app_isolation.rs scans lines starting with `#[server`); `#[server(default)]` because serde_qs omits empty lists from the form (TASK-255).
pub async fn set_feature_roles(key: String, #[server(default)] roles: Vec<String>) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::{self, AppError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match apps::set_feature_roles(db::pool(), me.id, key.trim(), &roles).await {
        Ok(name) => Ok(MutationResult { ok: true, message: format!("Đã lưu quyền của {name}"), code: String::new() }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Đặt bộ phận được dùng một tính năng. `all = true` = mọi bộ phận (bỏ giới hạn); ngược lại chỉ các bộ phận trong danh sách.
#[server]
// One line on purpose (tests/app_isolation.rs scans lines starting with `#[server`); `#[server(default)]` because serde_qs omits empty lists from the form (TASK-255).
pub async fn set_feature_departments(key: String, #[server(default)] department_ids: Vec<String>, all: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::AppError;
    use crate::server::{db, feature_scope};
    use sqlx::types::Uuid;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let list = if all {
        None
    } else {
        let mut ids = Vec::new();
        for raw in &department_ids {
            match Uuid::parse_str(raw.trim()) {
                Ok(id) => ids.push(id),
                Err(_) => return Ok(MutationResult::failure("Mã bộ phận không hợp lệ")),
            }
        }
        Some(ids)
    };
    match feature_scope::set_feature_departments(db::pool(), me.id, key.trim(), list).await {
        Ok(name) => Ok(MutationResult { ok: true, message: format!("Đã lưu bộ phận được dùng {name}"), code: String::new() }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Đặt hoặc gỡ ngoại lệ theo người. `mode`: "SHOW" luôn hiện, "HIDE" luôn ẩn, "" gỡ ngoại lệ.
#[server]
pub async fn set_feature_override(key: String, user_id: String, mode: String, reason: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::apps::AppError;
    use crate::server::{db, feature_scope};
    use sqlx::types::Uuid;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let Ok(uid) = Uuid::parse_str(user_id.trim()) else {
        return Ok(MutationResult::failure("Tài khoản không hợp lệ"));
    };
    let mode = match mode.trim() {
        "" => None,
        m => Some(m.to_string()),
    };
    match feature_scope::set_override(db::pool(), me.id, key.trim(), uid, mode.as_deref(), &reason).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(AppError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn list_feature_overrides() -> Result<Vec<OverrideItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, feature_scope};

    require_admin().await?;
    let rows = feature_scope::list_overrides(db::pool()).await.map_err(db_error)?;
    Ok(rows
        .into_iter()
        .map(|r| OverrideItem {
            feature_key: r.feature_key,
            user_id: r.user_id.to_string(),
            username: r.username,
            full_name: r.full_name,
            mode: r.mode,
            reason: r.reason,
        })
        .collect())
}

/// "Xem thử như…": các tính năng mà người này được dùng theo đúng luật thật. Chỉ liệt kê, không đăng nhập thay ai.
#[server]
pub async fn preview_features_of(user_id: String) -> Result<Vec<String>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, feature_scope};
    use sqlx::types::Uuid;

    require_admin().await?;
    let uid = Uuid::parse_str(user_id.trim()).map_err(|_| ServerFnError::new("Tài khoản không hợp lệ"))?;
    feature_scope::features_of_user(db::pool(), uid)
        .await
        .map_err(db_error)?
        .ok_or_else(|| ServerFnError::new("Không tìm thấy tài khoản"))
}

#[cfg(all(test, feature = "ssr"))]
mod wire_tests {
    use super::*;
    use serde::{de::DeserializeOwned, Serialize};

    // Server functions send their arguments as a form (serde_qs): an empty list is not sent at all,
    // so every list argument needs #[server(default)] (bug: "Tất cả bộ phận" -> HTTP 500, TASK-255).
    fn roundtrip<T: Serialize + DeserializeOwned>(v: &T) -> T {
        let wire = serde_qs::to_string(v).unwrap();
        serde_qs::Config::new(5, false).deserialize_str(&wire).unwrap_or_else(|e| panic!("{wire:?}: {e}"))
    }

    #[test]
    fn feature_departments_survive_the_form_encoding() {
        let back = roundtrip(&SetFeatureDepartments { key: "x".into(), department_ids: vec![], all: true });
        assert!(back.department_ids.is_empty() && back.all && back.key == "x");
        let ids = vec!["a".to_string(), "b".to_string()];
        let back = roundtrip(&SetFeatureDepartments { key: "x".into(), department_ids: ids.clone(), all: false });
        assert_eq!(back.department_ids, ids);
        assert!(!back.all);
    }

    #[test]
    fn app_roles_survive_the_form_encoding() {
        let back = roundtrip(&SetAppRoles { key: "x".into(), roles: vec![] });
        assert!(back.roles.is_empty() && back.key == "x");
        let back = roundtrip(&SetAppRoles { key: "x".into(), roles: vec!["EDITOR".into()] });
        assert_eq!(back.roles, vec!["EDITOR".to_string()]);
    }

    #[test]
    fn feature_roles_survive_the_form_encoding() {
        let back = roundtrip(&SetFeatureRoles { key: "x".into(), roles: vec![] });
        assert!(back.roles.is_empty() && back.key == "x");
        let back = roundtrip(&SetFeatureRoles { key: "x".into(), roles: vec!["EDITOR".into(), "VIEWER".into()] });
        assert_eq!(back.roles, vec!["EDITOR".to_string(), "VIEWER".to_string()]);
    }
}
