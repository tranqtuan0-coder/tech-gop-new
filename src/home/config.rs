// Cấu hình trang chủ (/). Sửa file này để đổi tên, ẩn hoặc đổi thứ tự thẻ và ô.
//
// - Đổi chữ: sửa các hằng số APP_NAME, SUBTITLE, FOOTER_RIGHT bên dưới.
// - Ẩn một thẻ số: xoá dòng của thẻ đó trong KPIS. Đổi thứ tự: đổi thứ tự các dòng.
// - Đổi tiêu đề hoặc mô tả một ô: sửa trong PANELS. Ẩn một ô: xoá phần tử của ô đó.
// - Nhãn của thẻ số có kèm tháng/năm nên nằm trong src/home/kpi.rs (hàm kpi_view).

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

pub struct Panel {
    pub tag: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub footer: &'static str,
}

/// Các ô biểu đồ (lưới 3 x 2). Hiện đều là khung "Sắp có".
pub const PANELS: &[Panel] = &[
    Panel { tag: "(a)", title: "PHỄU BẢO TRÌ NĂM", description: "Kế hoạch năm → lịch tuần → công việc → hoàn thành", footer: "SẮP CÓ: TASK-091" },
    Panel { tag: "(b)", title: "KẾ HOẠCH & HOÀN THÀNH THEO THÁNG", description: "Cột: thiết bị cần bảo trì; đường: số việc hoàn thành", footer: "SẮP CÓ: TASK-092" },
    Panel { tag: "(c)", title: "THEO NHÓM THIẾT BỊ", description: "Số thiết bị và tỉ trọng từng nhóm", footer: "SẮP CÓ: TASK-091" },
    Panel { tag: "(d)", title: "TRẠNG THÁI CÔNG VIỆC", description: "Hoàn thành / đang mở / quá hạn trong năm", footer: "SẮP CÓ: TASK-091" },
    Panel { tag: "(e)", title: "LỊCH TIỆC 7 NGÀY TỚI", description: "Tiệc từ phiếu BEO và Banquet, kèm buổi", footer: "SẮP CÓ: TASK-093" },
    Panel { tag: "(f)", title: "TUẦN BẢO TRÌ TRONG NĂM", description: "Mỗi ô một tuần, màu theo trạng thái; kèm việc sắp đến hạn", footer: "SẮP CÓ: TASK-092" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_are_a_to_f_with_expected_tasks() {
        assert_eq!(PANELS.len(), 6);
        let tags: Vec<&str> = PANELS.iter().map(|p| p.tag).collect();
        assert_eq!(tags, ["(a)", "(b)", "(c)", "(d)", "(e)", "(f)"]);
        for i in [0, 2, 3] {
            assert!(PANELS[i].footer.contains("091"));
        }
        for i in [1, 5] {
            assert!(PANELS[i].footer.contains("092"));
        }
        assert!(PANELS[4].footer.contains("093"));
        assert_eq!(KPIS.len(), 4);
    }
}
