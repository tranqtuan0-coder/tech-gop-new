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
        // Đường dẫn cũ vẫn thuộc app "mail" (luật chặn theo app); trang này chuyển hướng tới Cài đặt → Nguồn dữ liệu.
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

// ---------------------------------------------------------------------------
// Tính năng trong từng app: mỗi tính năng bật/tắt và đặt vai trò riêng (cùng cách với app).
// ---------------------------------------------------------------------------

pub struct FeatureDef {
    /// Dạng `<khóa app>.<tên>`. Ổn định: được lưu trong database.
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Vai trò thấp nhất mà code cho phép (các hàm server vẫn tự kiểm tra). Công tắc chỉ thu hẹp thêm được,
    /// không cấp được quyền thấp hơn mức này.
    pub min_role: &'static str,
}

impl FeatureDef {
    pub fn app(&self) -> &'static str {
        self.key.split('.').next().unwrap_or("")
    }

    /// Vai trò được dùng khi mới tạo: mọi vai trò từ `min_role` trở lên.
    pub fn default_roles(&self) -> Vec<&'static str> {
        roles_at_least(self.min_role)
    }
}

/// Các vai trò từ `min` trở lên (ADMIN > EDITOR > VIEWER), theo thứ tự chuẩn.
pub fn roles_at_least(min: &str) -> Vec<&'static str> {
    let rank = |r: &str| ROLES.iter().position(|x| *x == r).unwrap_or(ROLES.len());
    ROLES.iter().copied().filter(|r| rank(r) <= rank(min)).collect()
}

pub const FEATURES: &[FeatureDef] = &[
    FeatureDef { key: "maintenance.overview", name: "Tổng quan", description: "Số liệu tổng quan bảo trì.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.equipment_view", name: "Xem thiết bị", description: "Danh sách, bộ lọc, chi tiết thiết bị và lịch sử bảo trì từ sheet.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.equipment_edit", name: "Thêm, sửa, ẩn thiết bị", description: "Tạo mới, chỉnh sửa và ẩn thiết bị.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.annual_view", name: "Xem kế hoạch năm", description: "Trang kế hoạch bảo trì theo năm (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.annual_edit", name: "Sửa kế hoạch năm", description: "Lưu kế hoạch năm và sao chép sang năm khác.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.monthly_view", name: "Xem lịch tháng", description: "Lưới lịch tháng, lịch theo tháng, đối chiếu (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.monthly_edit", name: "Sửa lịch tháng", description: "Lưu lịch bảo trì theo tháng.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.history_view", name: "Xem lịch sử thực hiện", description: "Trang lịch sử các lần bảo trì đã thực hiện (tắt là chặn cả trang).", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.history_edit", name: "Ghi nhận thực hiện", description: "Ghi nhận, cập nhật hàng loạt, chọn người thực hiện.", min_role: "EDITOR" },
    FeatureDef { key: "maintenance.repairs", name: "Sửa chữa", description: "Trang danh sách sửa chữa đồng bộ từ Google Sheet.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.export", name: "Tải file CSV/Excel", description: "Tải dữ liệu thiết bị, kế hoạch, lịch tháng, thực hiện.", min_role: "VIEWER" },
    FeatureDef { key: "maintenance.import", name: "Nhập dữ liệu CSV", description: "Xem trước, lưu và xem lịch sử nhập dữ liệu.", min_role: "ADMIN" },
    FeatureDef { key: "maintenance.sheet_sync", name: "Đồng bộ Google Sheet", description: "Đồng bộ thiết bị, lịch sử bảo trì, sửa chữa từ Google Sheet.", min_role: "ADMIN" },
    FeatureDef { key: "events.week", name: "Lịch tuần", description: "Xem lịch sự kiện theo tuần.", min_role: "VIEWER" },
    FeatureDef { key: "events.detail", name: "Chi tiết sự kiện", description: "Xem chi tiết một sự kiện.", min_role: "VIEWER" },
    FeatureDef { key: "events.stage", name: "Màn hình sân khấu", description: "Màn hình trình chiếu cho sự kiện.", min_role: "VIEWER" },
    FeatureDef { key: "events.pdf", name: "Xuất PDF", description: "Tải PDF của sự kiện.", min_role: "VIEWER" },
    FeatureDef { key: "banquet.view", name: "Xem lịch tiệc", description: "Xem lịch tiệc, theo tuần.", min_role: "VIEWER" },
    FeatureDef { key: "banquet.sync", name: "Đồng bộ banquet", description: "Đồng bộ lịch tiệc từ Google Sheet.", min_role: "ADMIN" },
    FeatureDef { key: "mail.scan", name: "Quét mail theo ngày", description: "Quét hộp thư từ một ngày bắt đầu.", min_role: "ADMIN" },
    FeatureDef { key: "mail.refresh", name: "Làm mới kết quả quét", description: "Quét lại để làm mới.", min_role: "ADMIN" },
];

pub fn find_feature(key: &str) -> Option<&'static FeatureDef> {
    FEATURES.iter().find(|f| f.key == key)
}

pub fn features_of(app: &str) -> impl Iterator<Item = &'static FeatureDef> + '_ {
    FEATURES.iter().filter(move |f| f.app() == app)
}

/// Tên hàm server -> tính năng. Mọi hàm server của một app đều phải có mặt ở đây
/// (tests/app_isolation.rs kiểm tra), để không có hàm nào lọt khỏi công tắc.
pub const FEATURE_FNS: &[(&str, &str)] = &[
    ("dashboard_data", "maintenance.overview"),
    ("list_equipment", "maintenance.equipment_view"),
    ("equipment_filter_options", "maintenance.equipment_view"),
    ("get_equipment_detail", "maintenance.equipment_view"),
    ("equipment_maintenance_log", "maintenance.equipment_view"),
    ("create_equipment", "maintenance.equipment_edit"),
    ("update_equipment", "maintenance.equipment_edit"),
    ("hide_equipment", "maintenance.equipment_edit"),
    ("list_annual_plan", "maintenance.annual_view"),
    ("preview_copy_plan", "maintenance.annual_view"),
    ("save_annual_plan", "maintenance.annual_edit"),
    ("copy_annual_plan", "maintenance.annual_edit"),
    ("list_monthly_grid", "maintenance.monthly_view"),
    ("month_calendar", "maintenance.monthly_view"),
    ("reconcile_month", "maintenance.monthly_view"),
    ("save_monthly_schedule", "maintenance.monthly_edit"),
    ("list_executions", "maintenance.history_view"),
    ("list_assignees", "maintenance.history_edit"),
    ("save_execution", "maintenance.history_edit"),
    ("bulk_update_execution", "maintenance.history_edit"),
    ("list_repairs", "maintenance.repairs"),
    ("preview_import", "maintenance.import"),
    ("commit_import", "maintenance.import"),
    ("list_imports", "maintenance.import"),
    ("preview_sheet_sync", "maintenance.sheet_sync"),
    ("commit_sheet_sync", "maintenance.sheet_sync"),
    ("load_week", "events.week"),
    ("get_event", "events.detail"),
    ("get_stage", "events.stage"),
    ("load_banquet", "banquet.view"),
    ("load_banquet_week", "banquet.view"),
    ("preview_banquet_sync", "banquet.sync"),
    ("commit_banquet_sync", "banquet.sync"),
    ("scan_mail", "mail.scan"),
    ("refresh_mail", "mail.refresh"),
];

/// Luật đường dẫn trang -> tính năng: (mẫu, khớp cả đường dẫn con?, tính năng). `:x` khớp một đoạn bất kỳ.
/// Luật đứng trước thắng. `None` = trang không gắn tính năng nào (chỉ xét ở mức app).
pub const FEATURE_ROUTES: &[(&str, bool, Option<&str>)] = &[
    ("/events/banquet", false, Some("banquet.view")),
    ("/events/admin", false, None),
    ("/events/:id/stage", false, Some("events.stage")),
    ("/events/:id/pdf", false, Some("events.pdf")),
    ("/events/:id", false, Some("events.detail")),
    ("/events", false, Some("events.week")),
    ("/dashboard", false, Some("maintenance.overview")),
    ("/overview", false, Some("maintenance.overview")),
    ("/equipment", true, Some("maintenance.equipment_view")),
    ("/maintenance/annual", false, Some("maintenance.annual_view")),
    ("/maintenance/monthly", false, Some("maintenance.monthly_view")),
    ("/maintenance/history", false, Some("maintenance.history_view")),
    ("/maintenance/repairs", false, Some("maintenance.repairs")),
    ("/export", true, Some("maintenance.export")),
    // Trang này chứa cả nhập lẫn tải file nên chỉ chặn ở mức hàm server, không chặn cả trang.
    ("/import-export", false, None),
];

fn pattern_matches(pattern: &str, prefix: bool, path: &str) -> bool {
    let pat: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
    if seg.len() < pat.len() || (!prefix && seg.len() != pat.len()) {
        return false;
    }
    pat.iter().zip(&seg).all(|(p, s)| if p.starts_with(':') { !s.is_empty() } else { p == s })
}

/// Tên hàm server trong đường dẫn `/api/<app>/<tên hàm><hash số>`.
pub fn server_fn_name(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/api/")?;
    let (_app, tail) = rest.split_once('/')?;
    let name = tail.trim_end_matches(|c: char| c.is_ascii_digit());
    (!name.is_empty() && !name.contains('/')).then_some(name)
}

/// Tính năng sở hữu một đường dẫn (trang, tải file hoặc hàm server). `None` = chỉ xét ở mức app.
pub fn feature_for_path(path: &str) -> Option<&'static str> {
    let path = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    if path.starts_with("/api/") {
        let name = server_fn_name(path)?;
        return FEATURE_FNS.iter().find(|(f, _)| *f == name).map(|(_, k)| *k);
    }
    FEATURE_ROUTES.iter().find(|(pat, prefix, _)| pattern_matches(pat, *prefix, path)).and_then(|(_, _, f)| *f)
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

    #[test]
    fn features_resolve_for_pages_and_functions() {
        assert_eq!(feature_for_path("/events"), Some("events.week"));
        assert_eq!(feature_for_path("/events/12"), Some("events.detail"));
        assert_eq!(feature_for_path("/events/12/stage"), Some("events.stage"));
        assert_eq!(feature_for_path("/events/12/pdf"), Some("events.pdf"));
        assert_eq!(feature_for_path("/events/banquet"), Some("banquet.view"));
        assert_eq!(feature_for_path("/events/admin"), None);
        assert_eq!(feature_for_path("/equipment"), Some("maintenance.equipment_view"));
        assert_eq!(feature_for_path("/equipment/A0001"), Some("maintenance.equipment_view"));
        assert_eq!(feature_for_path("/export/annual"), Some("maintenance.export"));
        assert_eq!(feature_for_path("/maintenance/annual"), Some("maintenance.annual_view"));
        assert_eq!(feature_for_path("/import-export"), None);
        assert_eq!(feature_for_path("/settings"), None);
        assert_eq!(feature_for_path("/api/maintenance/save_execution18446744073709551615"), Some("maintenance.history_edit"));
        assert_eq!(feature_for_path("/api/mail/scan_mail77"), Some("mail.scan"));
        assert_eq!(feature_for_path("/api/GetCurrentUser77"), None);
        assert_eq!(feature_for_path("/api/maintenance/khong_co77"), None);
    }

    #[test]
    fn server_fn_names_are_extracted() {
        assert_eq!(server_fn_name("/api/maintenance/list_equipment12345"), Some("list_equipment"));
        assert_eq!(server_fn_name("/api/maintenance/"), None);
        assert_eq!(server_fn_name("/api/maintenance"), None);
        assert_eq!(server_fn_name("/dashboard"), None);
    }

    #[test]
    fn feature_registry_is_consistent() {
        let mut keys: Vec<_> = FEATURES.iter().map(|f| f.key).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), FEATURES.len(), "khóa tính năng bị trùng");
        for f in FEATURES {
            assert!(find(f.app()).is_some(), "{}: app không tồn tại", f.key);
            assert!(f.key.contains('.') && f.key.starts_with(&format!("{}.", f.app())));
            assert!(ROLES.contains(&f.min_role), "{}", f.key);
            assert!(f.default_roles().contains(&"ADMIN"), "{}", f.key);
        }
        for (name, key) in FEATURE_FNS {
            assert!(find_feature(key).is_some(), "{name} trỏ tới tính năng không tồn tại: {key}");
            assert!(!name.ends_with(|c: char| c.is_ascii_digit()), "tên hàm {name} tận cùng bằng số, sẽ bị nhầm với hash");
        }
        for (pat, _, key) in FEATURE_ROUTES {
            if let Some(key) = key {
                let f = find_feature(key).unwrap_or_else(|| panic!("luật {pat} trỏ tới tính năng không có: {key}"));
                let sample = pat.replace(":id", "1");
                assert_eq!(app_for_path(&sample), Some(f.app()), "luật {pat}: tính năng và app không cùng nhóm");
            }
        }
    }

    #[test]
    fn default_roles_follow_min_role() {
        assert_eq!(roles_at_least("VIEWER"), vec!["ADMIN", "EDITOR", "VIEWER"]);
        assert_eq!(roles_at_least("EDITOR"), vec!["ADMIN", "EDITOR"]);
        assert_eq!(roles_at_least("ADMIN"), vec!["ADMIN"]);
    }
}
