//! Hub ứng dụng, phía server: đọc/ghi `app_settings`, quyết định ai được vào app nào, và lớp chặn
//! (middleware) cho trang + hàm server của app đang tắt.
//!
//! Tính độc lập: mỗi app có đúng một dòng cài đặt và một nhóm đường dẫn riêng. Tắt app A chỉ đổi dòng của A,
//! và lớp chặn chỉ xét đường dẫn thuộc A, nên B, C... không bị chạm tới. Phần lõi (đăng nhập, hub, Cài đặt) không có
//! trong danh mục nên không bao giờ bị chặn.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::apps::{self, APPS, ROLES};
use crate::server::auth::{http, session};
use crate::server::db;

/// Cache ngắn để mỗi yêu cầu không phải hỏi database. Đổi cài đặt sẽ xóa cache ngay trên tiến trình này.
const CACHE_TTL: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub enabled: bool,
    pub allowed_roles: Vec<String>,
}

impl Setting {
    fn default_for(def: &apps::AppDef) -> Self {
        Setting { enabled: true, allowed_roles: def.default_roles.iter().map(|r| r.to_string()).collect() }
    }

    /// Mọi vai trò đều được dùng (khi đó khỏi cần tra phiên đăng nhập để biết vai trò).
    fn open_to_all(&self) -> bool {
        ROLES.iter().all(|r| self.allowed_roles.iter().any(|a| a == r))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Access {
    Allowed,
    /// App đang tắt: không ai vào được, kể cả quản trị viên (muốn dùng phải bật lại trong Cài đặt).
    Disabled,
    /// App đang bật nhưng vai trò này không được dùng.
    Forbidden,
}

/// Quyết định truy cập. `role = None` (chưa biết người dùng) chỉ bị chặn khi app tắt; việc bắt đăng nhập
/// do lớp đăng nhập và các hàm `require_*` lo.
pub fn decide(setting: &Setting, role: Option<&str>) -> Access {
    if !setting.enabled {
        return Access::Disabled;
    }
    match role {
        None | Some("ADMIN") => Access::Allowed,
        Some(r) if setting.allowed_roles.iter().any(|a| a == r) => Access::Allowed,
        Some(_) => Access::Forbidden,
    }
}

type SettingsMap = HashMap<String, Setting>;

static CACHE: RwLock<Option<(Instant, SettingsMap)>> = RwLock::new(None);

fn invalidate() {
    if let Ok(mut c) = CACHE.write() {
        *c = None;
    }
}

/// Cài đặt của mọi app trong danh mục (app chưa có dòng trong database dùng mặc định).
pub async fn settings(pool: &PgPool) -> Result<SettingsMap, sqlx::Error> {
    if let Ok(c) = CACHE.read() {
        if let Some((at, map)) = c.as_ref() {
            if at.elapsed() < CACHE_TTL {
                return Ok(map.clone());
            }
        }
    }
    let rows: Vec<(String, bool, Vec<String>)> =
        sqlx::query_as("SELECT app_key, enabled, allowed_roles FROM app_settings").fetch_all(pool).await?;
    let mut map: SettingsMap = APPS.iter().map(|a| (a.key.to_string(), Setting::default_for(a))).collect();
    for (key, enabled, allowed_roles) in rows {
        if map.contains_key(&key) {
            map.insert(key, Setting { enabled, allowed_roles });
        }
    }
    if let Ok(mut c) = CACHE.write() {
        *c = Some((Instant::now(), map.clone()));
    }
    Ok(map)
}

/// Thêm dòng cài đặt mặc định cho app mới trong danh mục. Không đụng tới dòng đã có.
pub async fn ensure_defaults(pool: &PgPool) -> Result<(), sqlx::Error> {
    for a in APPS {
        let roles: Vec<String> = a.default_roles.iter().map(|r| r.to_string()).collect();
        sqlx::query("INSERT INTO app_settings (app_key, allowed_roles) VALUES ($1, $2) ON CONFLICT (app_key) DO NOTHING")
            .bind(a.key)
            .bind(&roles)
            .execute(pool)
            .await?;
    }
    invalidate();
    Ok(())
}

#[derive(Debug)]
pub enum AppError {
    /// Thông báo cho người dùng (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Db(e)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Invalid(m) => f.write_str(m),
            AppError::Db(e) => write!(f, "{e}"),
        }
    }
}

/// Làm sạch danh sách vai trò: chỉ nhận vai trò hợp lệ, bỏ trùng, giữ thứ tự chuẩn. Vai trò lạ là lỗi.
pub fn clean_roles(input: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for r in input {
        let r = r.trim().to_uppercase();
        if !ROLES.contains(&r.as_str()) {
            return Err(format!("Vai trò không hợp lệ: {r}"));
        }
        if !out.contains(&r) {
            out.push(r);
        }
    }
    out.sort_by_key(|r| ROLES.iter().position(|x| x == r));
    Ok(out)
}

async fn current(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, def: &apps::AppDef) -> Result<Setting, sqlx::Error> {
    let row: Option<(bool, Vec<String>)> =
        sqlx::query_as("SELECT enabled, allowed_roles FROM app_settings WHERE app_key = $1 FOR UPDATE")
            .bind(def.key)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(match row {
        Some((enabled, allowed_roles)) => Setting { enabled, allowed_roles },
        None => Setting::default_for(def),
    })
}

async fn save(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    def: &apps::AppDef,
    before: &Setting,
    after: &Setting,
    summary: String,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO app_settings (app_key, enabled, allowed_roles, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (app_key) DO UPDATE SET enabled = EXCLUDED.enabled, allowed_roles = EXCLUDED.allowed_roles, \
             updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(def.key)
    .bind(after.enabled)
    .bind(&after.allowed_roles)
    .bind(actor)
    .execute(&mut **tx)
    .await?;
    let view = |s: &Setting| json!({ "app": def.key, "enabled": s.enabled, "allowed_roles": s.allowed_roles });
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', $2, $3, $4)",
    )
    .bind(actor)
    .bind(summary)
    .bind(view(before))
    .bind(view(after))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Bật/tắt một app. Chỉ đổi đúng dòng của app đó. Trả về tên app.
pub async fn set_enabled(pool: &PgPool, actor: Uuid, key: &str, enabled: bool) -> Result<&'static str, AppError> {
    let def = apps::find(key).ok_or_else(|| AppError::Invalid("Không có ứng dụng này".into()))?;
    let mut tx = pool.begin().await?;
    let before = current(&mut tx, def).await?;
    if before.enabled != enabled {
        let after = Setting { enabled, ..before.clone() };
        let verb = if enabled { "Bật" } else { "Tắt" };
        save(&mut tx, actor, def, &before, &after, format!("{verb} ứng dụng {}", def.name)).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Đặt vai trò được dùng app. Quản trị viên luôn được dùng khi app bật, nên không cần có trong danh sách.
pub async fn set_roles(pool: &PgPool, actor: Uuid, key: &str, roles: &[String]) -> Result<&'static str, AppError> {
    let def = apps::find(key).ok_or_else(|| AppError::Invalid("Không có ứng dụng này".into()))?;
    let roles = clean_roles(roles).map_err(AppError::Invalid)?;
    let mut tx = pool.begin().await?;
    let before = current(&mut tx, def).await?;
    if before.allowed_roles != roles {
        let after = Setting { allowed_roles: roles.clone(), ..before.clone() };
        let shown = if roles.is_empty() { "chỉ quản trị viên".to_string() } else { roles.join(", ") };
        save(&mut tx, actor, def, &before, &after, format!("Đổi quyền ứng dụng {}: {shown}", def.name)).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

fn blocked(path: &str, key: &str, why: Access) -> Response {
    let name = apps::find(key).map(|a| a.name).unwrap_or(key);
    let reason = if why == Access::Disabled { "off" } else { "role" };
    if path.starts_with("/api/") {
        let message = if why == Access::Disabled {
            format!("Ứng dụng \"{name}\" đang tắt.")
        } else {
            format!("Bạn không có quyền dùng ứng dụng \"{name}\".")
        };
        return (StatusCode::FORBIDDEN, message).into_response();
    }
    Redirect::to(&format!("/?app={key}&why={reason}")).into_response()
}

/// Chặn trang và hàm server của app đang tắt (hoặc vai trò không được dùng). Đặt bên trong lớp đăng nhập.
pub async fn guard(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let Some(key) = apps::app_for_path(&path) else {
        return next.run(request).await;
    };
    let pool = db::pool();
    let map = match settings(pool).await {
        Ok(m) => m,
        Err(e) => {
            // Không đọc được cài đặt thì cho qua: các hàm phía sau cũng cần database và sẽ tự báo lỗi.
            eprintln!("Lỗi đọc cài đặt ứng dụng: {e}");
            return next.run(request).await;
        }
    };
    let Some(setting) = map.get(key) else {
        return next.run(request).await;
    };
    // Chỉ tra phiên đăng nhập khi thật sự cần biết vai trò.
    let role = if setting.enabled && !setting.open_to_all() {
        match http::session_token(request.headers()) {
            Some(token) => match session::lookup(pool, &token).await {
                Ok(user) => user.map(|u| u.role.as_str().to_string()),
                Err(e) => {
                    eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                    None
                }
            },
            None => None,
        }
    } else {
        None
    };
    match decide(setting, role.as_deref()) {
        Access::Allowed => next.run(request).await,
        why => blocked(&path, key, why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(enabled: bool, roles: &[&str]) -> Setting {
        Setting { enabled, allowed_roles: roles.iter().map(|r| r.to_string()).collect() }
    }

    #[test]
    fn disabled_blocks_everyone_including_admin() {
        let s = setting(false, &["ADMIN", "EDITOR", "VIEWER"]);
        for role in [None, Some("ADMIN"), Some("EDITOR"), Some("VIEWER")] {
            assert_eq!(decide(&s, role), Access::Disabled, "{role:?}");
        }
    }

    #[test]
    fn roles_are_checked_but_admin_always_passes_when_enabled() {
        let s = setting(true, &["EDITOR"]);
        assert_eq!(decide(&s, Some("EDITOR")), Access::Allowed);
        assert_eq!(decide(&s, Some("VIEWER")), Access::Forbidden);
        assert_eq!(decide(&s, Some("ADMIN")), Access::Allowed);
        assert_eq!(decide(&s, None), Access::Allowed, "chưa biết người dùng: để lớp đăng nhập xử lý");
        assert_eq!(decide(&setting(true, &[]), Some("ADMIN")), Access::Allowed);
    }

    #[test]
    fn open_to_all_detection() {
        assert!(setting(true, &["VIEWER", "ADMIN", "EDITOR"]).open_to_all());
        assert!(!setting(true, &["ADMIN", "EDITOR"]).open_to_all());
    }

    #[test]
    fn roles_are_cleaned() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(clean_roles(&v(&["viewer", "ADMIN", "viewer"])).unwrap(), v(&["ADMIN", "VIEWER"]));
        assert_eq!(clean_roles(&[]).unwrap(), Vec::<String>::new());
        assert!(clean_roles(&v(&["ROOT"])).is_err());
    }
}
