use super::{internal, pool};
use leptos::prelude::ServerFnError;
use crate::event_visual::api::{DayCol, EventSummary, WeekView};
use chrono::{Datelike, Duration, NaiveDate, Utc, Weekday};
/// Các cột cần hiển thị, theo thứ tự hiển thị (A=0, B=1, C=2, ...).
/// C=DATE, D=TIME, E=SỰ KIỆN, G=SẢNH, F=SỐ LƯỢNG KHÁCH
const COLS: [usize; 5] = [2, 3, 4, 6, 5];

/// Nguồn lịch BANQUET khai báo ở Cài đặt > Nguồn Google Sheet (loại "banquet", đang bật, cái đầu tiên).
async fn banquet_source() -> Result<Option<(String, String)>, ServerFnError> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT sheet_id, sheet_range FROM sheet_sources \
         WHERE kind = 'banquet' AND is_active ORDER BY sort_order, created_at LIMIT 1",
    )
    .fetch_optional(&pool())
    .await
    .map_err(internal)
}

pub async fn fetch_rows() -> Result<Vec<Vec<String>>, ServerFnError> {
    // Ưu tiên nguồn khai báo trên màn hình Cài đặt; không có thì dùng GOOGLE_SHEET_ID/RANGE trong .env (dự phòng).
    // Biến để trống cũng coi là chưa cấu hình.
    let (sheet_id, range) = match banquet_source().await? {
        Some(src) => src,
        None => {
            let env = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
            match (env("GOOGLE_SHEET_ID"), env("GOOGLE_SHEET_RANGE")) {
                (Some(id), Some(range)) => (id, range),
                _ => {
                    return Err(internal(
                        "Chưa có nguồn Lịch BANQUET: vào Cài đặt > Nguồn Google Sheet > Thêm nguồn (loại Lịch BANQUET), \
                         hoặc đặt GOOGLE_SHEET_ID và GOOGLE_SHEET_RANGE trong .env",
                    ))
                }
            }
        }
    };
    let values = crate::server::sheets::fetch_values(&sheet_id, &range)
        .await
        .map_err(|e| internal(format!("đọc Google Sheet lỗi: {e:?}")))?;
    let rows: Vec<Vec<String>> = values
        .into_iter()
        .map(|r| COLS.iter().map(|&i| r.get(i).cloned().unwrap_or_default()).collect())
        .filter(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()))
        .collect();
    Ok(rows)
}
// ---------------------------------------------------------------- Lịch tuần từ Google Sheet

/// true: "3/1/2026" là ngày 3 tháng 1 (kiểu Việt Nam). false: là tháng 3 ngày 1 (kiểu Mỹ).
const DATE_DAY_FIRST: bool = true;

const LABELS: [&str; 7] = ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];

fn today_vn() -> NaiveDate {
    (Utc::now() + Duration::hours(7)).date_naive()
}

fn iso(d: NaiveDate) -> (i32, u32) {
    let w = d.iso_week();
    (w.year(), w.week())
}

fn fmt(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn clamp_week(year: i32, week: u32) -> (i32, u32) {
    let mut w = week.clamp(1, 53);
    while w > 1 && NaiveDate::from_isoywd_opt(year, w, Weekday::Mon).is_none() {
        w -= 1;
    }
    (year, w)
}

/// "3/1/2026" -> ngày. Trả None nếu không đọc được (ví dụ dòng tiêu đề).
fn parse_date(s: &str) -> Option<NaiveDate> {
    let mut it = s.trim().split(|c| c == '/' || c == '-' || c == '.');
    let a: u32 = it.next()?.trim().parse().ok()?;
    let b: u32 = it.next()?.trim().parse().ok()?;
    let y: i32 = it.next()?.trim().parse().ok()?;
    let (d, m) = if DATE_DAY_FIRST { (a, b) } else { (b, a) };
    NaiveDate::from_ymd_opt(y, m, d)
}

/// "18:00 - 22:00" -> số phút từ 0h của giờ bắt đầu (1080).
fn start_minutes(s: &str) -> Option<u32> {
    let first = s.trim().split(|c| c == '-' || c == '–').next()?;
    let mut it = first.trim().split(':');
    let h: u32 = it.next()?.trim().parse().ok()?;
    let m: u32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    Some(h * 60 + m)
}

/// Dựng lịch tuần từ sheet. Thứ tự cột trong `fetch_rows`:
/// 0 = DATE, 1 = TIME, 2 = SỰ KIỆN, 3 = SẢNH, 4 = SỐ LƯỢNG KHÁCH.
pub async fn week_view(year: Option<i32>, week: Option<u32>) -> Result<WeekView, ServerFnError> {
    let rows = fetch_rows().await?;

    let today = today_vn();
    let (cy, cw) = iso(today);
    let (year, week) = match (year, week) {
        (Some(y), Some(w)) if (2000..=2100).contains(&y) => clamp_week(y, w),
        _ => (cy, cw),
    };
    let monday = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon)
        .ok_or_else(|| ServerFnError::new("Tuần không hợp lệ."))?;
    let sunday = monday + Duration::days(6);

    let days = (0..7)
        .map(|i| {
            let d = monday + Duration::days(i);
            DayCol {
                date: d.format("%Y-%m-%d").to_string(),
                label: LABELS[i as usize].to_string(),
                display: fmt(d),
            }
        })
        .collect();

    let mut found: Vec<(u32, EventSummary)> = Vec::new();
    for (idx, r) in rows.iter().enumerate() {
        let cell = |i: usize| r.get(i).map(|s| s.trim()).unwrap_or("");
        let Some(date) = parse_date(cell(0)) else { continue };
        if date < monday || date > sunday {
            continue;
        }
        let mins = start_minutes(cell(1)).unwrap_or(11 * 60);
        // Bắt đầu trước 14h30 vào hàng Sáng, sau đó vào hàng Chiều (giống lịch chính).
        let slot = if mins < 14 * 60 + 30 { 11 } else { 18 };
        let (hall, guests) = (cell(3), cell(4));
        let location = if guests.is_empty() {
            hall.to_string()
        } else {
            format!("{hall} · {guests} khách")
        };
        found.push((
            mins,
            EventSummary {
                id: idx as i64,
                date: date.format("%Y-%m-%d").to_string(),
                slot,
                event_type: cell(1).to_string(),
                event_name: cell(2).to_string(),
                location,
            },
        ));
    }
    found.sort_by(|a, b| (&a.1.date, a.1.slot, a.0).cmp(&(&b.1.date, b.1.slot, b.0)));
    let events = found.into_iter().map(|(_, e)| e).collect();

    Ok(WeekView {
        year,
        week,
        today: today.format("%Y-%m-%d").to_string(),
        days,
        events,
        prev_week: iso(monday - Duration::days(7)),
        next_week: iso(monday + Duration::days(7)),
        prev_year: clamp_week(year - 1, week),
        next_year: clamp_week(year + 1, week),
    })
}

/// Đọc sheet, xóa và nạp lại toàn bộ bảng banquet_events trong một transaction.
pub async fn sync() -> Result<usize, ServerFnError> {
    let rows = fetch_rows().await?;
    let mut dates: Vec<NaiveDate> = Vec::new();
    let mut times: Vec<String> = Vec::new();
    let mut mins: Vec<i32> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut halls: Vec<String> = Vec::new();
    let mut guests: Vec<String> = Vec::new();
    for r in &rows {
        let cell = |i: usize| r.get(i).map(|s| s.trim()).unwrap_or("");
        let Some(date) = parse_date(cell(0)) else { continue };
        dates.push(date);
        times.push(cell(1).to_string());
        mins.push(start_minutes(cell(1)).unwrap_or(11 * 60) as i32);
        names.push(cell(2).to_string());
        halls.push(cell(3).to_string());
        guests.push(cell(4).to_string());
    }
    let n = dates.len();
    if n == 0 {
        return Err(ServerFnError::new(
            "Không đọc được dòng nào có ngày hợp lệ trong sheet, giữ nguyên dữ liệu cũ.",
        ));
    }
    let pool = pool();
    let mut tx = pool.begin().await.map_err(internal)?;
    sqlx::query("DELETE FROM banquet_events")
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
    sqlx::query(
        "INSERT INTO banquet_events (event_date, time_text, start_minutes, event_name, hall, guests) \
         SELECT * FROM UNNEST($1::date[], $2::text[], $3::int4[], $4::text[], $5::text[], $6::text[])",
    )
    .bind(dates)
    .bind(times)
    .bind(mins)
    .bind(names)
    .bind(halls)
    .bind(guests)
    .execute(&mut *tx)
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(n)
}

/// Dựng lịch tuần từ bảng banquet_events (đã đồng bộ từ sheet).
pub async fn week_view_db(year: Option<i32>, week: Option<u32>) -> Result<WeekView, ServerFnError> {
    let today = today_vn();
    let (cy, cw) = iso(today);
    let (year, week) = match (year, week) {
        (Some(y), Some(w)) if (2000..=2100).contains(&y) => clamp_week(y, w),
        _ => (cy, cw),
    };
    let monday = NaiveDate::from_isoywd_opt(year, week, Weekday::Mon)
        .ok_or_else(|| ServerFnError::new("Tuần không hợp lệ."))?;
    let sunday = monday + Duration::days(6);

    let days = (0..7)
        .map(|i| {
            let d = monday + Duration::days(i);
            DayCol {
                date: d.format("%Y-%m-%d").to_string(),
                label: LABELS[i as usize].to_string(),
                display: fmt(d),
            }
        })
        .collect();

    let pool = pool();
    let rows: Vec<(NaiveDate, String, i32, String, String, String)> = sqlx::query_as(
        "SELECT event_date, time_text, start_minutes, event_name, hall, guests \
         FROM banquet_events WHERE event_date BETWEEN $1 AND $2 \
         ORDER BY event_date, start_minutes, id",
    )
    .bind(monday)
    .bind(sunday)
    .fetch_all(&pool)
    .await
    .map_err(internal)?;

    let events = rows
        .into_iter()
        .enumerate()
        .map(|(idx, (date, time_text, mins, name, hall, guests))| {
            let slot = if mins < 14 * 60 + 30 { 11 } else { 18 };
            let location = if guests.is_empty() {
                hall
            } else {
                format!("{hall} · {guests} khách")
            };
            EventSummary {
                id: idx as i64,
                date: date.format("%Y-%m-%d").to_string(),
                slot,
                event_type: time_text,
                event_name: name,
                location,
            }
        })
        .collect();

    Ok(WeekView {
        year,
        week,
        today: today.format("%Y-%m-%d").to_string(),
        days,
        events,
        prev_week: iso(monday - Duration::days(7)),
        next_week: iso(monday + Duration::days(7)),
        prev_year: clamp_week(year - 1, week),
        next_year: clamp_week(year + 1, week),
    })
}
