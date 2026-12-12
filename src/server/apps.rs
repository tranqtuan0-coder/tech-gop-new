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

use crate::apps::{self, FeatureDef, APPS, FEATURES, ROLES};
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

    fn default_for_feature(def: &FeatureDef) -> Self {
        Setting { enabled: true, allowed_roles: def.default_roles().iter().map(|r| r.to_string()).collect() }
    }

    /// Mọi vai trò đều được dùng (khi đó khỏi cần tra phiên đăng nhập để biết vai trò).
    fn open_to_all(&self) -> bool {
        self.open_from("VIEWER")
    }

    /// Mọi vai trò từ `min` trở lên đều được dùng. Với tính năng, vai trò thấp hơn `min` đã bị chính hàm server
    /// chặn nên không cần tra phiên đăng nhập chỉ để chặn thêm lần nữa.
    fn open_from(&self, min: &str) -> bool {
        apps::roles_at_least(min).iter().all(|r| self.allowed_roles.iter().any(|a| a == r))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Access {
    Allowed,
    /// Đang tắt: mọi người bị chặn, trừ quản trị viên (quản trị viên vẫn xem và dùng được).
    Disabled,
    /// App đang bật nhưng vai trò này không được dùng.
    Forbidden,
}

/// Quyết định truy cập. Quản trị viên luôn được vào, kể cả khi mục đang tắt (công tắc chỉ dành cho người khác).
/// `role = None` (chưa biết người dùng) chỉ bị chặn khi mục tắt; việc bắt đăng nhập do lớp đăng nhập và các
/// hàm `require_*` lo.
pub fn decide(setting: &Setting, role: Option<&str>) -> Access {
    if role == Some("ADMIN") {
        return Access::Allowed;
    }
    if !setting.enabled {
        return Access::Disabled;
    }
    match role {
        None => Access::Allowed,
        Some(r) if setting.allowed_roles.iter().any(|a| a == r) => Access::Allowed,
        Some(_) => Access::Forbidden,
    }
}

type SettingsMap = HashMap<String, Setting>;

/// Cài đặt của mọi app và mọi tính năng, đọc cùng lúc để dùng chung một cache.
#[derive(Clone, Default)]
pub struct Snapshot {
    pub apps: SettingsMap,
    pub features: SettingsMap,
}

static CACHE: RwLock<Option<(Instant, Snapshot)>> = RwLock::new(None);

fn invalidate() {
    if let Ok(mut c) = CACHE.write() {
        *c = None;
    }
}

/// Cài đặt của mọi app và tính năng trong danh mục (mục chưa có dòng trong database dùng mặc định).
pub async fn snapshot(pool: &PgPool) -> Result<Snapshot, sqlx::Error> {
    if let Ok(c) = CACHE.read() {
        if let Some((at, snap)) = c.as_ref() {
            if at.elapsed() < CACHE_TTL {
                return Ok(snap.clone());
            }
        }
    }
    let app_rows: Vec<(String, bool, Vec<String>)> =
        sqlx::query_as("SELECT app_key, enabled, allowed_roles FROM app_settings").fetch_all(pool).await?;
    let feature_rows: Vec<(String, bool, Vec<String>)> =
        sqlx::query_as("SELECT feature_key, enabled, allowed_roles FROM feature_settings").fetch_all(pool).await?;
    let mut snap = Snapshot {
        apps: APPS.iter().map(|a| (a.key.to_string(), Setting::default_for(a))).collect(),
        features: FEATURES.iter().map(|f| (f.key.to_string(), Setting::default_for_feature(f))).collect(),
    };
    for (key, enabled, allowed_roles) in app_rows {
        if snap.apps.contains_key(&key) {
            snap.apps.insert(key, Setting { enabled, allowed_roles });
        }
    }
    for (key, enabled, allowed_roles) in feature_rows {
        if snap.features.contains_key(&key) {
            snap.features.insert(key, Setting { enabled, allowed_roles });
        }
    }
    if let Ok(mut c) = CACHE.write() {
        *c = Some((Instant::now(), snap.clone()));
    }
    Ok(snap)
}

/// Khóa các tính năng một vai trò được dùng: app của tính năng đang bật và đúng vai trò, VÀ chính tính năng đang bật
/// và đúng vai trò. Quản trị viên luôn được dùng mọi tính năng (xem `decide`).
pub fn allowed_feature_keys(snap: &Snapshot, role: &str) -> Vec<String> {
    let role = Some(role);
    FEATURES
        .iter()
        .filter(|f| {
            snap.apps.get(f.app()).is_some_and(|s| decide(s, role) == Access::Allowed)
                && snap.features.get(f.key).is_some_and(|s| decide(s, role) == Access::Allowed)
        })
        .map(|f| f.key.to_string())
        .collect()
}

/// Cài đặt của mọi app trong danh mục.
pub async fn settings(pool: &PgPool) -> Result<SettingsMap, sqlx::Error> {
    Ok(snapshot(pool).await?.apps)
}

/// Cài đặt của mọi tính năng trong danh mục.
pub async fn feature_settings(pool: &PgPool) -> Result<SettingsMap, sqlx::Error> {
    Ok(snapshot(pool).await?.features)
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
    for f in FEATURES {
        let roles: Vec<String> = f.default_roles().iter().map(|r| r.to_string()).collect();
        sqlx::query(
            "INSERT INTO feature_settings (feature_key, allowed_roles) VALUES ($1, $2) ON CONFLICT (feature_key) DO NOTHING",
        )
        .bind(f.key)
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

async fn current_feature(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    def: &FeatureDef,
) -> Result<Setting, sqlx::Error> {
    let row: Option<(bool, Vec<String>)> =
        sqlx::query_as("SELECT enabled, allowed_roles FROM feature_settings WHERE feature_key = $1 FOR UPDATE")
            .bind(def.key)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(match row {
        Some((enabled, allowed_roles)) => Setting { enabled, allowed_roles },
        None => Setting::default_for_feature(def),
    })
}

async fn save_feature(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    actor: Uuid,
    def: &FeatureDef,
    before: &Setting,
    after: &Setting,
    summary: String,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO feature_settings (feature_key, enabled, allowed_roles, updated_by, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (feature_key) DO UPDATE SET enabled = EXCLUDED.enabled, allowed_roles = EXCLUDED.allowed_roles, \
             updated_by = EXCLUDED.updated_by, updated_at = now()",
    )
    .bind(def.key)
    .bind(after.enabled)
    .bind(&after.allowed_roles)
    .bind(actor)
    .execute(&mut **tx)
    .await?;
    let view = |s: &Setting| json!({ "feature": def.key, "enabled": s.enabled, "allowed_roles": s.allowed_roles });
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

fn find_feature(key: &str) -> Result<&'static FeatureDef, AppError> {
    apps::find_feature(key).ok_or_else(|| AppError::Invalid("Không có tính năng này".into()))
}

fn feature_label(def: &FeatureDef) -> String {
    let app = apps::find(def.app()).map(|a| a.name).unwrap_or(def.app());
    format!("{app} › {}", def.name)
}

/// Bật/tắt một tính năng. Chỉ đổi đúng dòng của tính năng đó. Trả về tên tính năng.
pub async fn set_feature_enabled(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    enabled: bool,
) -> Result<&'static str, AppError> {
    let def = find_feature(key)?;
    let mut tx = pool.begin().await?;
    let before = current_feature(&mut tx, def).await?;
    if before.enabled != enabled {
        let after = Setting { enabled, ..before.clone() };
        let verb = if enabled { "Bật" } else { "Tắt" };
        save_feature(&mut tx, actor, def, &before, &after, format!("{verb} tính năng {}", feature_label(def))).await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Làm sạch vai trò của tính năng: như `clean_roles`, và bỏ vai trò thấp hơn mức tối thiểu của tính năng
/// (công tắc chỉ thu hẹp được quyền, không mở rộng hơn những gì code cho phép).
pub fn clean_feature_roles(def: &FeatureDef, input: &[String]) -> Result<Vec<String>, String> {
    let allowed = def.default_roles();
    Ok(clean_roles(input)?.into_iter().filter(|r| allowed.contains(&r.as_str())).collect())
}

/// Đặt vai trò được dùng tính năng. Quản trị viên luôn được dùng khi tính năng bật.
pub async fn set_feature_roles(
    pool: &PgPool,
    actor: Uuid,
    key: &str,
    roles: &[String],
) -> Result<&'static str, AppError> {
    let def = find_feature(key)?;
    let roles = clean_feature_roles(def, roles).map_err(AppError::Invalid)?;
    let mut tx = pool.begin().await?;
    let before = current_feature(&mut tx, def).await?;
    if before.allowed_roles != roles {
        let after = Setting { allowed_roles: roles.clone(), ..before.clone() };
        let shown = if roles.is_empty() { "chỉ quản trị viên".to_string() } else { roles.join(", ") };
        save_feature(&mut tx, actor, def, &before, &after, format!("Đổi quyền tính năng {}: {shown}", feature_label(def)))
            .await?;
    }
    tx.commit().await?;
    invalidate();
    Ok(def.name)
}

/// Phản hồi khi bị chặn. `feature` là tính năng bị chặn (nếu chặn ở mức tính năng, không phải cả app).
fn blocked(path: &str, key: &str, feature: Option<&FeatureDef>, why: Access) -> Response {
    let app_name = apps::find(key).map(|a| a.name).unwrap_or(key);
    let reason = if why == Access::Disabled { "off" } else { "role" };
    let what = match feature {
        Some(f) => format!("Tính năng \"{}\" của {app_name}", f.name),
        None => format!("Ứng dụng \"{app_name}\""),
    };
    if path.starts_with("/api/") {
        let message = if why == Access::Disabled {
            format!("{what} đang tắt.")
        } else {
            format!("Bạn không có quyền dùng: {what}.")
        };
        return (StatusCode::FORBIDDEN, message).into_response();
    }
    let mut to = format!("/apps?app={key}&why={reason}");
    if let Some(f) = feature {
        to.push_str("&feature=");
        to.push_str(f.key);
    }
    Redirect::to(&to).into_response()
}

/// Chặn trang và hàm server của app (hoặc tính năng) đang tắt hoặc vai trò không được dùng.
/// Đặt bên trong lớp đăng nhập. Xét app trước, rồi mới xét tính năng.
pub async fn guard(mut request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let Some(key) = apps::app_for_path(&path) else {
        return next.run(request).await;
    };
    let feature = apps::feature_for_path(&path).and_then(apps::find_feature);
    let pool = db::pool();
    let snap = match snapshot(pool).await {
        Ok(m) => m,
        Err(e) => {
            // Không đọc được cài đặt thì cho qua: các hàm phía sau cũng cần database và sẽ tự báo lỗi.
            eprintln!("Lỗi đọc cài đặt ứng dụng: {e}");
            return next.run(request).await;
        }
    };
    let Some(app_setting) = snap.apps.get(key) else {
        return next.run(request).await;
    };
    let feature_setting = feature.and_then(|f| snap.features.get(f.key));
    // Chỉ tra phiên đăng nhập khi thật sự cần biết vai trò.
    // Mục đang tắt cũng cần biết vai trò, vì quản trị viên vẫn được vào.
    let needs_role = !app_setting.enabled
        || !app_setting.open_to_all()
        || feature.zip(feature_setting).is_some_and(|(f, s)| !s.enabled || !s.open_from(f.min_role));
    let role = if needs_role {
        if let Some(session::RequestUser(u)) = request.extensions().get::<session::RequestUser>() {
            // Lớp đăng nhập đã tra phiên cho yêu cầu này rồi: dùng lại, khỏi tra thêm một vòng database
            Some(u.role.as_str().to_string())
        } else {
            match http::session_token(request.headers()) {
                Some(token) => match session::lookup(pool, &token).await {
                    Ok(user) => {
                        let role = user.as_ref().map(|u| u.role.as_str().to_string());
                        if let Some(u) = user {
                            request.extensions_mut().insert(session::RequestUser(u));
                        }
                        role
                    }
                    Err(e) => {
                        eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                        None
                    }
                },
                None => None,
            }
        }
    } else {
        None
    };
    match decide(app_setting, role.as_deref()) {
        Access::Allowed => {}
        why => return blocked(&path, key, None, why),
    }
    if let (Some(def), Some(setting)) = (feature, feature_setting) {
        match decide(setting, role.as_deref()) {
            Access::Allowed => {}
            why => return blocked(&path, key, Some(def), why),
        }
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(enabled: bool, roles: &[&str]) -> Setting {
        Setting { enabled, allowed_roles: roles.iter().map(|r| r.to_string()).collect() }
    }

    /// Cài đặt mặc định của mọi app và tính năng (đúng như khi database chưa có dòng nào).
    fn default_snapshot() -> Snapshot {
        Snapshot {
            apps: APPS.iter().map(|a| (a.key.to_string(), Setting::default_for(a))).collect(),
            features: FEATURES.iter().map(|f| (f.key.to_string(), Setting::default_for_feature(f))).collect(),
        }
    }

    #[test]
    fn viewer_features_follow_switches_and_roles() {
        let mut snap = default_snapshot();
        let all = allowed_feature_keys(&snap, "ADMIN");
        assert_eq!(all.len(), FEATURES.len(), "quản trị viên luôn được dùng mọi tính năng");
        let viewer = allowed_feature_keys(&snap, "VIEWER");
        assert!(viewer.contains(&"maintenance.overview".to_string()));
        assert!(!viewer.contains(&"banquet.sync".to_string()), "tính năng chỉ dành cho ADMIN không được lộ ra");

        // Tắt một tính năng: chỉ mình nó biến mất khỏi danh sách của người xem, quản trị viên vẫn thấy
        snap.features.insert("maintenance.overview".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        let viewer = allowed_feature_keys(&snap, "VIEWER");
        assert!(!viewer.contains(&"maintenance.overview".to_string()));
        assert!(viewer.contains(&"maintenance.annual_view".to_string()));
        assert!(allowed_feature_keys(&snap, "ADMIN").contains(&"maintenance.overview".to_string()));

        // Đổi vai trò được phép: VIEWER bị loại, EDITOR vẫn được
        snap.features.insert("maintenance.repairs".into(), setting(true, &["ADMIN", "EDITOR"]));
        assert!(!allowed_feature_keys(&snap, "VIEWER").contains(&"maintenance.repairs".to_string()));
        assert!(allowed_feature_keys(&snap, "EDITOR").contains(&"maintenance.repairs".to_string()));

        // Tắt cả app: mọi tính năng của app đó biến mất khỏi danh sách của người xem
        snap.apps.insert("banquet".into(), setting(false, &["ADMIN", "EDITOR", "VIEWER"]));
        let viewer = allowed_feature_keys(&snap, "VIEWER");
        assert!(viewer.iter().all(|k| !k.starts_with("banquet.")));
        assert!(viewer.iter().any(|k| k.starts_with("events.")));
    }

    #[test]
    fn disabled_blocks_everyone_except_admin() {
        let s = setting(false, &["ADMIN", "EDITOR", "VIEWER"]);
        for role in [None, Some("EDITOR"), Some("VIEWER")] {
            assert_eq!(decide(&s, role), Access::Disabled, "{role:?}");
        }
        assert_eq!(decide(&s, Some("ADMIN")), Access::Allowed, "quản trị viên luôn được xem");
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

    #[test]
    fn feature_roles_never_exceed_the_minimum() {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let edit = apps::find_feature("maintenance.equipment_edit").unwrap();
        assert_eq!(clean_feature_roles(edit, &v(&["VIEWER", "EDITOR"])).unwrap(), v(&["EDITOR"]));
        let sync = apps::find_feature("maintenance.sheet_sync").unwrap();
        assert_eq!(clean_feature_roles(sync, &v(&["EDITOR", "VIEWER"])).unwrap(), Vec::<String>::new());
        assert!(clean_feature_roles(sync, &v(&["ROOT"])).is_err());
    }

    #[test]
    fn open_from_ignores_roles_below_the_minimum() {
        let s = setting(true, &["ADMIN", "EDITOR"]);
        assert!(s.open_from("EDITOR"));
        assert!(!s.open_from("VIEWER"));
        assert!(setting(true, &["ADMIN"]).open_from("ADMIN"));
    }

    #[test]
    fn default_feature_setting_follows_min_role() {
        let f = apps::find_feature("maintenance.history_edit").unwrap();
        assert_eq!(Setting::default_for_feature(f), setting(true, &["ADMIN", "EDITOR"]));
    }
}
