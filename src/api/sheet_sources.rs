//! Server functions (ADMIN only) to manage Google Sheet sources for maintenance data.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

pub const KINDS: [&str; 4] = ["equipment", "maintenance_log", "repair_log", "banquet"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetSourceItem {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub sheet_id: String,
    pub sheet_range: String,
    pub header_row: i32,
    pub is_active: bool,
    /// `dd/mm/yyyy HH:MM` (VN time); empty = never checked.
    pub last_check_at: String,
    pub last_check_ok: Option<bool>,
    pub last_check_message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetSourceInput {
    pub kind: String,
    pub label: String,
    /// Link or bare Sheet ID.
    pub sheet_input: String,
    pub sheet_range: String,
    pub header_row: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetCheckResult {
    pub ok: bool,
    pub message: String,
    pub total_rows: usize,
    /// (column letter, header text)
    pub headers: Vec<(String, String)>,
    pub sample: Vec<Vec<String>>,
}

impl SheetCheckResult {
    pub fn failure(message: impl Into<String>) -> Self {
        Self { ok: false, message: message.into(), total_rows: 0, headers: vec![], sample: vec![] }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SheetAccountData {
    pub service_account_email: Option<String>,
    pub env_sheet_id: Option<String>,
    pub env_sheet_range: Option<String>,
}

#[cfg(feature = "ssr")]
const DENIED: &str = "Chỉ quản trị viên được thực hiện thao tác này";

#[cfg(feature = "ssr")]
fn db_error(e: sqlx::Error) -> ServerFnError {
    tracing::error!("lỗi cơ sở dữ liệu: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
fn parse_id(s: &str) -> Result<sqlx::types::Uuid, String> {
    sqlx::types::Uuid::parse_str(s.trim()).map_err(|_| "Mã nguồn không hợp lệ".to_string())
}

#[cfg(feature = "ssr")]
fn ok_result(message: String) -> MutationResult {
    MutationResult { ok: true, message, code: String::new() }
}

/// Pure: split fetched rows into column headers (letter, text) and up to 3 sample rows.
#[cfg(feature = "ssr")]
pub fn split_preview(
    rows: &[Vec<String>],
    header_row: i32,
) -> (Vec<(String, String)>, Vec<Vec<String>>) {
    use crate::server::sheets::column_letter;
    let cut = |s: &String| -> String { s.chars().take(80).collect() };
    let is_blank = |r: &Vec<String>| r.iter().all(|c| c.trim().is_empty());
    let (header, rest): (Vec<String>, &[Vec<String>]) = if header_row >= 1 {
        let n = header_row as usize;
        match rows.get(n - 1) {
            Some(h) => (h.clone(), &rows[n..]),
            None => (vec![], &[]),
        }
    } else {
        (vec![], rows)
    };
    let sample: Vec<Vec<String>> = rest
        .iter()
        .filter(|r| !is_blank(r))
        .take(3)
        .map(|r| r.iter().map(cut).collect())
        .collect();
    let width = if header_row >= 1 {
        header.len()
    } else {
        rest.iter().map(|r| r.len()).max().unwrap_or(0)
    };
    let headers = (0..width)
        .map(|i| {
            let text = if header_row >= 1 { header.get(i).map(cut).unwrap_or_default() } else { String::new() };
            (column_letter(i), text)
        })
        .collect();
    (headers, sample)
}

#[server]
pub async fn list_sheet_sources() -> Result<Vec<SheetSourceItem>, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::{db, sheet_sources};

    require_admin().await?;
    let rows = sheet_sources::list(db::pool()).await.map_err(db_error)?;
    Ok(rows
        .into_iter()
        .map(|r| SheetSourceItem {
            id: r.id.to_string(),
            kind: r.kind,
            label: r.label,
            sheet_id: r.sheet_id,
            sheet_range: r.sheet_range,
            header_row: r.header_row,
            is_active: r.is_active,
            last_check_at: r.last_check_at.unwrap_or_default(),
            last_check_ok: r.last_check_ok,
            last_check_message: r.last_check_message.unwrap_or_default(),
        })
        .collect())
}

#[server]
pub async fn create_sheet_source(input: SheetSourceInput) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    match sheet_sources::create(db::pool(), me.id, &input).await {
        Ok(id) => Ok(MutationResult { ok: true, message: "Đã thêm nguồn Google Sheet".to_string(), code: id.to_string() }),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn update_sheet_source(id: String, input: SheetSourceInput) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sheet_sources::update(db::pool(), me.id, id, &input).await {
        Ok(()) => Ok(ok_result("Đã lưu nguồn Google Sheet".to_string())),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn set_sheet_source_active(id: String, active: bool) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sheet_sources::set_active(db::pool(), me.id, id, active).await {
        Ok(label) => Ok(ok_result(if active { format!("Đã bật nguồn {label}") } else { format!("Đã tắt nguồn {label}") })),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

#[server]
pub async fn delete_sheet_source(id: String) -> Result<MutationResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, SourceError};
    use crate::server::db;

    let Ok(me) = require_admin().await else {
        return Ok(MutationResult::failure(DENIED));
    };
    let id = match parse_id(&id) {
        Ok(v) => v,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    match sheet_sources::delete(db::pool(), me.id, id).await {
        Ok(label) => Ok(ok_result(format!("Đã xóa nguồn {label}"))),
        Err(SourceError::Db(e)) => Err(db_error(e)),
        Err(e) => Ok(MutationResult::failure(e.to_string())),
    }
}

/// Check the connection of a saved source (`id`) or of the data being typed (`input`).
/// Only a saved source gets its `last_check_*` updated.
#[server]
pub async fn test_sheet_source(
    id: Option<String>,
    input: Option<SheetSourceInput>,
) -> Result<SheetCheckResult, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::server::sheet_sources::{self, clean_input};
    use crate::server::sheets::{self, SheetError};
    use crate::server::db;

    if require_admin().await.is_err() {
        return Ok(SheetCheckResult::failure(DENIED));
    }
    let pool = db::pool();
    let (saved_id, sheet_id, range, header_row) = if let Some(id) = id.as_deref().filter(|s| !s.trim().is_empty()) {
        let uid = match parse_id(id) {
            Ok(v) => v,
            Err(m) => return Ok(SheetCheckResult::failure(m)),
        };
        match sheet_sources::get(pool, uid).await.map_err(db_error)? {
            Some(r) => (Some(uid), r.sheet_id, r.sheet_range, r.header_row),
            None => return Ok(SheetCheckResult::failure("Không tìm thấy nguồn")),
        }
    } else if let Some(input) = input {
        match clean_input(&input) {
            Ok(c) => (None, c.sheet_id, c.sheet_range, c.header_row),
            Err(m) => return Ok(SheetCheckResult::failure(m)),
        }
    } else {
        return Ok(SheetCheckResult::failure("Thiếu nguồn cần kiểm tra"));
    };

    // Kiểm tra chỉ cần đọc thử vài dòng đầu, không tải cả sheet lớn.
    let probe = sheets::preview_range(&range, header_row.max(0) as usize + 60);
    let limited = probe != range;
    let result = match sheets::fetch_values(&sheet_id, &probe).await {
        Ok(rows) if rows.iter().all(|r| r.iter().all(|c| c.trim().is_empty())) => {
            SheetCheckResult::failure(sheets::user_message(&SheetError::Empty, &sheet_id, &range, None))
        }
        Ok(rows) => {
            let (headers, sample) = split_preview(&rows, header_row);
            SheetCheckResult {
                ok: true,
                message: if limited {
                    format!("Kết nối được, đọc thử {} dòng đầu", rows.len())
                } else {
                    format!("Kết nối được, đọc {} dòng", rows.len())
                },
                total_rows: rows.len(),
                headers,
                sample,
            }
        }
        Err(e) => SheetCheckResult::failure(sheets::user_message(
            &e,
            &sheet_id,
            &range,
            sheets::service_account_email().as_deref(),
        )),
    };
    if let Some(uid) = saved_id {
        sheet_sources::record_check(pool, uid, result.ok, &result.message).await.map_err(db_error)?;
    }
    Ok(result)
}

#[server]
pub async fn sheet_account_info() -> Result<SheetAccountData, ServerFnError> {
    use crate::api::auth::require_admin;

    require_admin().await?;
    let env = |k: &str| std::env::var(k).ok().filter(|s| !s.trim().is_empty());
    Ok(SheetAccountData {
        service_account_email: crate::server::sheets::service_account_email(),
        env_sheet_id: env("GOOGLE_SHEET_ID"),
        env_sheet_range: env("GOOGLE_SHEET_RANGE"),
    })
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    fn rows() -> Vec<Vec<String>> {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        vec![
            r(&["ID THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ"]),
            r(&["A1", "Máy 1", "P1"]),
            r(&["", "", ""]),
            r(&["A2", "Máy 2"]),
            r(&["A3", "Máy 3", "P3"]),
            r(&["A4", "Máy 4", "P4"]),
        ]
    }

    #[test]
    fn preview_with_header() {
        let (h, s) = split_preview(&rows(), 1);
        assert_eq!(h[0], ("A".to_string(), "ID THIẾT BỊ".to_string()));
        assert_eq!(h.len(), 3);
        assert_eq!(s.len(), 3);
        assert_eq!(s[1][0], "A2");
    }

    #[test]
    fn preview_without_header() {
        let (h, s) = split_preview(&rows(), 0);
        assert_eq!(h[2], ("C".to_string(), String::new()));
        assert_eq!(s[0][0], "ID THIẾT BỊ");
    }

    #[test]
    fn preview_header_beyond_data() {
        let (h, s) = split_preview(&rows(), 40);
        assert!(h.is_empty() && s.is_empty());
    }
}
