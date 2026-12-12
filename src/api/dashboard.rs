use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::plan::PlanStats;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupCount {
    pub name: String,
    pub count: i64,
}

/// Một tuần của tháng đang chọn (cột của biểu đồ "theo tuần").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekBar {
    /// Số tuần ISO, ví dụ 53.
    pub week: i16,
    /// Ví dụ "28/12 – 03/01" (cả tuần, kể cả ngày thuộc tháng khác).
    pub range: String,
    /// Số thiết bị có ngày bảo trì hoặc đến kỳ trong phần ngày thuộc tháng đang chọn.
    pub count: i64,
    /// Tuần chứa ngày hôm nay.
    pub current: bool,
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
    /// Các tuần của tháng đang chọn (biểu đồ "Kế hoạch bảo trì theo tuần").
    pub week_plan: Vec<WeekBar>,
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

    // "Hôm nay" theo giờ Việt Nam, tính trên server ứng dụng (không tốn một vòng đi-về database)
    let today: NaiveDate = plan::today_vn();
    let month = month.unwrap_or(today.month() as i32);
    let (year_from, year_to) =
        plan::year_bounds(year).ok_or_else(|| ServerFnError::new("Năm không hợp lệ"))?;
    let weeks = crate::server::weeks::weeks_in_month(year, month as u32);
    let month_span = weeks.first().zip(weeks.last()).map(|(f, l)| (f.start, l.end));

    // Năm truy vấn độc lập: chạy ĐỒNG THỜI để cả trang chỉ chờ lượt chậm nhất, không cộng dồn từng lượt.
    let (equipment_total, group_rows, year_devices, month_devices, recent_rows) = tokio::try_join!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM equipment WHERE deleted_at IS NULL").fetch_one(pool),
        sqlx::query_as::<_, (String, i64)>(
            "SELECT g.name, count(*) \
             FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
             WHERE e.deleted_at IS NULL \
             GROUP BY g.name ORDER BY count(*) DESC, g.name",
        )
        .fetch_all(pool),
        plan::load_devices(pool, "", "", year_from, year_to),
        async {
            match month_span {
                Some((from, to)) => plan::load_devices(pool, "", "", from, to).await,
                None => Ok(Vec::new()),
            }
        },
        // Sự kiện tài khoản (entity_type = 'user') là thông tin quản trị nên không hiện ở đây
        sqlx::query_as::<_, (Option<String>, String, Option<String>)>(
            "SELECT h.summary, \
                    to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                    u.full_name \
             FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
             WHERE h.entity_type <> 'user' \
             ORDER BY h.created_at DESC LIMIT 6",
        )
        .fetch_all(pool),
    )
    .map_err(db_error)?;

    // Kế hoạch tự tính (tần suất + ngày bảo trì gần nhất trong Lịch sử bảo trì)
    let year_items = plan::compute(year_devices, &plan::month_ranges(year), today);
    let year_plan = plan::stats(&year_items);
    let monthly_plan = plan::devices_per_cell(&year_items, 12);

    // Tháng đang chọn: các tuần có ngày trong tháng, mỗi tuần chỉ tính phần ngày thuộc tháng
    let (month_plan, week_plan) = match month_span {
        Some(_) => {
            let devices = month_devices;
            let items = plan::compute(devices, &plan::week_ranges(&weeks, year, month as u32), today);
            let counts = plan::devices_per_cell(&items, weeks.len());
            let bars = weeks
                .iter()
                .zip(counts)
                .map(|(w, count)| WeekBar {
                    week: w.week,
                    range: format!("{} – {}", w.start.format("%d/%m"), w.end.format("%d/%m")),
                    count,
                    current: w.start <= today && today <= w.end,
                })
                .collect();
            (plan::stats(&items), bars)
        }
        _ => (PlanStats::default(), Vec::new()),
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

    let recent = recent_rows
        .into_iter()
        .map(|(summary, when, who)| RecentItem { summary, when, who })
        .collect();

    Ok(DashboardData {
        year,
        month,
        equipment_total,
        groups: group_rows
            .into_iter()
            .map(|(name, count)| GroupCount { name, count })
            .collect(),
        year_plan,
        month_plan,
        week_plan,
        monthly_plan,
        upcoming,
        recent,
    })
}
