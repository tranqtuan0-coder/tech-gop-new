//! Kế hoạch bảo trì TỰ ĐỘNG. Không lưu gì: mỗi lần xem tính lại từ
//!
//! 1. tần suất bảo trì của thiết bị (`equipment.frequency_months`; "Không áp dụng"/"Chưa đặt" là NULL nên bị bỏ qua),
//! 2. các ngày đã bảo trì trong Lịch sử bảo trì (`maintenance_log_entries`, khớp thiết bị theo ID không phân biệt hoa thường).
//!
//! Quy tắc (do người dùng quyết định):
//! - Kỳ đến hạn = ngày bảo trì GẦN NHẤT + k × tần suất (k = 1, 2, 3...). Ví dụ gần nhất 01/01/2026, tần suất 6 tháng
//!   thì đến hạn 01/07/2026, rồi 01/01/2027... Mỗi kỳ cộng thẳng từ ngày gần nhất (không cộng dồn từng bước)
//!   để ngày không bị lệch khi gặp cuối tháng.
//! - Ô (tháng hoặc tuần) mà Lịch sử bảo trì đã có ngày bảo trì thì hiện NGÀY ĐÓ; chưa có thì hiện "X" nếu có kỳ đến hạn
//!   rơi vào ô; còn lại để trống.
//! - Kỳ đến hạn cũ hơn ngày gần nhất không được dựng lại (không có căn cứ), nên chỉ lần bảo trì thật mới hiện trong quá khứ.
//! - Thiết bị có tần suất nhưng chưa có dòng nào trong Lịch sử: không lên lịch (không có ngày gần nhất để cộng).
//! - "Quá hạn" = ngày dự kiến nhỏ hơn hôm nay (đúng hôm nay vẫn chưa quá hạn).

use std::collections::HashMap;

use chrono::{Datelike, Months, NaiveDate};
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::plan::{normalize_status, PlanCell, PlanStats, STATUS_NO_HISTORY, STATUS_OVERDUE, STATUS_PENDING};
use crate::server::weeks::WeekInfo;

/// Số kỳ tối đa dò cho một thiết bị (chặn vòng lặp vô hạn; 1 tháng × 1200 = 100 năm).
const MAX_STEPS: u32 = 1200;

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: String,
    pub code: String,
    pub name: String,
    pub group_name: String,
    pub frequency_label: String,
    /// Luôn > 0 (thiết bị không có tần suất không được nạp).
    pub frequency_months: i32,
    /// Ngày bảo trì gần nhất trong TOÀN BỘ Lịch sử (không chỉ trong kỳ xem).
    pub last: Option<NaiveDate>,
    /// Các ngày đã bảo trì nằm trong kỳ xem: sắp xếp, không trùng.
    pub dates: Vec<NaiveDate>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Computed {
    pub device: Device,
    pub cells: Vec<PlanCell>,
}

/// dd/mm/yyyy
pub fn fmt_full(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// dd/mm
pub fn fmt_short(d: NaiveDate) -> String {
    d.format("%d/%m").to_string()
}

/// Ngày đến hạn đầu tiên sau lần bảo trì gần nhất: gần nhất + 1 × tần suất.
pub fn next_due(last: NaiveDate, frequency_months: i32) -> Option<NaiveDate> {
    if frequency_months <= 0 {
        return None;
    }
    last.checked_add_months(Months::new(frequency_months as u32))
}

/// Các ngày đến hạn (gần nhất + k × tần suất, k ≥ 1) nằm trong [from, to].
pub fn due_dates(last: NaiveDate, frequency_months: i32, from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    if frequency_months <= 0 {
        return out;
    }
    for k in 1..=MAX_STEPS {
        let Some(d) = last.checked_add_months(Months::new(frequency_months as u32 * k)) else {
            break;
        };
        if d > to {
            break;
        }
        if d >= from {
            out.push(d);
        }
    }
    out
}

/// Tính các ô cho một thiết bị. `ranges` là các khoảng [đầu, cuối] liên tiếp, đã sắp xếp (12 tháng hoặc các tuần của tháng).
pub fn compute_cells(device: &Device, ranges: &[(NaiveDate, NaiveDate)], today: NaiveDate) -> Vec<PlanCell> {
    let (Some(first), Some(last_range)) = (ranges.first(), ranges.last()) else {
        return Vec::new();
    };
    let dues = match device.last {
        Some(l) => due_dates(l, device.frequency_months, first.0, last_range.1),
        None => Vec::new(),
    };
    ranges
        .iter()
        .map(|(start, end)| {
            let done: Vec<NaiveDate> = device
                .dates
                .iter()
                .copied()
                .filter(|d| d >= start && d <= end)
                .collect();
            if let Some(latest) = done.last() {
                let tip = if done.len() == 1 {
                    format!("Đã bảo trì ngày {}", fmt_full(*latest))
                } else {
                    format!(
                        "Đã bảo trì {} lần: {}",
                        done.len(),
                        done.iter().map(|d| fmt_full(*d)).collect::<Vec<_>>().join(", ")
                    )
                };
                return PlanCell::Done { label: fmt_short(*latest), tip };
            }
            match dues.iter().find(|d| *d >= start && *d <= end) {
                Some(due) => PlanCell::Due {
                    overdue: *due < today,
                    tip: if *due < today {
                        format!("Quá hạn, dự kiến {}, chưa thực hiện", fmt_full(*due))
                    } else {
                        format!("Dự kiến {}, chưa thực hiện", fmt_full(*due))
                    },
                },
                None => PlanCell::Empty,
            }
        })
        .collect()
}

/// Các ngày đến hạn đã qua (trước `today`) mà kỳ chứa ngày đó chưa có bản ghi thực hiện, theo thứ tự thời gian.
/// Đúng các ô `PlanCell::Due { overdue: true }` của `compute_cells` (một ngày cho mỗi ô).
pub fn overdue_dues(device: &Device, ranges: &[(NaiveDate, NaiveDate)], today: NaiveDate) -> Vec<NaiveDate> {
    let (Some(first), Some(last_range), Some(last)) = (ranges.first(), ranges.last(), device.last) else {
        return Vec::new();
    };
    let dues = due_dates(last, device.frequency_months, first.0, last_range.1);
    ranges
        .iter()
        .filter(|(start, end)| !device.dates.iter().any(|d| d >= start && d <= end))
        .filter_map(|(start, end)| dues.iter().find(|d| *d >= start && *d <= end).copied())
        .filter(|due| *due < today)
        .collect()
}

pub fn compute(devices: Vec<Device>, ranges: &[(NaiveDate, NaiveDate)], today: NaiveDate) -> Vec<Computed> {
    devices
        .into_iter()
        .map(|device| {
            let cells = compute_cells(&device, ranges, today);
            Computed { device, cells }
        })
        .collect()
}

/// 12 khoảng tháng của một năm.
pub fn month_ranges(year: i32) -> Vec<(NaiveDate, NaiveDate)> {
    (1..=12u32)
        .filter_map(|m| {
            let start = NaiveDate::from_ymd_opt(year, m, 1)?;
            let next = if m == 12 {
                NaiveDate::from_ymd_opt(year + 1, 1, 1)?
            } else {
                NaiveDate::from_ymd_opt(year, m + 1, 1)?
            };
            Some((start, next.pred_opt()?))
        })
        .collect()
}

/// Khoảng ngày của từng tuần, CẮT theo ranh giới tháng đang xem: tuần vắt qua hai tháng chỉ tính phần ngày
/// thuộc tháng này, nên một ngày luôn hiện đúng tháng của nó (02/01/2027 chỉ nằm ở tháng 1, không nhảy sang tháng 12).
pub fn week_ranges(weeks: &[WeekInfo], year: i32, month: u32) -> Vec<(NaiveDate, NaiveDate)> {
    let first = NaiveDate::from_ymd_opt(year, month, 1);
    let last = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) }
        .and_then(|d| d.pred_opt());
    weeks
        .iter()
        .map(|w| match (first, last) {
            (Some(f), Some(l)) => (w.start.max(f), w.end.min(l)),
            _ => (w.start, w.end),
        })
        .collect()
}

/// Thiết bị có khớp bộ lọc trạng thái không.
pub fn matches_status(c: &Computed, status: &str) -> bool {
    match normalize_status(status) {
        STATUS_PENDING => c.cells.iter().any(|x| matches!(x, PlanCell::Due { .. })),
        STATUS_OVERDUE => c.cells.iter().any(|x| matches!(x, PlanCell::Due { overdue: true, .. })),
        STATUS_NO_HISTORY => c.device.last.is_none(),
        _ => true,
    }
}

pub fn stats(items: &[Computed]) -> PlanStats {
    let mut s = PlanStats { devices_with_frequency: items.len() as i64, ..Default::default() };
    for c in items {
        if c.device.last.is_none() {
            s.no_history += 1;
        }
        let mut any = false;
        for cell in &c.cells {
            match cell {
                PlanCell::Empty => {}
                PlanCell::Done { .. } => {
                    s.done += 1;
                    any = true;
                }
                PlanCell::Due { overdue, .. } => {
                    s.pending += 1;
                    if *overdue {
                        s.overdue += 1;
                    }
                    any = true;
                }
            }
        }
        if any {
            s.devices_in_period += 1;
        }
    }
    s
}

/// Số thiết bị có ô không trống ở từng vị trí (dùng cho biểu đồ cột "theo tháng").
pub fn devices_per_cell(items: &[Computed], cell_count: usize) -> Vec<i64> {
    let mut v = vec![0i64; cell_count];
    for c in items {
        for (i, cell) in c.cells.iter().enumerate().take(cell_count) {
            if !cell.is_empty() {
                v[i] += 1;
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------
// Nạp dữ liệu
// ---------------------------------------------------------------------------

// Mọi dòng Lịch sử bảo trì có ngày đều được tính là đã bảo trì (kể cả ngày sau hôm nay, theo yêu cầu của người dùng):
// không lọc theo "hôm nay" ở các truy vấn dưới đây.

/// Thiết bị đang quản lý CÓ tần suất bảo trì (và khớp tìm kiếm/nhóm), kèm ngày bảo trì gần nhất
/// và các ngày bảo trì trong [from, to].
pub async fn load_devices(
    pool: &PgPool,
    search: &str,
    group: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<Vec<Device>, sqlx::Error> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT e.id::text, e.code, e.name, g.name, e.frequency_label, e.frequency_months, \
                (SELECT max(l.performed_on) FROM maintenance_log_entries l \
                  WHERE upper(l.equipment_code) = upper(e.code)) \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL AND e.frequency_months > 0",
    );
    crate::api::monthly::push_search_group(&mut qb, search, group);
    qb.push(" ORDER BY e.code");
    type Row = (String, String, String, String, String, i32, Option<NaiveDate>);
    // Hai truy vấn độc lập: chạy ĐỒNG THỜI (hai kết nối của pool) để chỉ mất một vòng đi-về tới database thay vì hai.
    let (rows, dated): (Vec<Row>, Vec<(String, NaiveDate)>) = tokio::try_join!(
        qb.build_query_as::<Row>().fetch_all(pool),
        sqlx::query_as(
            "SELECT upper(equipment_code), performed_on FROM maintenance_log_entries \
             WHERE performed_on BETWEEN $1 AND $2 \
             GROUP BY 1, 2 ORDER BY 1, 2",
        )
        .bind(from)
        .bind(to)
        .fetch_all(pool)
    )?;
    let mut by_code: HashMap<String, Vec<NaiveDate>> = HashMap::new();
    for (code, d) in dated {
        by_code.entry(code).or_default().push(d);
    }

    Ok(rows
        .into_iter()
        .map(|(id, code, name, group_name, frequency_label, frequency_months, last)| {
            let dates = by_code.get(&code.to_uppercase()).cloned().unwrap_or_default();
            Device { id, code, name, group_name, frequency_label, frequency_months, last, dates }
        })
        .collect())
}

/// Một thiết bị theo mã (không phân biệt hoa thường), chỉ khi có tần suất bảo trì.
pub async fn load_one(pool: &PgPool, code: &str, from: NaiveDate, to: NaiveDate) -> Result<Option<Device>, sqlx::Error> {
    type Row = (String, String, String, String, String, i32, Option<NaiveDate>);
    let row: Option<Row> = sqlx::query_as(
        "SELECT e.id::text, e.code, e.name, g.name, e.frequency_label, e.frequency_months, \
                (SELECT max(l.performed_on) FROM maintenance_log_entries l \
                  WHERE upper(l.equipment_code) = upper(e.code)) \
         FROM equipment e JOIN equipment_groups g ON g.id = e.group_id \
         WHERE e.deleted_at IS NULL AND e.frequency_months > 0 AND upper(e.code) = upper($1)",
    )
    .bind(code)
    .fetch_optional(pool)
    .await?;
    let Some((id, code, name, group_name, frequency_label, frequency_months, last)) = row else {
        return Ok(None);
    };
    let dates: Vec<NaiveDate> = sqlx::query_scalar(
        "SELECT DISTINCT performed_on FROM maintenance_log_entries \
         WHERE upper(equipment_code) = upper($1) AND performed_on BETWEEN $2 AND $3 \
         ORDER BY 1",
    )
    .bind(&code)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(Some(Device { id, code, name, group_name, frequency_label, frequency_months, last, dates }))
}

/// Hôm nay theo giờ Việt Nam (UTC+7, không có giờ mùa hè). Tính ngay trên server ứng dụng, KHÔNG hỏi database:
/// trước đây mỗi lần là một vòng đi-về tới database ở xa chỉ để biết ngày.
pub async fn today(_pool: &PgPool) -> Result<NaiveDate, sqlx::Error> {
    Ok(today_vn())
}

pub fn today_vn() -> NaiveDate {
    let vn = chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7 hợp lệ");
    chrono::Utc::now().with_timezone(&vn).date_naive()
}

/// Ngày đầu và cuối của năm.
pub fn year_bounds(year: i32) -> Option<(NaiveDate, NaiveDate)> {
    Some((NaiveDate::from_ymd_opt(year, 1, 1)?, NaiveDate::from_ymd_opt(year, 12, 31)?))
}

/// Nhãn tháng 1..=12 (dùng trong test và chú thích).
pub fn month_of(d: NaiveDate) -> u32 {
    d.month()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn dev(freq: i32, last: Option<NaiveDate>, dates: &[NaiveDate]) -> Device {
        Device {
            id: "1".into(),
            code: "A0001".into(),
            name: "Thiết bị".into(),
            group_name: "Điện".into(),
            frequency_label: format!("{freq} tháng"),
            frequency_months: freq,
            last,
            dates: dates.to_vec(),
        }
    }

    #[test]
    fn example_from_the_user_first_of_january_plus_six_months() {
        // "ngày bảo trì gần nhất là 1/1/2026, tần suất 6 tháng thì lịch bảo trì rơi vào 1/7/2026"
        assert_eq!(next_due(d(2026, 1, 1), 6), Some(d(2026, 7, 1)));
        assert_eq!(due_dates(d(2026, 1, 1), 6, d(2026, 1, 1), d(2027, 12, 31)), vec![d(2026, 7, 1), d(2027, 1, 1), d(2027, 7, 1)]);
    }

    #[test]
    fn due_dates_do_not_drift_at_month_end() {
        // 31/01 + 1 tháng = 28/02, nhưng 31/01 + 2 tháng phải là 31/03 (không phải 28/03)
        let v = due_dates(d(2026, 1, 31), 1, d(2026, 2, 1), d(2026, 4, 30));
        assert_eq!(v, vec![d(2026, 2, 28), d(2026, 3, 31), d(2026, 4, 30)]);
    }

    #[test]
    fn due_dates_stay_inside_window_and_after_last() {
        // Không dựng lại kỳ trước ngày gần nhất
        assert!(due_dates(d(2026, 6, 3), 6, d(2026, 1, 1), d(2026, 6, 30)).is_empty());
        assert_eq!(due_dates(d(2026, 6, 3), 6, d(2026, 1, 1), d(2026, 12, 31)), vec![d(2026, 12, 3)]);
        assert!(due_dates(d(2026, 6, 3), 0, d(2026, 1, 1), d(2026, 12, 31)).is_empty());
    }

    #[test]
    fn year_cells_show_dates_x_and_overdue() {
        let today = d(2026, 12, 12);
        // Bảo trì 1 tháng: đã làm T1..T11, tháng 12 đến kỳ 14/12 (chưa quá hạn)
        let dates: Vec<NaiveDate> = (1..=11).map(|m| d(2026, m, 9)).collect();
        let cells = compute_cells(&dev(1, Some(d(2026, 11, 14)), &dates), &month_ranges(2026), today);
        assert!(matches!(&cells[0], PlanCell::Done { label, .. } if label == "09/01"));
        assert!(matches!(&cells[10], PlanCell::Done { .. }));
        assert!(matches!(&cells[11], PlanCell::Due { overdue: false, .. }));

        // 6 tháng, gần nhất 03/06/2026: T6 hiện ngày, kỳ 03/12 đã quá hạn
        let cells = compute_cells(&dev(6, Some(d(2026, 6, 3)), &[d(2026, 6, 3)]), &month_ranges(2026), today);
        assert!(matches!(&cells[5], PlanCell::Done { label, .. } if label == "03/06"));
        assert!(matches!(&cells[11], PlanCell::Due { overdue: true, .. }));
        assert!(cells[..5].iter().all(|c| c.is_empty()));
    }

    #[test]
    fn overdue_chain_marks_every_missed_period() {
        // 3 tháng, gần nhất 03/06/2025, không làm gì từ đó: 03/03, 03/06, 03/09, 03/12 của 2026 đều X quá hạn
        let today = d(2026, 12, 12);
        let cells = compute_cells(&dev(3, Some(d(2025, 6, 3)), &[]), &month_ranges(2026), today);
        let due_months: Vec<usize> = cells
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c, PlanCell::Due { overdue: true, .. }))
            .map(|(i, _)| i + 1)
            .collect();
        assert_eq!(due_months, vec![3, 6, 9, 12]);
    }

    #[test]
    fn actual_date_replaces_x_in_the_same_cell() {
        // Kỳ 15/05 nhưng thực tế làm 20/05: ô tháng 5 hiện ngày 20/05, không hiện X
        let today = d(2026, 12, 12);
        let device = dev(12, Some(d(2025, 5, 15)), &[d(2026, 5, 20)]);
        let cells = compute_cells(&device, &month_ranges(2026), today);
        assert!(matches!(&cells[4], PlanCell::Done { label, .. } if label == "20/05"));
    }

    #[test]
    fn row_dated_after_today_counts_as_done() {
        // Người dùng nhập 13/12/2026 khi hôm nay là 12/12/2026: ô T12 là "đã thực hiện", không phải X
        let today = d(2026, 12, 12);
        let device = dev(1, Some(d(2026, 12, 13)), &[d(2026, 12, 13)]);
        let cells = compute_cells(&device, &month_ranges(2026), today);
        assert!(matches!(&cells[11], PlanCell::Done { label, .. } if label == "13/12"));
    }

    #[test]
    fn overdue_dues_match_overdue_cells() {
        let today = d(2026, 12, 12);
        // 3 tháng/lần từ 03/06/2025: đến hạn 03/09/2025, 03/12/2025, 03/03, 03/06, 03/09, 03/12/2026, chưa làm gì trong 2026
        let device = dev(3, Some(d(2025, 6, 3)), &[]);
        let ranges = month_ranges(2026);
        let dues = overdue_dues(&device, &ranges, today);
        assert_eq!(dues, vec![d(2026, 3, 3), d(2026, 6, 3), d(2026, 9, 3), d(2026, 12, 3)]);
        let cells = compute_cells(&device, &ranges, today);
        assert_eq!(cells.iter().filter(|c| matches!(c, PlanCell::Due { overdue: true, .. })).count(), dues.len());
        // Có thực hiện trong tháng 6 thì kỳ 03/06 không còn quá hạn
        let device = dev(3, Some(d(2025, 6, 3)), &[d(2026, 6, 20)]);
        let after = overdue_dues(&device, &ranges, today);
        assert!(!after.contains(&d(2026, 6, 3)));
        // Đến hạn đúng hôm nay chưa tính là quá hạn
        let t = d(2026, 12, 3);
        assert!(overdue_dues(&dev(3, Some(d(2025, 6, 3)), &[]), &ranges, t).iter().all(|x| *x < t));
        // Chưa có lịch sử: không có gì để tính
        assert!(overdue_dues(&dev(3, None, &[]), &ranges, today).is_empty());
    }

    #[test]
    fn due_today_is_not_overdue_yet() {
        let today = d(2026, 12, 14);
        let cells = compute_cells(&dev(1, Some(d(2026, 11, 14)), &[]), &month_ranges(2026), today);
        assert!(matches!(&cells[11], PlanCell::Due { overdue: false, .. }));
        let cells = compute_cells(&dev(1, Some(d(2026, 11, 14)), &[]), &month_ranges(2026), d(2026, 12, 15));
        assert!(matches!(&cells[11], PlanCell::Due { overdue: true, .. }));
    }

    #[test]
    fn no_history_means_nothing_is_scheduled() {
        let cells = compute_cells(&dev(6, None, &[]), &month_ranges(2026), d(2026, 12, 12));
        assert_eq!(cells.len(), 12);
        assert!(cells.iter().all(|c| c.is_empty()));
    }

    #[test]
    fn several_dates_in_one_cell_show_the_latest() {
        let device = dev(1, Some(d(2026, 3, 20)), &[d(2026, 3, 5), d(2026, 3, 20)]);
        let cells = compute_cells(&device, &month_ranges(2026), d(2026, 12, 12));
        match &cells[2] {
            PlanCell::Done { label, tip } => {
                assert_eq!(label, "20/03");
                assert!(tip.contains("05/03/2026") && tip.contains("20/03/2026") && tip.contains("2 lần"));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn week_cells_follow_iso_weeks() {
        // Tháng 12/2026 có các tuần 49..53; kỳ đến hạn 14/12/2026 (thứ Hai) phải rơi đúng một tuần
        let weeks = crate::server::weeks::weeks_in_month(2026, 12);
        let ranges = week_ranges(&weeks, 2026, 12);
        let device = dev(1, Some(d(2026, 11, 14)), &[]);
        let cells = compute_cells(&device, &ranges, d(2026, 12, 12));
        let idx = weeks.iter().position(|w| w.start <= d(2026, 12, 14) && d(2026, 12, 14) <= w.end).unwrap();
        assert!(matches!(&cells[idx], PlanCell::Due { overdue: false, .. }));
        assert_eq!(cells.iter().filter(|c| !c.is_empty()).count(), 1);
    }

    #[test]
    fn week_cells_are_clipped_to_the_month() {
        // Kỳ đến hạn 02/01/2027 (tuần 53/2026): chỉ hiện ở tháng 1/2027, KHÔNG hiện ở tháng 12/2026
        let device = dev(6, Some(d(2026, 7, 2)), &[]);
        let dec = crate::server::weeks::weeks_in_month(2026, 12);
        let cells = compute_cells(&device, &week_ranges(&dec, 2026, 12), d(2026, 12, 12));
        assert!(cells.iter().all(|c| c.is_empty()));
        let jan = crate::server::weeks::weeks_in_month(2027, 1);
        let ranges = week_ranges(&jan, 2027, 1);
        assert_eq!(ranges[0], (d(2027, 1, 1), d(2027, 1, 3)));
        let cells = compute_cells(&device, &ranges, d(2026, 12, 12));
        assert!(matches!(&cells[0], PlanCell::Due { overdue: false, .. }));
        assert_eq!(cells.iter().filter(|c| !c.is_empty()).count(), 1);
    }

    #[test]
    fn stats_and_status_filter() {
        let today = d(2026, 12, 12);
        let a = compute(
            vec![
                dev(1, Some(d(2026, 11, 14)), &[d(2026, 11, 14)]), // T11 Done, T12 Due (chưa quá hạn)
                dev(6, Some(d(2026, 6, 3)), &[d(2026, 6, 3)]),     // T6 Done, T12 Due quá hạn
                dev(6, None, &[]),                                  // chưa có lịch sử
            ],
            &month_ranges(2026),
            today,
        );
        let s = stats(&a);
        assert_eq!(s.devices_with_frequency, 3);
        assert_eq!(s.no_history, 1);
        assert_eq!(s.devices_in_period, 2);
        assert_eq!(s.done, 2);
        assert_eq!(s.pending, 2);
        assert_eq!(s.overdue, 1);
        assert_eq!(s.total(), 4);
        assert_eq!(a.iter().filter(|c| matches_status(c, "pending")).count(), 2);
        assert_eq!(a.iter().filter(|c| matches_status(c, "overdue")).count(), 1);
        assert_eq!(a.iter().filter(|c| matches_status(c, "no_history")).count(), 1);
        assert_eq!(a.iter().filter(|c| matches_status(c, "")).count(), 3);
        assert_eq!(devices_per_cell(&a, 12)[11], 2);
    }

    #[test]
    fn month_ranges_cover_the_year() {
        let r = month_ranges(2026);
        assert_eq!(r.len(), 12);
        assert_eq!(r[0], (d(2026, 1, 1), d(2026, 1, 31)));
        assert_eq!(r[1].1, d(2026, 2, 28));
        assert_eq!(r[11], (d(2026, 12, 1), d(2026, 12, 31)));
        assert_eq!(month_of(r[5].0), 6);
        assert_eq!(year_bounds(2026), Some((d(2026, 1, 1), d(2026, 12, 31))));
    }
}
