use crate::api::import::IssueDto;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Dòng này không nhập được, hoặc cần người dùng xử lý.
    Error,
    /// Nhập được nhưng đáng chú ý.
    Warning,
    Info,
}

#[derive(Clone, Debug)]
pub struct Issue {
    /// Số dòng trong file CSV (khớp số dòng khi mở bằng Excel). 0 = vấn đề của cả file.
    pub line: usize,
    pub severity: Severity,
    pub message: String,
}

impl Issue {
    pub fn new(line: usize, severity: Severity, message: impl Into<String>) -> Self {
        Self {
            line,
            severity,
            message: message.into(),
        }
    }

    pub fn error(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Error, message)
    }

    pub fn warning(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Warning, message)
    }

    pub fn info(line: usize, message: impl Into<String>) -> Self {
        Self::new(line, Severity::Info, message)
    }
}

pub fn count(issues: &[Issue], severity: Severity) -> usize {
    issues.iter().filter(|i| i.severity == severity).count()
}

/// Giới hạn kích thước nội dung file nhập (khớp với giới hạn ở trình duyệt).
pub const MAX_IMPORT_BYTES: usize = 500_000;
const MAX_ISSUES: usize = 200;

/// Tên file chỉ để hiển thị và ghi nhật ký: bỏ ký tự điều khiển và dấu gạch chéo, tối đa 200 ký tự.
pub fn sanitize_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .take(200)
        .collect();
    let cleaned = cleaned.trim().to_string();
    if cleaned.is_empty() {
        "file.csv".to_string()
    } else {
        cleaned
    }
}

/// Chuyển các vấn đề sang dạng gửi xuống trình duyệt: lỗi trước, rồi cảnh báo, rồi ghi chú; mỗi nhóm theo số dòng.
/// Tối đa 200 mục; trả thêm cờ cho biết có bị cắt bớt không.
pub fn issue_dtos(issues: &[Issue]) -> (Vec<IssueDto>, bool) {
    let rank = |s: Severity| match s {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Info => 2,
    };
    let mut sorted: Vec<&Issue> = issues.iter().collect();
    sorted.sort_by_key(|i| (rank(i.severity), i.line));
    let truncated = sorted.len() > MAX_ISSUES;
    let dtos = sorted
        .into_iter()
        .take(MAX_ISSUES)
        .map(|i| IssueDto {
            line: i.line,
            severity: match i.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "WARNING",
                Severity::Info => "INFO",
            }
            .to_string(),
            message: i.message.clone(),
        })
        .collect();
    (dtos, truncated)
}

/// Các vấn đề dưới dạng JSON để lưu vào nhật ký nhập (`import_logs.issues`).
pub fn issues_json(issues: &[Issue]) -> serde_json::Value {
    serde_json::Value::Array(
        issues
            .iter()
            .map(|i| {
                serde_json::json!({
                    "line": i.line,
                    "severity": format!("{:?}", i.severity),
                    "message": i.message,
                })
            })
            .collect(),
    )
}
