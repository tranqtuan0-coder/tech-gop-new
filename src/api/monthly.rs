//! Lịch bảo trì THÁNG: chỉ xem. Kế hoạch được tự tính (xem `api/plan.rs` và `server/auto_plan.rs`),
//! không còn nhập tay hay lưu lại. Mỗi cột là một tuần ISO của tháng (tuần thuộc tháng chứa ngày thứ Năm của nó).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::{PlanCell, PlanStats};

pub const DEFAULT_MONTHLY_PAGE_SIZE: i64 = 30;
#[cfg(feature = "ssr")]
const CALENDAR_LIMIT: usize = 400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyFilter {
    pub search: String,
    /// Tên nhóm; rỗng = tất cả
    pub group: String,
    /// "" | "pending" | "overdue" (xem `api::plan`)
    pub status: String,
    /// Bắt đầu từ 1
    pub page: i64,
    pub page_size: i64,
}

impl Default for MonthlyFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            group: String::new(),
            status: String::new(),
            page: 1,
            page_size: DEFAULT_MONTHLY_PAGE_SIZE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayCell {
    pub day: u32,
    /// Ngày này có thuộc tháng đang xem không (tuần đầu/cuối có thể lấn sang tháng khác).
    pub in_month: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekDto {
    pub week: i16,
    /// Ví dụ "28/09 – 04/10"
    pub range: String,
    pub days: Vec<DayCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyRow {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub frequency_label: String,
    /// Một ô cho mỗi tuần của tháng (cùng thứ tự với `MonthlyGrid::weeks`).
    pub cells: Vec<PlanCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonthlyGrid {
    pub year: i32,
    pub month: i32,
    pub weeks: Vec<WeekDto>,
    pub items: Vec<MonthlyRow>,
    /// Số thiết bị khớp bộ lọc.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Thống kê trên các thiết bị khớp tìm kiếm/nhóm (không phụ thuộc bộ lọc trạng thái và trang).
    pub stats: PlanStats,
}

impl MonthlyGrid {
    pub fn total_pages(&self) -> i64 {
        ((self.total + self.page_size - 1) / self.page_size).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarEntry {
    pub code: String,
    pub name: String,
    pub group_name: String,
    /// Ngày đã bảo trì hoặc "X" của thiết bị trong tuần này.
    pub cell: PlanCell,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarWeek {
    pub week: WeekDto,
    pub entries: Vec<CalendarEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarData {
    pub year: i32,
    pub month: i32,
    pub weeks: Vec<CalendarWeek>,
    /// Có nhiều dòng hơn mức hiển thị được không.
    pub truncated: bool,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Kiểm tra năm/tháng và trả về các tuần ISO của tháng đó.
#[cfg(feature = "ssr")]
fn month_weeks(year: i32, month: i32) -> Result<Vec<crate::server::weeks::WeekInfo>, ServerFnError> {
    if !(2000..=2100).contains(&year) || !(1..=12).contains(&month) {
        return Err(ServerFnError::new("Năm hoặc tháng không hợp lệ"));
    }
    Ok(crate::server::weeks::weeks_in_month(year, month as u32))
}

#[cfg(feature = "ssr")]
pub(crate) fn push_search_group(qb: &mut sqlx::QueryBuilder<'_, sqlx::Postgres>, search: &str, group: &str) {
    let search = crate::server::import::text::clean(search);
    if !search.is_empty() {
        let pattern = format!("%{}%", crate::api::equipment::escape_like(&search));
        qb.push(" AND (e.code ILIKE ").push_bind(pattern.clone());
        qb.push(" OR e.name ILIKE ").push_bind(pattern.clone());
        qb.push(" OR coalesce(e.location, '') ILIKE ").push_bind(pattern);
        qb.push(")");
    }
    if !group.is_empty() {
        qb.push(" AND g.name = ").push_bind(group.to_string());
    }
}

/// Tháng hiện tại theo giờ Việt Nam (do database tính).
#[server]
pub async fn current_month() -> Result<i32, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    sqlx::query_scalar("SELECT EXTRACT(MONTH FROM (now() AT TIME ZONE 'Asia/Ho_Chi_Minh'))::int4")
        .fetch_one(db::pool())
        .await
        .map_err(db_error)
}

/// Lưới lịch tháng tự tính: mỗi thiết bị đến kỳ (hoặc đã bảo trì) trong tháng một dòng, mỗi tuần một ô.
/// Mọi vai trò đều được xem.
#[server(prefix = "/api/maintenance")]
pub async fn list_monthly_grid(
    year: i32,
    month: i32,
    filter: MonthlyFilter,
) -> Result<MonthlyGrid, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::{db, weeks};

    require_user().await?;
    let info = month_weeks(year, month)?;
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let (from, to) = (first.start, last.end);
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &filter.search, &filter.group, from, to)
        .await
        .map_err(db_error)?;
    let all = plan::compute(devices, &plan::week_ranges(&info, year, month as u32), today);
    let stats = plan::stats(&all);

    let matching: Vec<plan::Computed> = all
        .into_iter()
        .filter(|c| c.cells.iter().any(|x| !x.is_empty()) && plan::matches_status(c, &filter.status))
        .collect();
    let total = matching.len() as i64;
    let page_size = filter.page_size.clamp(10, 100);
    let total_pages = ((total + page_size - 1) / page_size).max(1);
    let page = filter.page.clamp(1, total_pages);

    let items = matching
        .into_iter()
        .skip(((page - 1) * page_size) as usize)
        .take(page_size as usize)
        .map(|c| MonthlyRow {
            id: c.device.id,
            code: c.device.code,
            name: c.device.name,
            group_name: c.device.group_name,
            frequency_label: c.device.frequency_label,
            cells: c.cells,
        })
        .collect();

    Ok(MonthlyGrid {
        year,
        month,
        weeks: info.iter().map(|w| weeks::week_dto(w, month as u32)).collect(),
        items,
        total,
        page,
        page_size,
        stats,
    })
}

/// Lịch tháng dạng "lịch": mỗi tuần một thẻ, liệt kê các thiết bị có ngày đã bảo trì hoặc đến kỳ trong tuần đó.
#[server(prefix = "/api/maintenance")]
pub async fn month_calendar(
    year: i32,
    month: i32,
    search: String,
    group: String,
) -> Result<CalendarData, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::{db, weeks};

    require_user().await?;
    let info = month_weeks(year, month)?;
    let (Some(first), Some(last)) = (info.first(), info.last()) else {
        return Err(ServerFnError::new("Tháng không có tuần nào"));
    };
    let (from, to) = (first.start, last.end);
    let pool = db::pool();
    let today = plan::today(pool).await.map_err(db_error)?;

    let devices = plan::load_devices(pool, &search, &group, from, to).await.map_err(db_error)?;
    let all = plan::compute(devices, &plan::week_ranges(&info, year, month as u32), today);

    let mut count = 0usize;
    let mut truncated = false;
    let weeks_out = info
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let mut entries = Vec::new();
            for c in &all {
                let cell = &c.cells[i];
                if cell.is_empty() {
                    continue;
                }
                if count >= CALENDAR_LIMIT {
                    truncated = true;
                    break;
                }
                count += 1;
                entries.push(CalendarEntry {
                    code: c.device.code.clone(),
                    name: c.device.name.clone(),
                    group_name: c.device.group_name.clone(),
                    cell: cell.clone(),
                });
            }
            CalendarWeek { week: weeks::week_dto(w, month as u32), entries }
        })
        .collect();

    Ok(CalendarData { year, month, weeks: weeks_out, truncated })
}
