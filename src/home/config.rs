// Cấu hình trang chủ (/). Sửa file này để đổi tên, ẩn hoặc đổi thứ tự thẻ số và lối tắt.
//
// - Đổi chữ: sửa các hằng số APP_NAME, SUBTITLE, FOOTER_RIGHT bên dưới.
// - Ẩn một thẻ số: xoá dòng của thẻ đó trong KPIS. Đổi thứ tự: đổi thứ tự các dòng.
// - Lối tắt: sửa trong SHORTCUTS. Mỗi lối tắt tự ẩn khi người dùng không được dùng tính năng của nó.
// - Các khối còn lại (biểu đồ tuần, sắp đến hạn, theo nhóm, lịch tiệc, sự kiện tuần, hoạt động) nằm ở src/home/blocks.rs;
//   mỗi khối gắn với một tính năng và tự ẩn khi tính năng đó bị tắt.
// - Nhãn của thẻ số có kèm tháng/năm nên nằm trong src/home/kpi.rs (hàm kpi_view).

use crate::components::icons::IconKind;

pub const APP_NAME: &str = "TECH // VẬN HÀNH";
pub const SUBTITLE: &str = "// BẢO TRÌ & SỰ KIỆN";
pub const FOOTER_RIGHT: &str = "TECH-GOP-NEW // TRANG CHỦ";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum KpiKind {
    Equipment,
    MonthDue,
    Overdue,
    CompletionRate,
}

/// Các thẻ số hiện trên trang chủ, theo thứ tự từ trái sang phải.
pub const KPIS: &[KpiKind] = &[
    KpiKind::Equipment,
    KpiKind::MonthDue,
    KpiKind::Overdue,
    KpiKind::CompletionRate,
];

/// Một lối tắt trên trang chủ. Chỉ hiện khi người dùng được dùng ít nhất một trong các tính năng `features`
/// (khóa trong `crate::apps::FEATURES`): tính năng bị tắt hoặc không đủ quyền thì lối tắt tự ẩn.
pub struct Shortcut {
    pub label: &'static str,
    pub desc: &'static str,
    pub href: &'static str,
    pub features: &'static [&'static str],
    pub icon: IconKind,
}

/// Các lối tắt, theo thứ tự từ trái sang phải. Ẩn một lối tắt: xoá dòng của nó. Đổi chữ: sửa `label`/`desc`.
pub const SHORTCUTS: &[Shortcut] = &[
    Shortcut { label: "Thiết bị", desc: "Danh sách, chi tiết", href: "/equipment", features: &["maintenance.equipment_view"], icon: IconKind::Equipment },
    Shortcut { label: "Kế hoạch năm", desc: "Tự tính theo tần suất", href: "/maintenance/annual", features: &["maintenance.annual_view"], icon: IconKind::CalendarYear },
    Shortcut { label: "Lịch tháng", desc: "Theo tuần của tháng", href: "/maintenance/monthly", features: &["maintenance.monthly_view"], icon: IconKind::CalendarMonth },
    Shortcut { label: "Lịch sử", desc: "Các lần đã bảo trì", href: "/maintenance/history", features: &["maintenance.history_view"], icon: IconKind::History },
    Shortcut { label: "Sửa chữa", desc: "Danh sách sửa chữa", href: "/maintenance/repairs", features: &["maintenance.repairs"], icon: IconKind::Alert },
    Shortcut { label: "Nhập / Xuất", desc: "Tải và nhập file", href: "/import-export", features: &["maintenance.export", "maintenance.import"], icon: IconKind::ImportExport },
    Shortcut { label: "Lịch", desc: "Sự kiện theo tuần", href: "/events", features: &["events.week"], icon: IconKind::CalendarMonth },
    Shortcut { label: "Banquet", desc: "Lịch tiệc", href: "/events/banquet", features: &["banquet.view"], icon: IconKind::Banquet },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{feature_for_path, find_feature};

    #[test]
    fn shortcuts_point_at_real_features() {
        let mut hrefs: Vec<&str> = SHORTCUTS.iter().map(|s| s.href).collect();
        hrefs.sort();
        hrefs.dedup();
        assert_eq!(hrefs.len(), SHORTCUTS.len(), "đường dẫn lối tắt không được trùng");
        for s in SHORTCUTS {
            assert!(!s.features.is_empty(), "{} phải gắn với ít nhất một tính năng", s.label);
            for k in s.features {
                assert!(find_feature(k).is_some(), "{}: tính năng `{k}` không có trong danh mục", s.label);
            }
            // Trang có luật tính năng riêng thì lối tắt phải dùng đúng tính năng đó (Nhập / Xuất gắn hai tính năng nên không có luật)
            if let Some(f) = feature_for_path(s.href) {
                assert!(s.features.contains(&f), "{}: lối tắt và luật đường dẫn lệch nhau", s.label);
            }
        }
        assert_eq!(KPIS.len(), 4);
    }
}
