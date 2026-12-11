//! Danh mục các "app" của hub. Mỗi app là một nhóm trang + nhóm hàm server có thể bật/tắt độc lập.
//!
//! Thêm app mới: thêm một dòng vào `APPS` (và các luật đường dẫn vào `ROUTE_RULES`), rồi gắn
//! `#[server(prefix = "/api/<khóa app>")]` cho các hàm server của app đó. Khi khởi động, server tự thêm
//! dòng cài đặt mặc định vào database cho app mới; không cần viết migration.
//!
//! Phần "lõi" (đăng nhập, đổi mật khẩu, trang hub `/`, Cài đặt) không nằm trong danh mục này
//! và không thể bị tắt, để quản trị viên không thể tự khóa mình ra khỏi hệ thống.

/// Ba vai trò hợp lệ (khớp ràng buộc `users_role_check`).
pub const ROLES: [&str; 3] = ["ADMIN", "EDITOR", "VIEWER"];

pub struct AppDef {
    /// Khóa ổn định, dùng trong database và trong tiền tố `/api/<khóa>/`.
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Biểu tượng ngắn (ký tự/emoji) hiện trên thẻ launcher.
    pub icon: &'static str,
    /// Trang mở khi bấm vào thẻ.
    pub href: &'static str,
    /// Vai trò được dùng app khi mới tạo. Quản trị viên luôn được dùng khi app đang bật.
    pub default_roles: &'static [&'static str],
}

pub const APPS: &[AppDef] = &[
    AppDef {
        key: "maintenance",
        name: "Bảo trì thiết bị",
        description: "Thiết bị, kế hoạch năm, lịch tháng, lịch sử, sửa chữa, nhập/xuất dữ liệu.",
        icon: "🛠",
        href: "/dashboard",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "events",
        name: "Lịch sự kiện",
        description: "Lịch sự kiện theo tuần, màn hình sân khấu, xuất PDF.",
        icon: "📅",
        href: "/events",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "banquet",
        name: "Banquet",
        description: "Lịch tiệc theo tuần, đồng bộ từ Google Sheet.",
        icon: "🍽",
        href: "/events/banquet",
        default_roles: &["ADMIN", "EDITOR", "VIEWER"],
    },
    AppDef {
        key: "mail",
        name: "Quét mail",
        description: "Quét hộp thư để tạo sự kiện.",
        icon: "✉",
        href: "/events/admin",
        default_roles: &["ADMIN"],
    },
];

pub fn find(key: &str) -> Option<&'static AppDef> {
    APPS.iter().find(|a| a.key == key)
}

/// Đường dẫn trang thuộc app nào. Luật cụ thể hơn đứng trước. Chỉ khớp theo đoạn đường dẫn
/// (`/events` khớp `/events/12` nhưng không khớp `/eventsx`).
pub const ROUTE_RULES: &[(&str, &str)] = &[
    ("/events/banquet", "banquet"),
    ("/events/admin", "mail"),
    ("/events", "events"),
    ("/dashboard", "maintenance"),
    ("/overview", "maintenance"),
    ("/equipment", "maintenance"),
    ("/maintenance", "maintenance"),
    ("/import-export", "maintenance"),
    ("/export", "maintenance"),
];

fn under(path: &str, prefix: &str) -> bool {
    path == prefix || path.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('/'))
}

/// App sở hữu một đường dẫn (trang, tải file, hoặc hàm server `/api/<khóa>/...`). `None` = phần lõi.
pub fn app_for_path(path: &str) -> Option<&'static str> {
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    if let Some(rest) = path.strip_prefix("/api/") {
        let key = rest.split('/').next().unwrap_or("");
        // Chỉ nhận khi có thêm một đoạn sau khóa app (đó mới là tên hàm).
        return APPS.iter().find(|a| a.key == key && rest.len() > key.len()).map(|a| a.key);
    }
    ROUTE_RULES.iter().find(|(prefix, _)| under(path, prefix)).map(|(_, key)| *key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_map_to_their_app() {
        assert_eq!(app_for_path("/events/banquet"), Some("banquet"));
        assert_eq!(app_for_path("/events/banquet/"), Some("banquet"));
        assert_eq!(app_for_path("/events/admin"), Some("mail"));
        assert_eq!(app_for_path("/events"), Some("events"));
        assert_eq!(app_for_path("/events/12"), Some("events"));
        assert_eq!(app_for_path("/events/12/stage"), Some("events"));
        assert_eq!(app_for_path("/events/12/pdf"), Some("events"));
        for p in ["/dashboard", "/overview", "/equipment", "/equipment/A01", "/maintenance/annual", "/import-export", "/export/equipment"] {
            assert_eq!(app_for_path(p), Some("maintenance"), "{p}");
        }
    }

    #[test]
    fn core_and_lookalikes_are_never_blocked() {
        for p in ["/", "/login", "/change-password", "/settings", "/healthz", "/pkg/app.wasm", "/eventsx", "/dashboardx", "/api/login123", "/api/maintenance", "/api/maintenancex/foo", "/api/unknown/foo"] {
            assert_eq!(app_for_path(p), None, "{p}");
        }
    }

    #[test]
    fn api_prefix_maps_to_app() {
        assert_eq!(app_for_path("/api/maintenance/list_equipment123"), Some("maintenance"));
        assert_eq!(app_for_path("/api/banquet/load_banquet9"), Some("banquet"));
        assert_eq!(app_for_path("/api/mail/scan_mail9"), Some("mail"));
        assert_eq!(app_for_path("/api/events/get_event9"), Some("events"));
    }

    #[test]
    fn registry_is_consistent() {
        let mut keys: Vec<_> = APPS.iter().map(|a| a.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), APPS.len(), "khóa app bị trùng");
        for a in APPS {
            assert!(a.key.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{}", a.key);
            assert_eq!(app_for_path(a.href), Some(a.key), "href của {} phải thuộc chính app đó", a.key);
            assert!(a.default_roles.iter().all(|r| ROLES.contains(r)), "{}", a.key);
        }
        for (_, key) in ROUTE_RULES {
            assert!(find(key).is_some(), "luật trỏ tới app không tồn tại: {key}");
        }
    }
}
