use super::{internal, pool};
use leptos::prelude::ServerFnError;
use crate::event_visual::api::{DayCol, EventSummary, WeekView};
use chrono::{Datelike, Duration, NaiveDate, Utc, Weekday};
/// Các cột cần hiển thị, theo thứ tự hiển thị (A=0, B=1, C=2, ...).
/// C=DATE, D=TIME, E=SỰ KIỆN, G=SẢNH, F=SỐ LƯỢNG KHÁCH
const COLS: [usize; 5] = [2, 3, 4, 6, 5];

pub async fn fetch_rows() -> Result<Vec<Vec<String>>, ServerFnError> {
    let sheet_id = std::env::var("GOOGLE_SHEET_ID").map_err(internal)?;
    let range = std::env::var("GOOGLE_SHEET_RANGE").map_err(internal)?;
    let values = crate::server::sheets::fetch_values(&sheet_id, &range)
        .await
        .map_err(|e| internal(format!("đọc Google Sheet lỗi: {e:?}")))?;
    Ok(pick_columns(values))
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

// ---------------------------------------------------------------- Đồng bộ từ nguồn Google Sheet (Cài đặt)

/// Một dòng lịch Banquet đã đọc từ sheet (hoặc từ bảng `banquet_events`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BanquetRow {
    pub date: NaiveDate,
    pub time_text: String,
    pub start_minutes: i32,
    pub event_name: String,
    pub hall: String,
    pub guests: String,
}

/// Lấy đúng các cột cần dùng (xem `COLS`) từ dữ liệu thô của sheet và bỏ dòng trống.
pub fn pick_columns(values: Vec<Vec<String>>) -> Vec<Vec<String>> {
    values
        .into_iter()
        .map(|r| COLS.iter().map(|&i| r.get(i).cloned().unwrap_or_default()).collect())
        .filter(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()))
        .collect()
}

/// Đọc các dòng có ngày hợp lệ (dòng tiêu đề hoặc dòng không có ngày bị bỏ qua). Đầu vào là kết quả của `pick_columns`.
pub fn parse_rows(rows: &[Vec<String>]) -> Vec<BanquetRow> {
    let mut out = Vec::new();
    for r in rows {
        let cell = |i: usize| r.get(i).map(|s| s.trim()).unwrap_or("");
        let Some(date) = parse_date(cell(0)) else { continue };
        out.push(BanquetRow {
            date,
            time_text: cell(1).to_string(),
            start_minutes: start_minutes(cell(1)).unwrap_or(11 * 60) as i32,
            event_name: cell(2).to_string(),
            hall: cell(3).to_string(),
            guests: cell(4).to_string(),
        });
    }
    out
}

/// So dữ liệu trong sheet với dữ liệu đang có: dòng mới, dòng không đổi, dòng sẽ bị xóa (không còn trong sheet).
/// So theo tập nhiều phần tử: hai dòng giống hệt nhau vẫn tính là hai dòng.
#[derive(Debug, PartialEq)]
pub struct BanquetPlan {
    pub new: Vec<BanquetRow>,
    pub removed: Vec<BanquetRow>,
    pub unchanged: usize,
}

pub fn plan(existing: Vec<BanquetRow>, incoming: &[BanquetRow]) -> BanquetPlan {
    let mut pool: std::collections::HashMap<BanquetRow, usize> = std::collections::HashMap::new();
    for r in existing {
        *pool.entry(r).or_insert(0) += 1;
    }
    let mut new = Vec::new();
    let mut unchanged = 0;
    for r in incoming {
        match pool.get_mut(r) {
            Some(n) if *n > 0 => {
                *n -= 1;
                unchanged += 1;
            }
            _ => new.push(r.clone()),
        }
    }
    let mut removed = Vec::new();
    for (r, n) in pool {
        for _ in 0..n {
            removed.push(r.clone());
        }
    }
    new.sort();
    removed.sort();
    BanquetPlan { new, removed, unchanged }
}

fn short_text(r: &BanquetRow) -> String {
    let mut t = format!("{} · {}", r.time_text, r.event_name);
    if !r.hall.is_empty() {
        t.push_str(&format!(" · {}", r.hall));
    }
    t
}

/// Xem trước (`commit = false`: không ghi gì) hoặc đồng bộ thật (`commit = true`: xóa rồi nạp lại bảng
/// `banquet_events` trong một transaction). `values` là dữ liệu thô của sheet.
pub async fn run_rows(
    pool: &sqlx::PgPool,
    actor: sqlx::types::Uuid,
    src: &crate::server::sheet_sources::SheetSourceRow,
    values: Vec<Vec<String>>,
    commit: bool,
) -> Result<crate::api::sheet_sync::SyncPreview, crate::server::sheet_sync::db::SyncError> {
    use crate::api::sheet_sync::{SyncLine, SyncPreview, MAX_LIST};
    use crate::server::sheet_sync::db::SyncError;

    let incoming = parse_rows(&pick_columns(values));
    if incoming.is_empty() {
        return Err(SyncError::Blocked(
            "Không đọc được dòng nào có ngày hợp lệ trong sheet, giữ nguyên dữ liệu cũ.".to_string(),
        ));
    }
    let mut tx = pool.begin().await?;
    let existing_raw: Vec<(NaiveDate, String, i32, String, String, String)> =
        sqlx::query_as("SELECT event_date, time_text, start_minutes, event_name, hall, guests FROM banquet_events")
            .fetch_all(&mut *tx)
            .await?;
    let existing = existing_raw
        .into_iter()
        .map(|(date, time_text, start_minutes, event_name, hall, guests)| BanquetRow {
            date,
            time_text,
            start_minutes,
            event_name,
            hall,
            guests,
        })
        .collect();
    let plan = plan(existing, &incoming);

    if commit {
        sqlx::query("DELETE FROM banquet_events").execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO banquet_events (event_date, time_text, start_minutes, event_name, hall, guests) \
             SELECT * FROM UNNEST($1::date[], $2::text[], $3::int4[], $4::text[], $5::text[], $6::text[])",
        )
        .bind(incoming.iter().map(|r| r.date).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.time_text.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.start_minutes).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.event_name.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.hall.clone()).collect::<Vec<_>>())
        .bind(incoming.iter().map(|r| r.guests.clone()).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;
        let summary = format!(
            "Đồng bộ Banquet từ \"{}\": {} dòng, thêm {}, không đổi {}, xóa {}",
            src.label,
            incoming.len(),
            plan.new.len(),
            plan.unchanged,
            plan.removed.len()
        );
        sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) \
             VALUES ($1, 'sheet_source', $2, 'IMPORT', $3, $4)",
        )
        .bind(actor)
        .bind(src.id)
        .bind(summary)
        .bind(serde_json::json!({
            "kind": "banquet", "rows": incoming.len(), "new": plan.new.len(),
            "unchanged": plan.unchanged, "removed": plan.removed.len(),
        }))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }

    let message = if commit {
        format!(
            "Đã đồng bộ {} dòng Banquet: thêm {}, không đổi {}, xóa {}",
            incoming.len(),
            plan.new.len(),
            plan.unchanged,
            plan.removed.len()
        )
    } else {
        String::new()
    };
    Ok(SyncPreview {
        ok: true,
        message,
        committed: commit,
        kind: "banquet".to_string(),
        label: src.label.clone(),
        total_rows: incoming.len(),
        new_rows: plan.new.len(),
        unchanged_rows: plan.unchanged,
        new_items: plan
            .new
            .iter()
            .take(MAX_LIST)
            .map(|r| SyncLine { code: r.date.format("%d/%m/%Y").to_string(), text: short_text(r) })
            .collect(),
        not_in_sheet: plan
            .removed
            .iter()
            .take(MAX_LIST)
            .map(|r| format!("{} {}", r.date.format("%d/%m/%Y"), r.event_name))
            .collect(),
        not_in_sheet_total: plan.removed.len(),
        ..Default::default()
    })
}

/// Hàm dùng cho server function: kiểm quyền ADMIN, tìm nguồn loại `banquet`, đọc sheet rồi chạy `run_rows`.
pub async fn run_for_source(source_id: String, commit: bool) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    use crate::api::sheet_sync::SyncPreview;
    use crate::server::sheet_sync::db::{fetch, SyncError};
    use crate::server::{db, sheet_sources};

    let Ok(me) = crate::api::auth::require_admin().await else {
        return Ok(SyncPreview::blocked("Chỉ quản trị viên được thực hiện thao tác này"));
    };
    let Ok(id) = sqlx::types::Uuid::parse_str(source_id.trim()) else {
        return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ"));
    };
    let pool = db::pool();
    let src = match sheet_sources::get(pool, id).await {
        Ok(Some(s)) => s,
        Ok(None) => return Ok(SyncPreview::blocked("Không tìm thấy nguồn")),
        Err(e) => return Err(internal(e)),
    };
    if src.kind != "banquet" {
        return Ok(SyncPreview::blocked("Nguồn này không phải lịch Banquet"));
    }
    if !src.is_active {
        return Ok(SyncPreview::blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ."));
    }
    let values = match fetch(&src).await {
        Ok(v) => v,
        Err(SyncError::Blocked(m)) => return Ok(SyncPreview::blocked(m)),
        Err(SyncError::Db(e)) => return Err(internal(e)),
    };
    match run_rows(pool, me.id, &src, values, commit).await {
        Ok(p) => Ok(p),
        Err(SyncError::Blocked(m)) => Ok(SyncPreview::blocked(m)),
        Err(SyncError::Db(e)) => Err(internal(e)),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn br(date: (i32, u32, u32), name: &str) -> BanquetRow {
        BanquetRow {
            date: NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap(),
            time_text: "11:00".into(),
            start_minutes: 660,
            event_name: name.into(),
            hall: String::new(),
            guests: String::new(),
        }
    }

    #[test]
    fn picks_columns_and_skips_blank_rows() {
        // Cột C=2 DATE, D=3 TIME, E=4 SỰ KIỆN, F=5 KHÁCH, G=6 SẢNH -> [DATE, TIME, SỰ KIỆN, SẢNH, KHÁCH]
        let raw = vec![cells(&["", "", "3/1/2026", "11:00", "Tiệc", "80", "Sảnh 1"]), cells(&["x", "y"])];
        let rows = pick_columns(raw);
        assert_eq!(rows, vec![cells(&["3/1/2026", "11:00", "Tiệc", "Sảnh 1", "80"])]);
    }

    #[test]
    fn parse_skips_header_and_reads_vietnamese_dates() {
        let rows = vec![
            cells(&["DATE", "TIME", "SỰ KIỆN", "SẢNH", "KHÁCH"]),
            cells(&["3/1/2026", "18:30 - 22:00", "Tiệc A", "Sảnh 1", "80"]),
        ];
        let parsed = parse_rows(&rows);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].date, NaiveDate::from_ymd_opt(2026, 1, 3).unwrap());
        assert_eq!(parsed[0].start_minutes, 18 * 60 + 30);
        assert_eq!(parsed[0].hall, "Sảnh 1");
    }

    #[test]
    fn plan_counts_new_unchanged_removed() {
        let a = br((2026, 1, 3), "A");
        let b = br((2026, 1, 4), "B");
        let c = br((2026, 1, 5), "C");
        let p = plan(vec![a.clone(), b.clone()], &[a.clone(), c.clone()]);
        assert_eq!(p, BanquetPlan { new: vec![c], removed: vec![b], unchanged: 1 });
    }

    #[test]
    fn plan_treats_duplicates_as_separate_rows() {
        let a = br((2026, 1, 3), "A");
        let p = plan(vec![a.clone()], &[a.clone(), a.clone()]);
        assert_eq!((p.new.len(), p.unchanged, p.removed.len()), (1, 1, 0));
    }
}

/// Tiệc từ hôm nay đến hết `days` ngày (tối đa 14), gộp tuần hiện tại và tuần kế tiếp, sắp theo ngày rồi buổi.
pub async fn upcoming(days: i32) -> Result<Vec<EventSummary>, ServerFnError> {
    let days = i64::from(days.clamp(1, 14));
    let cur = week_view_db(None, None).await?;
    let next = week_view_db(Some(cur.next_week.0), Some(cur.next_week.1)).await?;
    let from = cur.today.clone();
    let to = NaiveDate::parse_from_str(&from, "%Y-%m-%d")
        .map(|d| (d + Duration::days(days)).format("%Y-%m-%d").to_string())
        .map_err(internal)?;
    let mut events: Vec<EventSummary> = cur
        .events
        .into_iter()
        .chain(next.events)
        .filter(|e| e.date >= from && e.date < to)
        .collect();
    events.sort_by(|a, b| a.date.cmp(&b.date).then(a.slot.cmp(&b.slot)).then(a.id.cmp(&b.id)));
    Ok(events)
}
