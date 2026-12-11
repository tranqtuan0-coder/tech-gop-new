//! CRUD for `sheet_sources` + audit trail in `maintenance_history`.

use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::{FromRow, PgPool};

use crate::api::sheet_sources::{SheetSourceInput, KINDS};
use crate::server::sheets::parse_sheet_input;

#[derive(Debug)]
pub enum SourceError {
    /// User-facing message (Vietnamese).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for SourceError {
    fn from(e: sqlx::Error) -> Self {
        SourceError::Db(e)
    }
}

impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourceError::Invalid(m) => write!(f, "{m}"),
            SourceError::Db(e) => write!(f, "{e}"),
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct SheetSourceRow {
    pub id: Uuid,
    pub kind: String,
    pub label: String,
    pub sheet_id: String,
    pub sheet_range: String,
    pub header_row: i32,
    pub is_active: bool,
    pub last_check_at: Option<String>,
    pub last_check_ok: Option<bool>,
    pub last_check_message: Option<String>,
}

const SELECT: &str = "SELECT id, kind, label, sheet_id, sheet_range, header_row, is_active, \
    to_char(last_check_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') AS last_check_at, \
    last_check_ok, last_check_message FROM sheet_sources";

/// Validated input, ready to bind.
#[derive(Debug, Clone, PartialEq)]
pub struct Clean {
    pub kind: String,
    pub label: String,
    pub sheet_id: String,
    pub sheet_range: String,
    pub header_row: i32,
}

/// Pure validation shared by create/update/test (friendly messages, no DB).
pub fn clean_input(input: &SheetSourceInput) -> Result<Clean, String> {
    let kind = input.kind.trim().to_string();
    if !KINDS.contains(&kind.as_str()) {
        return Err("Loại nguồn không hợp lệ".to_string());
    }
    let label = input.label.split_whitespace().collect::<Vec<_>>().join(" ");
    if label.is_empty() {
        return Err("Nhãn không được để trống".to_string());
    }
    if label.chars().count() > 60 {
        return Err("Nhãn tối đa 60 ký tự".to_string());
    }
    let sheet_id = parse_sheet_input(&input.sheet_input)?;
    let sheet_range = input.sheet_range.trim().to_string();
    if sheet_range.is_empty() || sheet_range.chars().count() > 200 {
        return Err("Vùng đọc không được để trống và tối đa 200 ký tự".to_string());
    }
    if !(0..=50).contains(&input.header_row) {
        return Err("Hàng tiêu đề phải từ 0 đến 50 (0 = không có tiêu đề)".to_string());
    }
    Ok(Clean { kind, label, sheet_id, sheet_range, header_row: input.header_row })
}

fn map_db(e: sqlx::Error) -> SourceError {
    if let sqlx::Error::Database(db) = &e {
        let constraint = db.constraint().unwrap_or("");
        if db.is_unique_violation() {
            let m = if constraint == "sheet_sources_label_key" {
                "Nhãn này đã có"
            } else {
                "Nguồn này (cùng Sheet ID và vùng) đã có"
            };
            return SourceError::Invalid(m.to_string());
        }
        if db.code().as_deref() == Some("23514") {
            return SourceError::Invalid("Dữ liệu không hợp lệ".to_string());
        }
    }
    SourceError::Db(e)
}

fn snapshot(r: &SheetSourceRow) -> Value {
    json!({
        "kind": r.kind, "label": r.label, "sheet_id": r.sheet_id,
        "sheet_range": r.sheet_range, "header_row": r.header_row, "is_active": r.is_active
    })
}

pub async fn list(pool: &PgPool) -> Result<Vec<SheetSourceRow>, sqlx::Error> {
    sqlx::query_as::<_, SheetSourceRow>(&format!("{SELECT} ORDER BY kind, sort_order, label"))
        .fetch_all(pool)
        .await
}

pub async fn get(pool: &PgPool, id: Uuid) -> Result<Option<SheetSourceRow>, sqlx::Error> {
    sqlx::query_as::<_, SheetSourceRow>(&format!("{SELECT} WHERE id = $1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

async fn log(
    tx: &mut sqlx::PgConnection,
    actor: Uuid,
    id: Uuid,
    action: &str,
    summary: String,
    before: Option<Value>,
    after: Option<Value>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'sheet_source', $2, $3, $4, $5, $6)",
    )
    .bind(actor)
    .bind(id)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind(after)
    .execute(tx)
    .await?;
    Ok(())
}

pub async fn create(pool: &PgPool, actor: Uuid, input: &SheetSourceInput) -> Result<Uuid, SourceError> {
    let c = clean_input(input).map_err(SourceError::Invalid)?;
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(&c.kind)
    .bind(&c.label)
    .bind(&c.sheet_id)
    .bind(&c.sheet_range)
    .bind(c.header_row)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_db)?;
    let after = json!({
        "kind": c.kind, "label": c.label, "sheet_id": c.sheet_id,
        "sheet_range": c.sheet_range, "header_row": c.header_row, "is_active": true
    });
    log(&mut tx, actor, id, "CREATE", format!("Thêm nguồn Google Sheet {}", c.label), None, Some(after)).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn update(pool: &PgPool, actor: Uuid, id: Uuid, input: &SheetSourceInput) -> Result<(), SourceError> {
    let c = clean_input(input).map_err(SourceError::Invalid)?;
    let mut tx = pool.begin().await?;
    let before = sqlx::query_as::<_, SheetSourceRow>(&format!("{SELECT} WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| SourceError::Invalid("Không tìm thấy nguồn".to_string()))?;
    sqlx::query(
        "UPDATE sheet_sources SET kind = $2, label = $3, sheet_id = $4, sheet_range = $5, \
         header_row = $6, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&c.kind)
    .bind(&c.label)
    .bind(&c.sheet_id)
    .bind(&c.sheet_range)
    .bind(c.header_row)
    .execute(&mut *tx)
    .await
    .map_err(map_db)?;
    let after = json!({
        "kind": c.kind, "label": c.label, "sheet_id": c.sheet_id,
        "sheet_range": c.sheet_range, "header_row": c.header_row, "is_active": before.is_active
    });
    log(&mut tx, actor, id, "UPDATE", format!("Sửa nguồn Google Sheet {}", c.label), Some(snapshot(&before)), Some(after)).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn set_active(pool: &PgPool, actor: Uuid, id: Uuid, active: bool) -> Result<String, SourceError> {
    let mut tx = pool.begin().await?;
    let before = sqlx::query_as::<_, SheetSourceRow>(&format!("{SELECT} WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| SourceError::Invalid("Không tìm thấy nguồn".to_string()))?;
    sqlx::query("UPDATE sheet_sources SET is_active = $2, updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(active)
        .execute(&mut *tx)
        .await?;
    let mut after = snapshot(&before);
    after["is_active"] = json!(active);
    let verb = if active { "Bật" } else { "Tắt" };
    log(&mut tx, actor, id, "UPDATE", format!("{verb} nguồn Google Sheet {}", before.label), Some(snapshot(&before)), Some(after)).await?;
    tx.commit().await?;
    Ok(before.label)
}

pub async fn delete(pool: &PgPool, actor: Uuid, id: Uuid) -> Result<String, SourceError> {
    let mut tx = pool.begin().await?;
    let before = sqlx::query_as::<_, SheetSourceRow>(&format!("{SELECT} WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| SourceError::Invalid("Không tìm thấy nguồn".to_string()))?;
    sqlx::query("DELETE FROM sheet_sources WHERE id = $1").bind(id).execute(&mut *tx).await?;
    log(&mut tx, actor, id, "DELETE", format!("Xóa nguồn Google Sheet {}", before.label), Some(snapshot(&before)), None).await?;
    tx.commit().await?;
    Ok(before.label)
}

/// Stores the latest check result (not written to maintenance_history).
pub async fn record_check(pool: &PgPool, id: Uuid, ok: bool, message: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE sheet_sources SET last_check_at = now(), last_check_ok = $2, last_check_message = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(ok)
    .bind(message.chars().take(500).collect::<String>())
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> SheetSourceInput {
        SheetSourceInput {
            kind: "equipment".into(),
            label: "  Danh sách   thiết bị ".into(),
            sheet_input: "TEST_sheet_id_0123456789abcdefABCDEF".into(),
            sheet_range: " A:Z ".into(),
            header_row: 1,
        }
    }

    #[test]
    fn clean_ok_and_errors() {
        let c = clean_input(&input()).unwrap();
        assert_eq!(c.label, "Danh sách thiết bị");
        assert_eq!(c.sheet_range, "A:Z");
        let mut i = input();
        i.kind = "x".into();
        assert!(clean_input(&i).is_err());
        let mut i = input();
        i.label = "  ".into();
        assert!(clean_input(&i).is_err());
        let mut i = input();
        i.sheet_input = "abc".into();
        assert_eq!(clean_input(&i).unwrap_err(), "Link/ID Google Sheet không hợp lệ");
        let mut i = input();
        i.header_row = 51;
        assert!(clean_input(&i).is_err());
    }
}
