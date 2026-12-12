use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// Nhập file CSV (dự phòng khi chưa đồng bộ được Google Sheet): hiện chỉ còn loại Lịch sử bảo trì.
/// Nhật ký cũ vẫn có thể ghi loại "ANNUAL" và "WEEKLY" (tính năng đã bỏ).
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "HISTORY" => "Lịch sử bảo trì",
        "ANNUAL" => "Kế hoạch năm (đã bỏ)",
        "WEEKLY" => "Lịch tuần (đã bỏ)",
        _ => "Không rõ",
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IssueDto {
    /// Số dòng trong file CSV (khớp số dòng khi mở bằng Excel); 0 = vấn đề của cả file.
    pub line: usize,
    /// "ERROR" | "WARNING" | "INFO"
    pub severity: String,
    pub message: String,
}

/// File mẫu CSV (cùng tên cột với sheet Lịch sử bảo trì): dòng tiêu đề và hai dòng ví dụ. Chỉ ID và NGÀY là bắt buộc.
pub const TEMPLATE_CSV: &str = "NGÀY BẢO TRÌ,ID THIẾT BỊ,HÌNH THỨC,NỘI DUNG BẢO TRÌ,NGƯỜI THỰC HIỆN,NGƯỜI HỖ TRỢ,GHI CHÚ\n\
12/12/2026,A0004,Định kỳ,Kiểm tra dầu và ắc quy,Nguyễn Văn A,,\n\
08/12/2026,A0023,Định kỳ,Vệ sinh dàn nóng,Trần Văn B,Lê Văn C,Đã thay gioăng\n";

/// Đường dẫn tải file mẫu (data URL, có BOM UTF-8 để Excel đọc đúng tiếng Việt).
pub fn template_href() -> String {
    format!("data:text/csv;charset=utf-8,%EF%BB%BF{}", crate::api::export::urlencode(TEMPLATE_CSV))
}

/// Kết quả xem trước (chạy thử): chưa ghi gì vào database.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportPreview {
    pub file_name: String,
    pub total_rows: usize,
    pub blank_rows: usize,
    /// Dòng sẽ được thêm mới.
    pub new_rows: usize,
    /// Dòng đã có (giống hệt) nên bỏ qua.
    pub existing_rows: usize,
    pub errors: usize,
    pub warnings: usize,
    pub issues: Vec<IssueDto>,
    pub issues_truncated: bool,
    /// Lý do không thể nhập (nếu có). `None` = có thể nhập.
    pub blocked: Option<String>,
}

impl ImportPreview {
    pub fn blocked(message: impl Into<String>) -> Self {
        Self { blocked: Some(message.into()), ..Default::default() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportLogItem {
    pub kind: String,
    pub file_name: String,
    pub year: Option<i32>,
    pub status: String,
    pub total_rows: i32,
    pub inserted_rows: i32,
    pub skipped_rows: i32,
    pub when: String,
    pub who: Option<String>,
}

// ---------------------------------------------------------------------------
// Chỉ chạy phía server
// ---------------------------------------------------------------------------

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được nhập dữ liệu, hoặc phiên đăng nhập đã hết hạn.";

/// Xem trước việc nhập một file CSV lịch sử bảo trì (chạy thử toàn bộ rồi hoàn tác, chưa ghi gì). Chỉ Admin.
#[server(prefix = "/api/maintenance")]
pub async fn preview_import(file_name: String, text: String) -> Result<ImportPreview, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::import::report::{issue_dtos, sanitize_file_name};
    use crate::server::{auto_plan, db, history};

    let Ok(user) = require_admin().await else {
        return Ok(ImportPreview::blocked(DENIED));
    };
    let pool = db::pool();
    let today = auto_plan::today(pool).await.map_err(db_error)?;
    let name = sanitize_file_name(&file_name);
    let r = history::import_file(pool, user.id, &name, &text, today, false).await.map_err(db_error)?;
    let (issues, issues_truncated) = issue_dtos(&r.issues);
    Ok(ImportPreview {
        file_name: name,
        total_rows: r.total_rows,
        blank_rows: r.blank_rows,
        new_rows: r.new_rows,
        existing_rows: r.existing_rows,
        errors: r.errors,
        warnings: r.warnings,
        issues,
        issues_truncated,
        blocked: r.blocked,
    })
}

/// Nhập file CSV lịch sử bảo trì vào database. Chỉ Admin. Server kiểm tra lại file từ đầu, không dựa vào kết quả xem trước.
/// Dòng lỗi bị bỏ qua, các dòng hợp lệ vẫn được nhập.
#[server(prefix = "/api/maintenance")]
pub async fn commit_import(file_name: String, text: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::import::report::sanitize_file_name;
    use crate::server::{auto_plan, db, history};

    let Ok(user) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let pool = db::pool();
    let today = auto_plan::today(pool).await.map_err(db_error)?;
    let name = sanitize_file_name(&file_name);
    let r = history::import_file(pool, user.id, &name, &text, today, true).await.map_err(db_error)?;
    if let Some(reason) = r.blocked {
        return Ok(MutationResult::failure(reason));
    }
    let skipped = if r.errors > 0 { format!(", {} dòng lỗi bị bỏ qua", r.errors) } else { String::new() };
    Ok(MutationResult {
        ok: true,
        message: format!(
            "Đã nhập lịch sử bảo trì: thêm {} dòng, {} dòng đã có{skipped}. Kế hoạch bảo trì đã tự cập nhật.",
            r.new_rows, r.existing_rows
        ),
        code: String::new(),
    })
}

/// 20 lần nhập gần nhất. Chỉ Admin.
#[server(prefix = "/api/maintenance")]
pub async fn list_imports() -> Result<Vec<ImportLogItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::db;

    require_admin().await?;
    type Row = (String, String, Option<i32>, String, i32, i32, i32, String, Option<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT l.kind, l.file_name, l.plan_year, l.status, l.total_rows, l.inserted_rows, l.skipped_rows, \
                to_char(l.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name \
         FROM import_logs l LEFT JOIN users u ON u.id = l.user_id \
         ORDER BY l.created_at DESC LIMIT 20",
    )
    .fetch_all(db::pool())
    .await
    .map_err(db_error)?;

    Ok(rows
        .into_iter()
        .map(
            |(kind, file_name, year, status, total_rows, inserted_rows, skipped_rows, when, who)| ImportLogItem {
                kind,
                file_name,
                year,
                status,
                total_rows,
                inserted_rows,
                skipped_rows,
                when,
                who,
            },
        )
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_labels() {
        assert_eq!(kind_label("HISTORY"), "Lịch sử bảo trì");
        assert_eq!(kind_label("ANNUAL"), "Kế hoạch năm (đã bỏ)");
        assert_eq!(kind_label("khác"), "Không rõ");
    }

    #[test]
    fn blocked_preview_carries_only_the_reason() {
        let p = ImportPreview::blocked("Lý do");
        assert_eq!(p.blocked.as_deref(), Some("Lý do"));
        assert_eq!(p.total_rows, 0);
        assert!(p.issues.is_empty());
    }
}
