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
    Ok(crate::server::apps::allowed_feature_keys(&snap, me.role.as_str()))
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
    use crate::apps::APPS;
    use crate::server::apps::{decide, settings, Access};
    use crate::server::db;

    let me = require_user().await?;
    let map = settings(db::pool()).await.map_err(db_error)?;
    Ok(APPS
        .iter()
        .filter(|a| map.get(a.key).is_some_and(|s| decide(s, Some(me.role.as_str())) == Access::Allowed))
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
pub async fn set_app_roles(key: String, roles: Vec<String>) -> Result<MutationResult, ServerFnError> {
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
pub async fn set_feature_roles(key: String, roles: Vec<String>) -> Result<MutationResult, ServerFnError> {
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
