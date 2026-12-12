//! Kiểu dữ liệu dùng chung (server và trình duyệt) cho KẾ HOẠCH BẢO TRÌ TỰ ĐỘNG.
//!
//! Kế hoạch không được nhập tay hay lưu lại: nó được TÍNH mỗi lần xem từ
//! (1) tần suất bảo trì của thiết bị và (2) ngày bảo trì gần nhất trong Lịch sử bảo trì
//! (bảng `maintenance_log_entries`, đồng bộ từ Google Sheet). Logic tính nằm ở `server/auto_plan.rs`.

use serde::{Deserialize, Serialize};

/// Một ô của lưới (một tháng trong Kế hoạch năm, hoặc một tuần trong Lịch tháng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PlanCell {
    /// Không có kỳ bảo trì và không có lần bảo trì nào trong ô này.
    Empty,
    /// Đã bảo trì: `label` là ngày (dd/mm) của lần gần nhất trong ô; `tip` liệt kê mọi ngày trong ô.
    Done { label: String, tip: String },
    /// Đến kỳ nhưng chưa thực hiện (hiện chữ "X"). `overdue` = ngày dự kiến đã qua.
    Due { overdue: bool, tip: String },
}

impl PlanCell {
    pub fn is_empty(&self) -> bool {
        matches!(self, PlanCell::Empty)
    }

    /// Chữ hiện trong ô, cũng là nội dung ô khi xuất file: "dd/mm", "X" hoặc rỗng.
    pub fn text(&self) -> String {
        match self {
            PlanCell::Empty => String::new(),
            PlanCell::Done { label, .. } => label.clone(),
            PlanCell::Due { .. } => "X".to_string(),
        }
    }
}

/// Thống kê trên các ô của một kỳ xem (năm hoặc tháng). Đơn vị "lượt" = một ô (thiết bị, tháng/tuần).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanStats {
    /// Số thiết bị có tần suất bảo trì (đang quản lý).
    pub devices_with_frequency: i64,
    /// Trong đó số thiết bị chưa có dòng nào trong Lịch sử bảo trì (chưa tính được kỳ).
    pub no_history: i64,
    /// Số thiết bị có ít nhất một ô không trống trong kỳ xem.
    pub devices_in_period: i64,
    /// Số ô đã bảo trì (hiện ngày).
    pub done: i64,
    /// Số ô đến kỳ chưa thực hiện (hiện X), gồm cả quá hạn.
    pub pending: i64,
    /// Trong `pending`: số ô đã quá hạn.
    pub overdue: i64,
}

impl PlanStats {
    /// Tổng số lượt (ô không trống).
    pub fn total(&self) -> i64 {
        self.done + self.pending
    }

    /// Đến kỳ nhưng chưa làm và CHƯA quá hạn ("đang thực hiện").
    pub fn in_progress(&self) -> i64 {
        (self.pending - self.overdue).max(0)
    }
}

/// Bộ lọc trạng thái dùng chung cho hai trang.
pub const STATUS_ALL: &str = "";
pub const STATUS_PENDING: &str = "pending";
pub const STATUS_OVERDUE: &str = "overdue";
pub const STATUS_NO_HISTORY: &str = "no_history";

/// Giá trị hợp lệ của bộ lọc trạng thái (chuỗi lạ bị coi là "tất cả").
pub fn normalize_status(s: &str) -> &'static str {
    match s {
        STATUS_PENDING => STATUS_PENDING,
        STATUS_OVERDUE => STATUS_OVERDUE,
        STATUS_NO_HISTORY => STATUS_NO_HISTORY,
        _ => STATUS_ALL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_is_normalized() {
        assert_eq!(normalize_status("pending"), "pending");
        assert_eq!(normalize_status("overdue"), "overdue");
        assert_eq!(normalize_status("no_history"), "no_history");
        assert_eq!(normalize_status(""), "");
        assert_eq!(normalize_status("DROP TABLE"), "");
    }

    #[test]
    fn cell_text() {
        assert_eq!(PlanCell::Empty.text(), "");
        assert_eq!(PlanCell::Done { label: "08/01".into(), tip: String::new() }.text(), "08/01");
        assert_eq!(PlanCell::Due { overdue: true, tip: String::new() }.text(), "X");
    }

    #[test]
    fn stats_total() {
        let s = PlanStats { done: 3, pending: 4, overdue: 1, ..Default::default() };
        assert_eq!(s.total(), 7);
    }
}
