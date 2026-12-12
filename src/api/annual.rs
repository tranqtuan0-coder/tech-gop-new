//! Kế hoạch bảo trì NĂM: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanStats};

pub const DEFAULT_ANNUAL_PAGE_SIZE: i64 = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualFilter {
    pub search: String,
    /// Tên nhóm; rỗng = tất cả
    pub group: String,
    /// "" | "pending" | "overdue" | "no_history" (xem `api::plan`)
    pub status: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for AnnualFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: String::new(),
            status: String::new(),
            page: 1,
            page_size: DEFAULT_ANNUAL_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualItem {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub frequency_label: String,
    /// Ngày bảo trì gần nhất (dd/mm/yyyy) trong Lịch sử bảo trì; None = chưa có dòng nào.
    pub last_done: Option<String>,
    /// 12 ô T1..T12.
    pub cells: Vec<PlanCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnualRows {
    pub year: i32,
    pub items: Vec<AnnualItem>,
    /// Số thiết bị khớp bộ lọc.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Thống kê trên các thiết bị khớp tìm kiếm/nhóm (không phụ thuộc bộ lọc trạng thái và trang).
    pub stats: PlanStats,
}

impl AnnualRows {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }

    /// Thứ tự (từ, đến) của các dòng đang hiển thị; (0, 0) nếu rỗng.
    pub fn range(&self) -> (i64, i64) {
        if self.items.is_empty() {
            (0, 0)
        } else {
            let first = (self.page - 1) * self.page_size + 1;
            (first, first + self.items.len() as i64 - 1)
        }
    }
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Lưới kế hoạch năm tự tính: mỗi thiết bị CÓ tần suất một dòng, 12 ô tháng (ngày đã bảo trì, "X" hoặc trống).
/// Mọi vai trò đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn list_annual_plan(year: i32, filter: AnnualFilter) -> Result<AnnualRows, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::db;

    require_user().await?;
    let Some((from, to)) = plan::year_bounds(year).filter(|_| (2000..=2100).contains(&year)) else {
        return Err(ServerFnError::new("Năm không hợp lệ"));
    };
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &filter.search, &filter.group, from, to)
        .await
        .map_err(db_error)?;
    let all = plan::compute(devices, &plan::month_ranges(year), today);
    let stats = plan::stats(&all);

    let matching: Vec<plan::Computed> = all
        .into_iter()
        .filter(|c| plan::matches_status(c, &filter.status))
        .collect();
    let total = matching.len() as i64;
    let page_size = filter.page_size.clamp(10, 100);
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = filter.page.clamp(1, total_pages);

    let items = matching
        .into_iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(|c| AnnualItem {
            id: c.device.id,
            code: c.device.code,
            name: c.device.name,
            group_name: c.device.group_name,
            frequency_label: c.device.frequency_label,
            last_done: c.device.last.map(plan::fmt_full),
            cells: c.cells,
        })
        .collect();

    Ok(AnnualRows { year, items, total, page, page_size, stats })
}
