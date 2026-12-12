//! Lịch sử bảo trì (bảng `maintenance_log_entries`): xem danh sách, thêm tay, xóa dòng tay/file, nhập từ file CSV.
//! Dòng từ Google Sheet do đồng bộ ghi (`sheet_sync`); ba nguồn dùng chung dấu vân tay (ngày, ID, hình thức, nội dung)
//! nên cùng một lần bảo trì nhập từ nhiều nguồn chỉ được lưu một lần.

use std::collections::HashSet;

use chrono::NaiveDate;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::history::{
    DeviceOption, HistoryFilter, HistoryItem, HistoryRows, HistoryStats, ORIGINS, ORIGIN_FILE, ORIGIN_SHEET,
};
use crate::server::auto_plan as plan;
use crate::server::import::csv_util::{is_blank, read_rows};
use crate::server::import::report::{count, issues_json, Issue, Severity, MAX_IMPORT_BYTES};
use crate::server::import::text::{clean, clean_opt, key};
use crate::server::sheet_sync::parse::{
    fingerprint, parse_date, parse_maintenance, plan_maintenance, unknown_ids,
};

#[derive(Debug)]
pub enum HistoryError {
    /// Lý do người dùng cần biết (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for HistoryError {
    fn from(e: sqlx::Error) -> Self {
        HistoryError::Db(e)
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, HistoryError> {
    Err(HistoryError::Invalid(message.into()))
}

fn dmy(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

// ---------------------------------------------------------------------------
// Danh sách
// ---------------------------------------------------------------------------

const FROM_SQL: &str = " FROM maintenance_log_entries l \
    LEFT JOIN equipment e ON upper(e.code) = upper(l.equipment_code) AND e.deleted_at IS NULL \
    LEFT JOIN equipment_groups g ON g.id = e.group_id";

fn period(year: i32, month: i32) -> Option<(NaiveDate, NaiveDate)> {
    if month == 0 {
        return plan::year_bounds(year);
    }
    let first = NaiveDate::from_ymd_opt(year, month as u32, 1)?;
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(year, month as u32 + 1, 1)? };
    Some((first, next.pred_opt()?))
}

fn push_where(qb: &mut QueryBuilder<'_, Postgres>, from: NaiveDate, to: NaiveDate, f: &HistoryFilter) {
    qb.push(" WHERE l.performed_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let group = clean(&f.group);
    if !group.is_empty() {
        qb.push(" AND COALESCE(g.name, l.sheet_group, '') = ").push_bind(group);
    }
    if ORIGINS.contains(&f.origin.as_str()) {
        qb.push(" AND l.origin = ").push_bind(f.origin.clone());
    }
    let search = clean(&f.search);
    if !search.is_empty() {
        let pattern = format!("%{}%", crate::api::equipment::escape_like(&search));
        qb.push(" AND (l.equipment_code ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(e.name, l.sheet_name, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.content, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.performed_by, '') ILIKE ").push_bind(pattern);
        qb.push(")");
    }
}

pub async fn list(pool: &PgPool, year: i32, f: &HistoryFilter, today: NaiveDate) -> Result<HistoryRows, sqlx::Error> {
    let Some((from, to)) = period(year, f.month) else {
        return Ok(HistoryRows { year, today: today.to_string(), items: vec![], total: 0, page: 1, page_size: f.page_size, stats: HistoryStats::default() });
    };

    let page_size = f.page_size.clamp(10, 100);

    // Thống kê và trang dòng là hai truy vấn độc lập: chạy ĐỒNG THỜI (một vòng đi-về tới database thay vì nối tiếp).
    // "Dòng gần nhất của thiết bị" được tính ngay trong truy vấn dòng (truy vấn con theo chỉ mục), không cần lượt thứ ba.
    type Row = (
        String,
        NaiveDate,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        bool,
        Option<i32>,
        bool,
    );
    let fetch_rows = |page: i64| {
        let mut qb = QueryBuilder::<Postgres>::new(
            "SELECT l.id::text, l.performed_on, l.equipment_code, e.name, l.sheet_name, g.name, l.sheet_group, \
                    l.form, l.content, l.performed_by, l.helper, l.note, l.origin, (e.id IS NOT NULL), \
                    e.frequency_months, \
                    COALESCE((SELECT l2.id FROM maintenance_log_entries l2 \
                               WHERE upper(l2.equipment_code) = upper(l.equipment_code) AND l2.performed_on <= ",
        );
        qb.push_bind(today);
        qb.push(
            " ORDER BY l2.performed_on DESC, l2.created_at DESC, l2.id LIMIT 1) = l.id, false)",
        );
        qb.push(FROM_SQL);
        push_where(&mut qb, from, to, f);
        qb.push(" ORDER BY l.performed_on DESC, l.created_at DESC, l.id LIMIT ").push_bind(page_size);
        qb.push(" OFFSET ").push_bind((page - 1) * page_size);
        async move { qb.build_query_as::<Row>().fetch_all(pool).await }
    };
    let mut stats_qb = QueryBuilder::<Postgres>::new(
        "SELECT count(*), count(DISTINCT upper(l.equipment_code)), \
                count(*) FILTER (WHERE l.origin = 'sheet'), count(*) FILTER (WHERE l.origin = 'file'), \
                count(*) FILTER (WHERE l.origin = 'manual'), \
                count(DISTINCT upper(l.equipment_code)) FILTER (WHERE e.id IS NULL)",
    );
    stats_qb.push(FROM_SQL);
    push_where(&mut stats_qb, from, to, f);
    let (s, mut rows) = tokio::try_join!(
        async { stats_qb.build_query_as::<(i64, i64, i64, i64, i64, i64)>().fetch_one(pool).await },
        fetch_rows(f.page.max(1)),
    )?;
    let stats = HistoryStats { entries: s.0, devices: s.1, sheet: s.2, file: s.3, manual: s.4, unknown_devices: s.5 };

    let total_pages = ((stats.entries + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);
    if page != f.page.max(1) {
        // Trang xin vượt quá số trang thật (hiếm): lấy lại đúng trang cuối
        rows = fetch_rows(page).await?;
    }

    let items = rows
        .into_iter()
        .map(|(id, date, code, e_name, s_name, g_name, s_group, form, content, by, helper, note, origin, known, freq, is_latest)| {
            let next = if is_latest { freq.filter(|m| *m > 0).and_then(|months| plan::next_due(date, months)) } else { None };
            HistoryItem {
                deletable: origin != ORIGIN_SHEET,
                future: date > today,
                next_overdue: next.is_some_and(|d| d < today),
                next_due: next.map(dmy).unwrap_or_default(),
                id,
                date: dmy(date),
                code,
                name: e_name.or(s_name).unwrap_or_default(),
                group_name: g_name.or(s_group).unwrap_or_default(),
                form: form.unwrap_or_default(),
                content: content.unwrap_or_default(),
                performed_by: by.unwrap_or_default(),
                helper: helper.unwrap_or_default(),
                note: note.unwrap_or_default(),
                origin,
                known,
            }
        })
        .collect();

    Ok(HistoryRows { year, today: today.to_string(), items, total: stats.entries, page, page_size, stats })
}

pub async fn device_options(pool: &PgPool) -> Result<Vec<DeviceOption>, sqlx::Error> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment WHERE deleted_at IS NULL ORDER BY code").fetch_all(pool).await?;
    Ok(rows.into_iter().map(|(code, name)| DeviceOption { code, name }).collect())
}

// ---------------------------------------------------------------------------
// Thêm tay / xóa
// ---------------------------------------------------------------------------

pub struct NewEntry {
    pub code: String,
    pub date: String,
    pub form: String,
    pub content: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
}

fn limited(label: &str, value: &str, max: usize) -> Result<Option<String>, HistoryError> {
    let v = clean(value);
    if v.chars().count() > max {
        return invalid(format!("{label} quá dài (tối đa {max} ký tự)."));
    }
    Ok(clean_opt(&v))
}

pub async fn add_entry(pool: &PgPool, actor: Uuid, e: NewEntry, today: NaiveDate) -> Result<String, HistoryError> {
    let code = clean(&e.code);
    if code.is_empty() {
        return invalid("Hãy chọn thiết bị (ID).");
    }
    let Some(date) = parse_date(&e.date) else {
        return invalid("Ngày bảo trì không đọc được. Nhập dạng dd/mm/yyyy.");
    };
    if date > today {
        return invalid(format!("Ngày bảo trì ({}) không được sau hôm nay ({}).", dmy(date), dmy(today)));
    }
    let form = limited("Hình thức", &e.form, 100)?;
    let content = limited("Nội dung bảo trì", &e.content, 1000)?;
    let performed_by = limited("Người thực hiện", &e.performed_by, 100)?;
    let helper = limited("Người hỗ trợ", &e.helper, 100)?;
    let note = limited("Ghi chú", &e.note, 500)?;

    let device: Option<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment WHERE deleted_at IS NULL AND upper(code) = upper($1)")
            .bind(&code)
            .fetch_optional(pool)
            .await?;
    let Some((device_code, device_name)) = device else {
        return invalid(format!("Không tìm thấy thiết bị có ID \"{code}\" trong danh sách thiết bị."));
    };

    let fp = format!(
        "{}#1",
        fingerprint(&[
            &date.format("%Y-%m-%d").to_string(),
            &device_code,
            form.as_deref().unwrap_or(""),
            content.as_deref().unwrap_or(""),
        ])
    );
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO maintenance_log_entries \
         (equipment_code, performed_on, form, content, performed_by, helper, note, fingerprint, origin, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'manual', $9) \
         ON CONFLICT (fingerprint) DO NOTHING RETURNING id",
    )
    .bind(&device_code)
    .bind(date)
    .bind(&form)
    .bind(&content)
    .bind(&performed_by)
    .bind(&helper)
    .bind(&note)
    .bind(&fp)
    .bind(actor)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else {
        return invalid("Đã có lần bảo trì giống hệt (cùng ngày, thiết bị, hình thức và nội dung).");
    };
    let summary = format!("Thêm lịch sử bảo trì {device_code} ({device_name}) ngày {}", dmy(date));
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
         VALUES ($1, 'maintenance_log', $2, 'CREATE', $3)",
    )
    .bind(actor)
    .bind(id)
    .bind(&summary)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(format!("Đã thêm lần bảo trì {device_code} ngày {}.", dmy(date)))
}

pub async fn delete_entry(pool: &PgPool, actor: Uuid, id: &str) -> Result<String, HistoryError> {
    let Ok(uuid) = Uuid::parse_str(id.trim()) else {
        return invalid("Mã dòng không hợp lệ.");
    };
    let mut tx = pool.begin().await?;
    let row: Option<(String, NaiveDate, String)> = sqlx::query_as(
        "SELECT equipment_code, performed_on, origin FROM maintenance_log_entries WHERE id = $1 FOR UPDATE",
    )
    .bind(uuid)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((code, date, origin)) = row else {
        return invalid("Không tìm thấy dòng này (có thể đã bị xóa).");
    };
    if origin == ORIGIN_SHEET {
        return invalid("Dòng đồng bộ từ Google Sheet không xóa ở đây, vì lần đồng bộ sau sẽ thêm lại. Hãy sửa trong Google Sheet.");
    }
    sqlx::query("DELETE FROM maintenance_log_entries WHERE id = $1").bind(uuid).execute(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
         VALUES ($1, 'maintenance_log', $2, 'DELETE', $3)",
    )
    .bind(actor)
    .bind(uuid)
    .bind(format!("Xóa lịch sử bảo trì {code} ngày {}", dmy(date)))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(format!("Đã xóa lần bảo trì {code} ngày {}.", dmy(date)))
}

// ---------------------------------------------------------------------------
// Nhập từ file CSV (dự phòng)
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct ImportReport {
    pub total_rows: usize,
    pub blank_rows: usize,
    /// Dòng sẽ được thêm (xem trước) hoặc đã thêm (nhập thật).
    pub new_rows: usize,
    /// Dòng đã có sẵn (giống hệt, kể cả từ Google Sheet) nên bỏ qua.
    pub existing_rows: usize,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<Issue>,
    /// Lý do không thể nhập (nếu có).
    pub blocked: Option<String>,
}

impl ImportReport {
    fn blocked(message: impl Into<String>) -> Self {
        Self { blocked: Some(message.into()), ..Default::default() }
    }
}

/// Đọc file CSV (cùng tên cột với sheet Lịch sử bảo trì) và thêm các dòng chưa có. `commit = false`: chạy thử rồi hoàn tác.
pub async fn import_file(
    pool: &PgPool,
    actor: Uuid,
    file_name: &str,
    text: &str,
    today: NaiveDate,
    commit: bool,
) -> Result<ImportReport, sqlx::Error> {
    if text.len() > MAX_IMPORT_BYTES {
        return Ok(ImportReport::blocked("File quá lớn. Hãy chia nhỏ file rồi nhập từng phần."));
    }
    let rows = match read_rows(text.as_bytes()) {
        Ok(r) => r,
        Err(m) => return Ok(ImportReport::blocked(m)),
    };
    let Some(header_index) = rows.iter().position(|r| !is_blank(r)) else {
        return Ok(ImportReport::blocked("File trống."));
    };
    let mut parsed = match parse_maintenance(&rows, header_index as i32 + 1) {
        Ok(p) => p,
        Err(m) => return Ok(ImportReport::blocked(m)),
    };

    // Ngày sau hôm nay chưa phải là "đã bảo trì": không nhập
    let mut issues = std::mem::take(&mut parsed.issues);
    let mut valid = Vec::with_capacity(parsed.rows.len());
    for r in parsed.rows {
        if r.date > today {
            issues.push(Issue::error(
                r.line,
                format!("ngày bảo trì ở tương lai ({}): dòng này không được nhập", dmy(r.date)),
            ));
        } else {
            valid.push(r);
        }
    }
    let mut report = ImportReport { total_rows: parsed.total_rows, blank_rows: parsed.blank_rows, ..Default::default() };
    if valid.is_empty() {
        report.errors = count(&issues, Severity::Error);
        report.warnings = count(&issues, Severity::Warning);
        report.issues = issues;
        report.blocked = Some("Không có dòng hợp lệ nào để nhập. Xem lỗi từng dòng bên dưới.".to_string());
        return Ok(report);
    }

    let mut tx = pool.begin().await?;
    let fps: Vec<String> = valid.iter().map(|r| r.fingerprint.clone()).collect();
    let existing: Vec<(String,)> =
        sqlx::query_as("SELECT fingerprint FROM maintenance_log_entries WHERE fingerprint = ANY($1)")
            .bind(&fps)
            .fetch_all(&mut *tx)
            .await?;
    let existing: HashSet<String> = existing.into_iter().map(|(f,)| f).collect();
    let plan = plan_maintenance(&existing, &valid);

    let mut inserted: u64 = 0;
    for chunk in plan.inserts.chunks(500) {
        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
            "INSERT INTO maintenance_log_entries \
             (equipment_code, performed_on, sheet_group, sheet_type, sheet_name, sheet_location, \
              form, content, image_ref, performed_by, helper, note, fingerprint, origin, created_by) ",
        );
        qb.push_values(chunk.iter().map(|&i| &valid[i]), |mut b, r| {
            b.push_bind(r.code.clone())
                .push_bind(r.date)
                .push_bind(r.group.clone())
                .push_bind(r.type_label.clone())
                .push_bind(r.name.clone())
                .push_bind(r.location.clone())
                .push_bind(r.form.clone())
                .push_bind(r.content.clone())
                .push_bind(r.image.clone())
                .push_bind(r.performed_by.clone())
                .push_bind(r.helper.clone())
                .push_bind(r.note.clone())
                .push_bind(r.fingerprint.clone())
                .push_bind(ORIGIN_FILE)
                .push_bind(actor);
        });
        qb.push(" ON CONFLICT (fingerprint) DO NOTHING");
        inserted += qb.build().execute(&mut *tx).await?.rows_affected();
    }

    // ID chưa có trong danh sách thiết bị: vẫn nhập, tự khớp khi thiết bị được thêm sau
    let known: Vec<(String,)> =
        sqlx::query_as("SELECT code FROM equipment WHERE deleted_at IS NULL").fetch_all(&mut *tx).await?;
    let known: HashSet<String> = known.into_iter().map(|(c,)| key(&c)).collect();
    for u in unknown_ids(&known, valid.iter().map(|r| (r.code.as_str(), r.name.as_deref(), r.location.as_deref()))) {
        let line = valid.iter().find(|r| key(&r.code) == key(&u.code)).map(|r| r.line).unwrap_or(0);
        issues.push(Issue::warning(
            line,
            format!(
                "ID \"{}\" chưa có trong danh sách thiết bị ({} dòng). Vẫn nhập, sẽ tự khớp khi thiết bị được thêm.",
                u.code, u.rows
            ),
        ));
    }

    report.new_rows = inserted as usize;
    report.existing_rows = plan.unchanged;
    report.errors = count(&issues, Severity::Error);
    report.warnings = count(&issues, Severity::Warning);

    if commit {
        let log_id: Uuid = sqlx::query_scalar(
            "INSERT INTO import_logs \
                 (user_id, kind, file_name, plan_year, status, total_rows, inserted_rows, updated_rows, skipped_rows, error_rows, issues) \
             VALUES ($1, 'HISTORY', $2, NULL, 'COMMITTED', $3, $4, 0, $5, $6, $7) RETURNING id",
        )
        .bind(actor)
        .bind(file_name)
        .bind(report.total_rows as i32)
        .bind(report.new_rows as i32)
        .bind(report.existing_rows as i32)
        .bind(report.errors as i32)
        .bind(issues_json(&issues))
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) \
             VALUES ($1, 'import_log', $2, 'IMPORT', $3, $4)",
        )
        .bind(actor)
        .bind(log_id)
        .bind(format!(
            "Nhập lịch sử bảo trì từ file «{file_name}»: thêm {}, đã có {}, lỗi {}",
            report.new_rows, report.existing_rows, report.errors
        ))
        .bind(serde_json::json!({ "inserted": report.new_rows, "existing": report.existing_rows, "errors": report.errors }))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    report.issues = issues;
    Ok(report)
}

/// Hoạt động gần đây (nhật ký thay đổi dữ liệu): trang chủ và Tổng quan dùng chung.
/// Sự kiện tài khoản (entity_type = 'user') là thông tin quản trị nên không hiện ở đây.
pub async fn recent_activity(pool: &PgPool) -> Result<Vec<crate::api::dashboard::RecentItem>, sqlx::Error> {
    let rows: Vec<(Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT h.summary, \
                to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
         WHERE h.entity_type <> 'user' \
         ORDER BY h.created_at DESC LIMIT 6",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(summary, when, who)| crate::api::dashboard::RecentItem { summary, when, who })
        .collect())
}
