//! Google Sheets access shared by BANQUET sync and the maintenance sheet sources.
//! Token + read range + error classification + link/ID parsing.

use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Deserialize)]
struct KeyFile {
    client_email: String,
    private_key: String,
    token_uri: String,
}

#[derive(Serialize)]
struct Claims<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

#[derive(Deserialize)]
struct TokenResp {
    access_token: String,
}

#[derive(Deserialize)]
struct ValuesResp {
    values: Option<Vec<Vec<String>>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SheetError {
    NotShared,
    NotFound,
    BadRange,
    BadKey,
    Network,
    Empty,
    /// ID sheet hoặc vùng đọc bị để trống (cấu hình chưa điền).
    NotConfigured,
    /// Dự án Google Cloud của khóa chưa bật Google Sheets API.
    ApiDisabled,
    /// File là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc.
    NotGoogleSheet,
    Other(u16),
}

/// Read the service account key from GOOGLE_SA_KEY_JSON, else GOOGLE_SA_KEY_FILE.
fn load_key() -> Option<KeyFile> {
    if let Ok(raw) = std::env::var("GOOGLE_SA_KEY_JSON") {
        let t = raw.trim();
        if !t.is_empty() {
            return serde_json::from_str(t).ok();
        }
    }
    let path = std::env::var("GOOGLE_SA_KEY_FILE").ok()?;
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Only the client_email of the key (AC-06). Never exposes anything else.
pub fn service_account_email() -> Option<String> {
    load_key().map(|k| k.client_email)
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

async fn access_token(client: &reqwest::Client) -> Result<String, SheetError> {
    let key = load_key().ok_or(SheetError::BadKey)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| SheetError::BadKey)?.as_secs();
    let claims = Claims {
        iss: &key.client_email,
        scope: "https://www.googleapis.com/auth/spreadsheets.readonly",
        aud: &key.token_uri,
        iat: now,
        exp: now + 3600,
    };
    let enc = jsonwebtoken::EncodingKey::from_rsa_pem(key.private_key.as_bytes())
        .map_err(|_| SheetError::BadKey)?;
    let jwt = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256),
        &claims,
        &enc,
    )
    .map_err(|_| SheetError::BadKey)?;

    let resp = client
        .post(&key.token_uri)
        .form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", jwt.as_str()),
        ])
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("sheets: token request failed: {}", e.without_url());
            SheetError::Network
        })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        tracing::warn!("sheets: token error {status}: {}", cut(&body, 300));
        return Err(SheetError::BadKey);
    }
    let t: TokenResp = resp.json().await.map_err(|_| SheetError::BadKey)?;
    Ok(t.access_token)
}

/// Pure: map a Google HTTP failure to a SheetError (AC-05).
pub fn classify(status: u16, body: &str) -> SheetError {
    // 403 vì dự án Google Cloud chưa bật Sheets API: chia sẻ sheet lại cũng không hết lỗi, nên phải báo riêng.
    let api_off = body.contains("SERVICE_DISABLED")
        || body.contains("accessNotConfigured")
        || body.contains("has not been used in project");
    if status == 403 && api_off {
        SheetError::ApiDisabled
    } else if status == 400
        && (body.contains("not supported for this document") || body.contains("FAILED_PRECONDITION"))
    {
        SheetError::NotGoogleSheet
    } else if status == 400 && body.trim_start().starts_with('<') {
        // Google trả trang HTML (không phải JSON) khi địa chỉ gọi bị hỏng, thường do vùng đọc sai ký tự
        SheetError::BadRange
    } else if status == 403 || body.contains("PERMISSION_DENIED") {
        SheetError::NotShared
    } else if status == 404 {
        SheetError::NotFound
    } else if status == 400 && body.contains("Unable to parse range") {
        SheetError::BadRange
    } else if status == 401 {
        SheetError::BadKey
    } else {
        SheetError::Other(status)
    }
}

/// Vietnamese message for the user. Never contains tokens or keys.
pub fn user_message(e: &SheetError, sheet_id: &str, range: &str, sa_email: Option<&str>) -> String {
    match e {
        SheetError::NotShared => format!(
            "Sheet chưa được chia sẻ cho Service Account. Mở sheet, bấm Chia sẻ, thêm email {} với quyền Người xem.",
            sa_email.unwrap_or("(chưa đọc được email Service Account)")
        ),
        SheetError::NotFound => format!("Không tìm thấy sheet có ID {sheet_id}. Kiểm tra lại link hoặc ID."),
        SheetError::BadRange => format!("Tên tab hoặc vùng đọc không đúng: {range}"),
        SheetError::BadKey => "Khóa Service Account (GOOGLE_SA_KEY_JSON) thiếu hoặc sai.".to_string(),
        SheetError::Network => "Không kết nối được Google. Thử lại sau.".to_string(),
        SheetError::Empty => format!("Sheet không có dữ liệu trong vùng {range}"),
        SheetError::NotConfigured => "Chưa điền ID Google Sheet hoặc vùng đọc (ô còn trống).".to_string(),
        SheetError::ApiDisabled => {
            "Dự án Google Cloud của khóa này chưa bật Google Sheets API. Bật API đó rồi thử lại (chia sẻ lại sheet sẽ không hết lỗi)."
                .to_string()
        }
        SheetError::NotGoogleSheet => {
            "File này là Excel (.xlsx) lưu trên Drive, không phải Google Sheet gốc. Mở file, chọn Tệp → Lưu dưới dạng Google Trang tính, rồi dùng ID của file mới."
                .to_string()
        }
        SheetError::Other(s) => format!("Google trả lỗi {s}. Thử lại sau."),
    }
}

/// Rút gọn vùng đọc toàn cột ("Tab!A:Z") thành vùng có giới hạn dòng ("Tab!A1:Z{max_rows}") để kiểm tra nhanh.
/// Vùng đã có số dòng hoặc chỉ là tên tab thì giữ nguyên.
pub fn preview_range(range: &str, max_rows: usize) -> String {
    let (prefix, cells) = match range.rfind('!') {
        Some(p) => (&range[..=p], &range[p + 1..]),
        None => ("", range),
    };
    let is_col = |s: &str| !s.is_empty() && s.len() <= 3 && s.chars().all(|c| c.is_ascii_alphabetic());
    match cells.split_once(':') {
        Some((a, b)) if is_col(a) && is_col(b) => format!("{prefix}{a}1:{b}{max_rows}"),
        _ => range.to_string(),
    }
}

fn valid_sheet_id(s: &str) -> bool {
    (20..=100).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Link or bare ID -> sheet ID (AC-02).
pub fn parse_sheet_input(input: &str) -> Result<String, String> {
    const ERR: &str = "Link/ID Google Sheet không hợp lệ";
    let t = input.trim();
    // Accepts /spreadsheets/d/<ID>, /spreadsheets/u/<n>/d/<ID> and /u/<n>/spreadsheets/d/<ID>.
    let candidate = match t.find("/spreadsheets/") {
        Some(p) => {
            let mut rest = &t[p + "/spreadsheets/".len()..];
            if let Some(after_u) = rest.strip_prefix("u/") {
                let digits = after_u.chars().take_while(|c| c.is_ascii_digit()).count();
                if digits > 0 && after_u[digits..].starts_with('/') {
                    rest = &after_u[digits + 1..];
                }
            }
            match rest.strip_prefix("d/") {
                Some(r) => &r[..r.find(['/', '?', '#']).unwrap_or(r.len())],
                None => "",
            }
        }
        None => t,
    };
    if valid_sheet_id(candidate) {
        Ok(candidate.to_string())
    } else {
        Err(ERR.to_string())
    }
}

/// 0 -> "A", 25 -> "Z", 26 -> "AA".
pub fn column_letter(index: usize) -> String {
    let mut n = index + 1;
    let mut s = String::new();
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// Read one range. Rows are returned as Google gives them (ragged).
pub async fn fetch_values(sheet_id: &str, range: &str) -> Result<Vec<Vec<String>>, SheetError> {
    // ID hoặc vùng trống làm địa chỉ gọi bị hỏng (".../spreadsheets//values/"), Google trả trang HTML 400 khó hiểu
    if sheet_id.trim().is_empty() || range.trim().is_empty() {
        return Err(SheetError::NotConfigured);
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| SheetError::Network)?;
    let token = access_token(&client).await?;

    // GOOGLE_SHEETS_API_BASE is for tests only (local mock); default is the real API.
    let base = std::env::var("GOOGLE_SHEETS_API_BASE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "https://sheets.googleapis.com".to_string());
    let mut url = reqwest::Url::parse(&format!("{}/v4/spreadsheets", base.trim_end_matches('/')))
        .map_err(|_| SheetError::Network)?;
    // Tab names with spaces/Vietnamese: path_segments_mut percent-encodes.
    url.path_segments_mut()
        .map_err(|_| SheetError::Network)?
        .extend([sheet_id, "values", range]);

    let resp = client.get(url).bearer_auth(token).send().await.map_err(|e| {
        tracing::warn!("sheets: read request failed: {}", e.without_url());
        SheetError::Network
    })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        let shown = if body.trim_start().starts_with('<') {
            "(trang HTML, thường do ID hoặc vùng đọc sai hoặc để trống)".to_string()
        } else {
            cut(&body, 300)
        };
        tracing::warn!("sheets: read error {status}: {shown}");
        return Err(classify(status.as_u16(), &body));
    }
    let v: ValuesResp = resp.json().await.map_err(|_| SheetError::Other(200))?;
    Ok(v.values.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "TEST_sheet_id_0123456789abcdefABCDEF";

    #[test]
    fn parse_links_and_ids() {
        assert_eq!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/d/{ID}/edit?gid=0#gid=0")).unwrap(), ID);
        assert_eq!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/d/{ID}")).unwrap(), ID);
        assert_eq!(parse_sheet_input(&format!("  {ID} ")).unwrap(), ID);
        assert!(parse_sheet_input("hello world").is_err());
        assert!(parse_sheet_input("abc123").is_err());
        assert!(parse_sheet_input("").is_err());
        assert_eq!(parse_sheet_input("x").unwrap_err(), "Link/ID Google Sheet không hợp lệ");
    }

    #[test]
    fn parse_link_with_account_index() {
        let l = format!("https://docs.google.com/spreadsheets/u/1/d/{ID}/edit?gid=0");
        assert_eq!(parse_sheet_input(&l).unwrap(), ID);
        assert!(parse_sheet_input(&format!("https://docs.google.com/spreadsheets/u/x/d/{ID}/edit")).is_err());
    }

    #[test]
    fn parse_link_with_user_prefix() {
        // Real links with account index look like /spreadsheets/u/0/d/<ID>/edit
        // and /u/0/spreadsheets/d/<ID>/edit; the PRD wants the latter style accepted.
        let l = format!("https://docs.google.com/u/0/spreadsheets/d/{ID}/edit");
        assert_eq!(parse_sheet_input(&l).unwrap(), ID);
    }

    #[test]
    fn classify_cases() {
        assert_eq!(classify(403, ""), SheetError::NotShared);
        assert_eq!(classify(200, "PERMISSION_DENIED"), SheetError::NotShared);
        assert_eq!(classify(404, ""), SheetError::NotFound);
        assert_eq!(classify(400, "Unable to parse range: X"), SheetError::BadRange);
        assert_eq!(classify(401, ""), SheetError::BadKey);
        assert_eq!(classify(500, "x"), SheetError::Other(500));
        assert_eq!(classify(400, "other"), SheetError::Other(400));
    }

    #[test]
    fn classify_api_disabled_and_xlsx() {
        let off = r#"{"error":{"code":403,"status":"PERMISSION_DENIED","details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        assert_eq!(classify(403, off), SheetError::ApiDisabled);
        assert_eq!(classify(403, "The caller does not have permission"), SheetError::NotShared);
        assert_eq!(classify(403, ""), SheetError::NotShared);
        assert_eq!(
            classify(400, "This operation is not supported for this document"),
            SheetError::NotGoogleSheet
        );
        assert_eq!(classify(400, r#"{"status":"FAILED_PRECONDITION"}"#), SheetError::NotGoogleSheet);
        assert!(user_message(&SheetError::ApiDisabled, ID, "A:Z", Some("sa@x.iam")).contains("Google Sheets API"));
        // Không được bảo người dùng share lại khi lỗi là API chưa bật
        assert!(!user_message(&SheetError::ApiDisabled, ID, "A:Z", Some("sa@x.iam")).contains("sa@x.iam"));
        assert!(user_message(&SheetError::NotGoogleSheet, ID, "A:Z", None).contains(".xlsx"));
    }

    #[test]
    fn html_400_means_bad_url_and_empty_config_is_caught() {
        assert_eq!(classify(400, "<!DOCTYPE html><html lang=\"vi\">"), SheetError::BadRange);
        assert_eq!(classify(400, "  <html>"), SheetError::BadRange);
        assert!(user_message(&SheetError::NotConfigured, "", "", None).contains("còn trống"));
    }

    #[tokio::test]
    async fn empty_id_or_range_never_calls_google() {
        assert_eq!(fetch_values("", "A:Z").await.unwrap_err(), SheetError::NotConfigured);
        assert_eq!(fetch_values("  ", "A:Z").await.unwrap_err(), SheetError::NotConfigured);
        assert_eq!(fetch_values("1AbCdEfGhIjKlMnOpQrStUv", "").await.unwrap_err(), SheetError::NotConfigured);
    }

    #[test]
    fn preview_range_limits_rows() {
        assert_eq!(preview_range("A:Z", 60), "A1:Z60");
        assert_eq!(preview_range("Sheet1!A:Z", 61), "Sheet1!A1:Z61");
        assert_eq!(preview_range("'Danh sách'!A:AB", 60), "'Danh sách'!A1:AB60");
        assert_eq!(preview_range("Sheet1!A2:F500", 60), "Sheet1!A2:F500");
        assert_eq!(preview_range("Sheet1", 60), "Sheet1");
        assert_eq!(preview_range("'Tab: 1'!A:C", 10), "'Tab: 1'!A1:C10");
    }

    #[test]
    fn messages() {
        let m = user_message(&SheetError::NotShared, ID, "A:Z", Some("sa@x.iam"));
        assert!(m.contains("chưa được chia sẻ") && m.contains("sa@x.iam"), "{m}");
        let m = user_message(&SheetError::NotShared, ID, "A:Z", None);
        assert!(m.contains("chưa đọc được email"));
        assert!(user_message(&SheetError::NotFound, ID, "A:Z", None).contains(ID));
        assert!(user_message(&SheetError::BadRange, ID, "Tab!A:Z", None).contains("Tên tab hoặc vùng đọc không đúng"));
        assert!(user_message(&SheetError::BadKey, ID, "A:Z", None).contains("GOOGLE_SA_KEY_JSON"));
        assert!(user_message(&SheetError::Network, ID, "A:Z", None).contains("Không kết nối được Google"));
        assert!(user_message(&SheetError::Empty, ID, "A:Z", None).contains("Sheet không có dữ liệu trong vùng A:Z"));
    }

    #[test]
    fn column_letters() {
        assert_eq!(column_letter(0), "A");
        assert_eq!(column_letter(25), "Z");
        assert_eq!(column_letter(26), "AA");
        assert_eq!(column_letter(51), "AZ");
        assert_eq!(column_letter(52), "BA");
    }
}
