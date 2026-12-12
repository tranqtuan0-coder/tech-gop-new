use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::PlanStats;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupCount {
    pub name: String,
    pub count: i64,
}

/// Số liệu từ các lần thực hiện bảo trì thực tế.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExecutionStats {
    pub total: i64,
    pub completed: i64,
    /// Đã lên kế hoạch hoặc đang thực hiện, chưa hoàn thành.
    pub open: i64,
    /// Chưa hoàn thành và ngày dự kiến đã qua.
    pub overdue: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpcomingItem {
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub week_label: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecentItem {
    pub summary: Option<String>,
    pub when: String,
    pub who: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardData {
    pub year: i32,
    pub month: i32,
    pub equipment_total: i64,
    pub groups: Vec<GroupCount>,
    /// Kế hoạch tự tính của cả năm (lượt = ô thiết bị × tháng).
    pub year_plan: PlanStats,
    /// Kế hoạch tự tính của tháng đang chọn (lượt = ô thiết bị × tuần ISO).
    pub month_plan: PlanStats,
    pub executions: ExecutionStats,
    /// Lịch tuần đã kết thúc nhưng chưa có kết quả thực hiện nào.
    pub stale_schedules: i64,
    /// 12 phần tử: số thiết bị có ngày đã bảo trì hoặc đến kỳ trong từng tháng (kế hoạch tự tính).
    pub monthly_plan: Vec<i64>,
    pub upcoming: Vec<UpcomingItem>,
    pub recent: Vec<RecentItem>,
}

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Một câu SQL trả về mọi con số cần thiết (một lần gọi qua mạng thay vì mười mấy lần).
/// $1 = năm, $2 = ngày hôm nay (giờ Việt Nam). Kế hoạch bảo trì không nằm ở đây: nó được tự tính (`server/auto_plan.rs`).
#[cfg(feature = "ssr")]
const NUMBERS_SQL: &str = "
SELECT
  (SELECT count(*) FROM equipment WHERE deleted_at IS NULL),
  (SELECT count(*) FROM maintenance_executions
    WHERE EXTRACT(YEAR FROM planned_date)::int4 = $1::int4),
  (SELECT count(*) FROM maintenance_executions
    WHERE EXTRACT(YEAR FROM planned_date)::int4 = $1::int4 AND status = 'COMPLETED'),
  (SELECT count(*) FROM maintenance_executions
    WHERE EXTRACT(YEAR FROM planned_date)::int4 = $1::int4
      AND status IN ('PLANNED', 'IN_PROGRESS')),
  (SELECT count(*) FROM maintenance_executions
    WHERE EXTRACT(YEAR FROM planned_date)::int4 = $1::int4
      AND status IN ('PLANNED', 'IN_PROGRESS') AND planned_date < $2::date),
  (SELECT count(*) FROM maintenance_schedules s
    WHERE s.week_start + 6 < $2::date
      AND NOT EXISTS (SELECT 1 FROM maintenance_executions x WHERE x.schedule_id = s.id))
";

/// Số liệu tổng quan theo năm và tháng. `month = None` nghĩa là tháng hiện tại (giờ Việt Nam).
/// Mọi vai trò đã đăng nhập đều được xem.
#[server(name = GetDashboardData, prefix = "/api/maintenance")]
pub async fn dashboard_data(year: i32, month: Option<i32>) -> Result<DashboardData, ServerFnError> {
    use chrono::{Datelike, Duration, NaiveDate};

    use crate::api::auth::require_user;
    use crate::server::auto_plan as plan;
    use crate::server::db;

    require_user().await?;
    if !(2000..=2100).contains(&year) {
        return Err(ServerFnError::new("Năm không hợp lệ"));
    }
    if let Some(m) = month {
        if !(1..=12).contains(&m) {
            return Err(ServerFnError::new("Tháng không hợp lệ"));
        }
    }
    let pool = db::pool();

    // "Hôm nay" theo giờ Việt Nam, do database tính
    let today: NaiveDate =
        sqlx::query_scalar("SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date")
            .fetch_one(pool)
            .await
            .map_err(db_error)?;
    let month = month.unwrap_or(today.month() as i32);

    let n: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(NUMBERS_SQL)
        .bind(year)
        .bind(today)
        .fetch_one(pool)
        .await
        .map_err(db_error)?;

    let group_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT g.name, count(*) \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL \
         GROUP BY g.name ORDER BY count(*) DESC, g.name",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;

    // Kế hoạch tự tính (tần suất + ngày bảo trì gần nhất trong Lịch sử bảo trì)
    let (year_from, year_to) =
        plan::year_bounds(year).ok_or_else(|| ServerFnError::new("Năm không hợp lệ"))?;
    let devices = plan::load_devices(pool, "", "", year_from, year_to)
        .await
        .map_err(db_error)?;
    let year_items = plan::compute(devices, &plan::month_ranges(year), today);
    let year_plan = plan::stats(&year_items);
    let monthly_plan = plan::devices_per_cell(&year_items, 12);

    // Tháng đang chọn: các tuần có ngày trong tháng, mỗi tuần chỉ tính phần ngày thuộc tháng
    let weeks = crate::server::weeks::weeks_in_month(year, month as u32);
    let month_plan = match (weeks.first(), weeks.last()) {
        (Some(first), Some(last)) => {
            let devices = plan::load_devices(pool, "", "", first.start, last.end)
                .await
                .map_err(db_error)?;
            plan::stats(&plan::compute(devices, &plan::week_ranges(&weeks, year, month as u32), today))
        }
        _ => PlanStats::default(),
    };

    // Sắp đến hạn: kỳ đầu tiên sau lần bảo trì gần nhất (gần nhất + tần suất) đã quá hạn hoặc trong 30 ngày tới
    let horizon = today + Duration::days(30);
    let mut due: Vec<(NaiveDate, &plan::Computed)> = year_items
        .iter()
        .filter_map(|c| {
            let next = plan::next_due(c.device.last?, c.device.frequency_months)?;
            (next <= horizon).then_some((next, c))
        })
        .collect();
    due.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.device.code.cmp(&b.1.device.code)));
    let upcoming = due
        .into_iter()
        .take(8)
        .map(|(next, c)| UpcomingItem {
            code: c.device.code.clone(),
            name: c.device.name.clone(),
            group_name: c.device.group_name.clone(),
            week_label: if next < today {
                format!("Quá hạn từ {}", plan::fmt_full(next))
            } else {
                format!("Đến hạn {}", plan::fmt_full(next))
            },
        })
        .collect();

    // Sự kiện tài khoản (entity_type = 'user') là thông tin quản trị nên không hiện ở đây
    let recent_rows: Vec<(Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT h.summary, \
                to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
         WHERE h.entity_type <> 'user' \
         ORDER BY h.created_at DESC LIMIT 6",
    )
    .fetch_all(pool)
    .await
    .map_err(db_error)?;
    let recent = recent_rows
        .into_iter()
        .map(|(summary, when, who)| RecentItem { summary, when, who })
        .collect();

    Ok(DashboardData {
        year,
        month,
        equipment_total: n.0,
        groups: group_rows
            .into_iter()
            .map(|(name, count)| GroupCount { name, count })
            .collect(),
        year_plan,
        month_plan,
        executions: ExecutionStats {
            total: n.1,
            completed: n.2,
            open: n.3,
            overdue: n.4,
        },
        stale_schedules: n.5,
        monthly_plan,
        upcoming,
        recent,
    })
}
