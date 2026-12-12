//! Lịch sử bảo trì: các lần bảo trì đã thực hiện (đồng bộ từ Google Sheet, nhập từ file CSV hoặc thêm tay).
//! Kế hoạch năm/tháng và Tổng quan tự tính từ dữ liệu này (xem `server/auto_plan.rs`).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

pub const DEFAULT_PAGE_SIZE: i64 = 50;

/// Nguồn của một dòng lịch sử. Mã khớp cột `maintenance_log_entries.origin`.
pub const ORIGIN_SHEET: &str = "sheet";
pub const ORIGIN_FILE: &str = "file";
pub const ORIGIN_MANUAL: &str = "manual";
pub const ORIGINS: [&str; 3] = [ORIGIN_SHEET, ORIGIN_FILE, ORIGIN_MANUAL];

pub fn origin_label(code: &str) -> &'static str {
    match code {
        ORIGIN_SHEET => "Google Sheet",
        ORIGIN_FILE => "File nhập",
        ORIGIN_MANUAL => "Nhập tay",
        _ => "Không rõ",
    }
}

/// Viết trọn chuỗi class để Tailwind nhận ra.
pub fn origin_badge_class(code: &str) -> &'static str {
    match code {
        ORIGIN_SHEET => "inline-flex items-center whitespace-nowrap rounded-full bg-cyan-400/15 px-2.5 py-1 text-xs text-cyan-300",
        ORIGIN_FILE => "inline-flex items-center whitespace-nowrap rounded-full bg-violet-400/15 px-2.5 py-1 text-xs text-violet-300",
        _ => "inline-flex items-center whitespace-nowrap rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs text-emerald-300",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryFilter {
    /// 0 = cả năm; 1..=12 = một tháng
    pub month: i32,
    pub group: String,
    /// "" = tất cả, hoặc một trong `ORIGINS`
    pub origin: String,
    pub search: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for HistoryFilter {
    fn default() -> Self {
        Self {
            month: 0,
            group: String::new(),
            origin: String::new(),
            search: String::new(),
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    /// dd/mm/yyyy
    pub date: String,
    pub code: String,
    /// Tên trong danh sách thiết bị; nếu ID chưa có thì lấy tên ghi trong sheet.
    pub name: String,
    pub group_name: String,
    pub form: String,
    pub content: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
    pub origin: String,
    /// ID có trong danh sách thiết bị đang quản lý?
    pub known: bool,
    /// Ngày sau hôm nay: chưa được tính là đã bảo trì.
    pub future: bool,
    /// Chỉ ở dòng gần nhất của thiết bị có tần suất: ngày bảo trì gần nhất + tần suất (dd/mm/yyyy). Rỗng = không có.
    pub next_due: String,
    pub next_overdue: bool,
    /// Xóa được (dòng từ file hoặc nhập tay; dòng từ Google Sheet sẽ được đồng bộ lại nên không xóa ở đây).
    pub deletable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryStats {
    pub entries: i64,
    pub devices: i64,
    pub sheet: i64,
    pub file: i64,
    pub manual: i64,
    /// Số ID khác nhau chưa có trong danh sách thiết bị.
    pub unknown_devices: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryRows {
    pub year: i32,
    /// Hôm nay (giờ Việt Nam), dạng YYYY-MM-DD.
    pub today: String,
    pub items: Vec<HistoryItem>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub stats: HistoryStats,
}

impl HistoryRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceOption {
    pub code: String,
    pub name: String,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Danh sách các lần bảo trì đã thực hiện trong năm (hoặc một tháng của năm). Mọi vai trò đã đăng nhập đều xem được.
#[server(prefix = "/api/maintenance")]
pub async fn list_history(year: i32, filter: HistoryFilter) -> Result<HistoryRows, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::{auto_plan, db, history};

    require_user().await?;
    if !(2000..=2100).contains(&year) || !(0..=12).contains(&filter.month) {
        return Err(ServerFnError::new("Năm hoặc tháng không hợp lệ"));
    }
    let pool = db::pool();
    let today = auto_plan::today(pool).await.map_err(db_error)?;
    history::list(pool, year, &filter, today).await.map_err(db_error)
}

/// Danh sách ID + tên thiết bị đang quản lý, để chọn khi thêm một lần bảo trì. Chỉ người sửa được (EDITOR trở lên).
#[server(prefix = "/api/maintenance")]
pub async fn history_device_options() -> Result<Vec<DeviceOption>, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::{db, history};

    require_editor().await?;
    history::device_options(db::pool()).await.map_err(db_error)
}

/// Thêm một lần bảo trì (nhập tay). Chuỗi rỗng = không có. `date` dạng dd/mm/yyyy hoặc yyyy-mm-dd.
#[server(prefix = "/api/maintenance")]
pub async fn add_history_entry(
    code: String,
    date: String,
    form: String,
    content: String,
    performed_by: String,
    helper: String,
    note: String,
) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::history::{self, HistoryError, NewEntry};
    use crate::server::{auto_plan, db};

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure("Bạn không có quyền thêm lịch sử bảo trì, hoặc phiên đăng nhập đã hết hạn."));
    };
    let pool = db::pool();
    let today = auto_plan::today(pool).await.map_err(db_error)?;
    let entry = NewEntry { code, date, form, content, performed_by, helper, note };
    match history::add_entry(pool, user.id, entry, today).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(HistoryError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(HistoryError::Db(e)) => Err(db_error(e)),
    }
}

/// Xóa một dòng lịch sử nhập tay hoặc từ file. Dòng từ Google Sheet không xóa ở đây.
#[server(prefix = "/api/maintenance")]
pub async fn delete_history_entry(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_editor;
    use crate::server::history::{self, HistoryError};
    use crate::server::db;

    let Ok(user) = require_editor().await else {
        return Ok(MutationResult::failure("Bạn không có quyền xóa lịch sử bảo trì, hoặc phiên đăng nhập đã hết hạn."));
    };
    match history::delete_entry(db::pool(), user.id, &id).await {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(HistoryError::Invalid(m)) => Ok(MutationResult::failure(m)),
        Err(HistoryError::Db(e)) => Err(db_error(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_origin_has_label_and_distinct_badge() {
        let mut classes = std::collections::HashSet::new();
        for o in ORIGINS {
            assert_ne!(origin_label(o), "Không rõ");
            assert!(classes.insert(origin_badge_class(o)));
        }
        assert_eq!(origin_label("khác"), "Không rõ");
    }

    #[test]
    fn page_count() {
        let rows = |total, size| HistoryRows {
            year: 2026,
            today: String::new(),
            items: vec![],
            total,
            page: 1,
            page_size: size,
            stats: HistoryStats::default(),
        };
        assert_eq!(rows(0, 50).total_pages(), 1);
        assert_eq!(rows(50, 50).total_pages(), 1);
        assert_eq!(rows(51, 50).total_pages(), 2);
    }
}
