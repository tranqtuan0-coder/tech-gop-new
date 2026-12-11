//! TASK-105: server function đồng bộ Google Sheet -> ứng dụng (chỉ ADMIN),
//! và hai hàm đọc dữ liệu đã đồng bộ (Sửa chữa, lịch sử bảo trì của một thiết bị).

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::import::IssueDto;

/// Số mục tối đa của mỗi danh sách trong bản xem trước (phần còn lại chỉ hiện số lượng).
pub const MAX_LIST: usize = 200;

/// Một cột đã ghép theo tên tiêu đề. `letter` rỗng = không thấy cột này trong sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncColumn {
    pub expected: String,
    pub letter: String,
    pub header: String,
}

/// Cột trong sheet mà ứng dụng chưa có chỗ lưu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncUnsaved {
    pub letter: String,
    pub header: String,
    /// Số dòng có dữ liệu ở cột này.
    pub filled: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncLine {
    pub code: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncChange {
    pub code: String,
    /// Tên các trường đổi, ví dụ "tên, vị trí".
    pub fields: String,
    /// Chi tiết trước -> sau.
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncUnknown {
    pub code: String,
    pub name: String,
    pub location: String,
    pub rows: usize,
}

/// Kết quả xem trước (chạy thử rồi hoàn tác) hoặc kết quả đồng bộ thật (`committed = true`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncPreview {
    /// false = không đồng bộ được; `message` nói lý do.
    pub ok: bool,
    pub message: String,
    pub committed: bool,
    /// "equipment" | "maintenance_log" | "repair_log"
    pub kind: String,
    pub label: String,
    /// Số dòng có dữ liệu trong sheet (không tính dòng trống).
    pub total_rows: usize,
    pub blank_rows: usize,
    pub new_rows: usize,
    pub updated_rows: usize,
    pub unchanged_rows: usize,
    /// Số dòng bị bỏ qua vì lỗi (mỗi lỗi nằm trong `issues`).
    pub error_rows: usize,
    pub columns: Vec<SyncColumn>,
    pub unsaved_columns: Vec<SyncUnsaved>,
    pub new_items: Vec<SyncLine>,
    pub changes: Vec<SyncChange>,
    pub unknown_ids: Vec<SyncUnknown>,
    pub unknown_total: usize,
    /// Thiết bị có trong ứng dụng nhưng không có trong sheet (giữ nguyên, chỉ liệt kê).
    pub not_in_sheet: Vec<String>,
    pub not_in_sheet_total: usize,
    pub issues: Vec<IssueDto>,
    pub issues_truncated: bool,
}

impl SyncPreview {
    pub fn blocked(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepairItem {
    pub id: String,
    pub recorded_on: String,
    pub started_on: String,
    pub completed_on: String,
    /// Có thể trống: sự cố không gắn với thiết bị nào.
    pub code: String,
    /// Tên thiết bị, hoặc mô tả sự cố khi không có ID.
    pub title: String,
    pub location: String,
    pub status: String,
    pub cause: String,
    pub solution: String,
    pub status_after: String,
    pub entered_by: String,
    pub helper: String,
    pub note: String,
    /// ID đã có trong danh sách thiết bị.
    pub known: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceLogItem {
    pub date: String,
    pub form: String,
    pub content: String,
    pub image_ref: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
async fn run_sync(actor: sqlx::types::Uuid, source_id: String, commit: bool) -> Result<SyncPreview, ServerFnError> {
    use crate::server::db;
    use crate::server::sheet_sync::db::{run, SyncError};

    let id = match sqlx::types::Uuid::parse_str(source_id.trim()) {
        Ok(v) => v,
        Err(_) => return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ")),
    };
    match run(db::pool(), actor, id, commit).await {
        Ok(p) => Ok(p),
        Err(SyncError::Blocked(m)) => Ok(SyncPreview::blocked(m)),
        Err(SyncError::Db(e)) => Err(db_error(e)),
    }
}

/// Xem trước: đọc sheet, chạy thử toàn bộ rồi hoàn tác. Chưa ghi gì vào database.
#[server(prefix = "/api/maintenance")]
pub async fn preview_sheet_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(SyncPreview::blocked(DENIED));
    };
    run_sync(me.id, source_id, false).await
}

/// Đồng bộ thật. Đọc lại sheet và kiểm tra lại từ đầu (sheet có thể đã đổi từ lúc xem trước).
#[server(prefix = "/api/maintenance")]
pub async fn commit_sheet_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    use crate::api::auth::require_admin;

    let Ok(me) = require_admin().await else {
        return Ok(SyncPreview::blocked(DENIED));
    };
    run_sync(me.id, source_id, true).await
}

/// Danh sách sửa chữa đã đồng bộ (mới nhất trước). `search` lọc theo tên, tình trạng, nguyên nhân, ID, vị trí.
#[server(prefix = "/api/maintenance")]
pub async fn list_repairs(search: String) -> Result<Vec<RepairItem>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    let search = search.trim().to_string();
    let pattern = format!("%{}%", search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));

    type Row = (
        String, String, String, String, String, String, String, String,
        String, String, String, String, String, String, bool,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT r.id::text, \
                to_char(r.recorded_on, 'DD/MM/YYYY'), \
                COALESCE(to_char(r.started_on, 'DD/MM/YYYY'), ''), \
                COALESCE(to_char(r.completed_on, 'DD/MM/YYYY'), ''), \
                COALESCE(r.equipment_code, ''), r.title, COALESCE(r.location, ''), r.status, \
                COALESCE(r.cause, ''), COALESCE(r.solution, ''), COALESCE(r.status_after, ''), \
                COALESCE(r.entered_by, ''), COALESCE(r.helper, ''), COALESCE(r.note, ''), \
                EXISTS (SELECT 1 FROM equipment e \
                        WHERE e.deleted_at IS NULL AND upper(e.code) = upper(r.equipment_code)) \
         FROM repair_log_entries r \
         WHERE ($1 = '' OR r.title ILIKE $2 OR r.status ILIKE $2 OR COALESCE(r.cause, '') ILIKE $2 \
                OR COALESCE(r.equipment_code, '') ILIKE $2 OR COALESCE(r.location, '') ILIKE $2) \
         ORDER BY r.recorded_on DESC, r.created_at DESC \
         LIMIT 300",
    )
    .bind(&search)
    .bind(&pattern)
    .fetch_all(db::pool())
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(
            |(id, recorded_on, started_on, completed_on, code, title, location, status, cause, solution, status_after, entered_by, helper, note, known)| {
                RepairItem {
                    id,
                    recorded_on,
                    started_on,
                    completed_on,
                    code,
                    title,
                    location,
                    status,
                    cause,
                    solution,
                    status_after,
                    entered_by,
                    helper,
                    note,
                    known,
                }
            },
        )
        .collect())
}

/// Lịch sử bảo trì đã đồng bộ của một thiết bị (theo mã thiết bị, không phân biệt hoa thường).
#[server(prefix = "/api/maintenance")]
pub async fn equipment_maintenance_log(code: String) -> Result<Vec<MaintenanceLogItem>, ServerFnError> {
    use crate::api::auth::require_user;
    use crate::server::db;

    require_user().await?;
    type Row = (String, String, String, String, String, String, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT to_char(performed_on, 'DD/MM/YYYY'), COALESCE(form, ''), COALESCE(content, ''), \
                COALESCE(image_ref, ''), COALESCE(performed_by, ''), COALESCE(helper, ''), COALESCE(note, '') \
         FROM maintenance_log_entries \
         WHERE upper(equipment_code) = upper($1) \
         ORDER BY performed_on DESC, created_at DESC \
         LIMIT 200",
    )
    .bind(code.trim())
    .fetch_all(db::pool())
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(|(date, form, content, image_ref, performed_by, helper, note)| MaintenanceLogItem {
            date,
            form,
            content,
            image_ref,
            performed_by,
            helper,
            note,
        })
        .collect())
}
