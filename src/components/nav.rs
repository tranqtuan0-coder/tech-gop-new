use super::icons::IconKind;

/// A main menu entry (top row under the header).
pub struct Section {
    pub label: &'static str,
    pub href: &'static str,
    pub admin_only: bool,
    /// App sở hữu mục này (ẩn khi app tắt hoặc người dùng không có quyền). `None` = phần lõi.
    pub app: Option<&'static str>,
    /// Biểu tượng trên thanh menu dưới cùng (điện thoại).
    pub icon: IconKind,
}

/// Main menu. Edit labels here; do not change `href`.
pub const SECTIONS: [Section; 5] = [
    Section { label: "TRANG CHỦ", href: "/", admin_only: false, app: None, icon: IconKind::Home },
    Section { label: "BẢO TRÌ", href: "/dashboard", admin_only: false, app: Some("maintenance"), icon: IconKind::Equipment },
    Section { label: "LỊCH", href: "/events", admin_only: false, app: Some("events"), icon: IconKind::CalendarMonth },
    Section { label: "BANQUET", href: "/events/banquet", admin_only: false, app: Some("banquet"), icon: IconKind::Banquet },
    // Gồm cả Cài đặt (phần lõi, luôn có) nên không gắn với app nào; mục "Quét mail" bên trong tự lọc theo app.
    Section { label: "QUẢN TRỊ", href: "/events/admin", admin_only: true, app: None, icon: IconKind::Settings },
];

pub struct SubItem {
    pub label: &'static str,
    pub href: &'static str,
}

/// Sub menu shown under BẢO TRÌ.
pub const MAINTENANCE_SUB: [SubItem; 7] = [
    SubItem { label: "Tổng quan", href: "/dashboard" },
    SubItem { label: "Thiết bị", href: "/equipment" },
    SubItem { label: "Kế hoạch năm", href: "/maintenance/annual" },
    SubItem { label: "Lịch tháng", href: "/maintenance/monthly" },
    SubItem { label: "Lịch sử", href: "/maintenance/history" },
    SubItem { label: "Sửa chữa", href: "/maintenance/repairs" },
    SubItem { label: "Nhập / Xuất", href: "/import-export" },
];

/// Sub menu shown under QUẢN TRỊ (admins only).
pub const ADMIN_SUB: [SubItem; 2] = [
    SubItem { label: "Quét mail", href: "/events/admin" },
    SubItem { label: "Tài khoản & nhật ký", href: "/settings" },
];

/// Index into `SECTIONS` of the area a path belongs to (None for /login etc.).
pub fn active_section(path: &str) -> Option<usize> {
    let p = path.trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    if p == "/" {
        return Some(0);
    }
    if is_active(p, "/events/banquet") {
        return Some(3);
    }
    if is_active(p, "/events/admin") || is_active(p, "/settings") {
        return Some(4);
    }
    if is_active(p, "/events") {
        return Some(2);
    }
    if ["/dashboard", "/overview", "/equipment", "/maintenance", "/import-export"]
        .iter()
        .any(|h| is_active(p, h))
    {
        return Some(1);
    }
    None
}

/// Sub menu entries for a section index (empty when the section has none).
pub fn sub_items(section: Option<usize>) -> &'static [SubItem] {
    match section {
        Some(1) => &MAINTENANCE_SUB,
        Some(4) => &ADMIN_SUB,
        _ => &[],
    }
}

/// Mục nào đang được chọn: đúng đường dẫn, hoặc là trang con (ví dụ /equipment/ABC).
pub fn is_active(current: &str, href: &str) -> bool {
    current == href || current.starts_with(&format!("{href}/"))
}

/// Chuỗi breadcrumb cho từng đường dẫn.
pub fn breadcrumb(path: &str) -> Vec<&'static str> {
    let path = path.trim_end_matches('/');
    if path.starts_with("/equipment/") {
        return vec!["Thiết bị", "Chi tiết"];
    }
    match path {
        "/dashboard" => vec!["Tổng quan"],
        "/overview" => vec!["Bảo trì", "Tổng quan KPI"],
        "/equipment" => vec!["Thiết bị"],
        "/maintenance/annual" => vec!["Bảo trì", "Kế hoạch năm"],
        "/maintenance/monthly" => vec!["Bảo trì", "Lịch tháng"],
        "/maintenance/history" => vec!["Bảo trì", "Lịch sử"],
        "/maintenance/repairs" => vec!["Bảo trì", "Sửa chữa"],
        "/import-export" => vec!["Nhập / Xuất dữ liệu"],
        "/settings" => vec!["Cài đặt"],
        _ => vec!["Không tìm thấy"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_section_by_path() {
        assert_eq!(active_section("/"), Some(0));
        for p in ["/dashboard", "/dashboard/", "/equipment", "/equipment/A01", "/maintenance/annual", "/import-export"] {
            assert_eq!(active_section(p), Some(1), "{p}");
        }
        for p in ["/events", "/events/12", "/events/12/stage"] {
            assert_eq!(active_section(p), Some(2), "{p}");
        }
        assert_eq!(active_section("/events/banquet"), Some(3));
        assert_eq!(active_section("/events/admin"), Some(4));
        assert_eq!(active_section("/settings"), Some(4));
        for p in ["/login", "/change-password", "/xyz"] {
            assert_eq!(active_section(p), None, "{p}");
        }
    }

    #[test]
    fn sub_menus() {
        assert_eq!(sub_items(Some(1)).len(), 7);
        assert_eq!(sub_items(Some(4)).len(), 2);
        for i in [Some(0), Some(2), Some(3), None] {
            assert!(sub_items(i).is_empty());
        }
        assert!(SECTIONS[4].admin_only);
        assert!(!SECTIONS[0].admin_only);
    }
}
