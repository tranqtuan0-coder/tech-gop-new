//! TASK-105: phần THUẦN của đồng bộ Google Sheet (không database, không mạng).
//! Ghép cột theo TÊN tiêu đề, đọc dòng, tạo dấu vân tay chống nhập lặp, so sánh với dữ liệu đang có.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use sha2::{Digest, Sha256};

use crate::server::import::report::Issue;
use crate::server::import::text::{clean, clean_opt, key, parse_frequency};
use crate::server::sheets::column_letter;

pub const LABEL_UNSET: &str = "Chưa đặt";
pub const LABEL_NA: &str = "Không áp dụng";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Equipment,
    MaintenanceLog,
    RepairLog,
}

impl Kind {
    /// Giá trị cột `kind` của bảng `sheet_sources`.
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "equipment" => Some(Kind::Equipment),
            "maintenance_log" => Some(Kind::MaintenanceLog),
            "repair_log" => Some(Kind::RepairLog),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Tần suất
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frequency {
    Months(i32),
    /// Sheet ghi "Không áp dụng".
    NotApplicable,
    /// Ô trống.
    Unset,
    /// Có chữ nhưng không hiểu được (ví dụ gõ nhầm). Giữ nguyên chữ gốc để báo cảnh báo.
    Unknown(String),
}

/// "12 tháng" và "1 năm" là một: luôn lưu dạng chuẩn (giống `canonical_frequency` của form thiết bị).
pub fn canonical_frequency(months: i32) -> String {
    if months % 12 == 0 {
        format!("{} năm", months / 12)
    } else {
        format!("{months} tháng")
    }
}

pub fn classify_frequency(raw: &str) -> Frequency {
    let c = clean(raw);
    if c.is_empty() {
        return Frequency::Unset;
    }
    if key(&c) == key(LABEL_NA) {
        return Frequency::NotApplicable;
    }
    if key(&c) == key(LABEL_UNSET) {
        return Frequency::Unset;
    }
    match parse_frequency(&c) {
        Some(m) => Frequency::Months(m),
        None => Frequency::Unknown(c),
    }
}

impl Frequency {
    /// (nhãn lưu trong `frequency_label`, số tháng lưu trong `frequency_months`).
    /// "Chưa đặt" và "Không áp dụng" đều có số tháng = NULL, nên không lên lịch bảo trì.
    pub fn label_and_months(&self) -> (String, Option<i32>) {
        match self {
            Frequency::Months(m) => (canonical_frequency(*m), Some(*m)),
            Frequency::NotApplicable => (LABEL_NA.to_string(), None),
            Frequency::Unset | Frequency::Unknown(_) => (LABEL_UNSET.to_string(), None),
        }
    }
}

/// Dùng cho form Sửa/Thêm thiết bị: nhận số tháng, "Không áp dụng" và "Chưa đặt".
/// `None` = không hiểu được.
pub fn frequency_from_label(label: &str) -> Option<(String, Option<i32>)> {
    match classify_frequency(label) {
        Frequency::Unknown(_) => None,
        // Ô trống không hợp lệ khi người dùng tự nhập trong form: bắt họ chọn.
        Frequency::Unset if clean(label).is_empty() => None,
        f => Some(f.label_and_months()),
    }
}

// ---------------------------------------------------------------------------
// Ngày, dấu vân tay
// ---------------------------------------------------------------------------

/// "23/12/2024", "5/1/2025", "2025-01-05" (+ giờ phía sau thì bỏ). Kiểu Việt Nam: ngày trước, tháng sau.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let first = s.split_whitespace().next()?;
    let parts: Vec<&str> = first.split(['/', '-', '.']).collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let (d, m, y): (u32, u32, i32) = if parts[0].len() == 4 {
        (parts[2].parse().ok()?, parts[1].parse().ok()?, parts[0].parse().ok()?)
    } else if parts[2].len() == 4 {
        (parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?)
    } else {
        return None;
    };
    if !(2000..=2100).contains(&y) {
        return None;
    }
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Dấu vân tay của một dòng: SHA-256 của các phần đã chuẩn hóa (không phân biệt hoa thường, bỏ khoảng trắng thừa).
pub fn fingerprint(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(key(p).as_bytes());
        h.update([0x1f]);
    }
    hex::encode(h.finalize())
}

/// Hai dòng giống hệt nhau trong cùng một sheet vẫn là hai dòng: thêm số thứ tự lần xuất hiện (`#1`, `#2`...).
/// Nhờ đó đồng bộ lại nhiều lần không nhân đôi dòng.
pub fn with_occurrence(fingerprints: Vec<String>) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    fingerprints
        .into_iter()
        .map(|fp| {
            let n = seen.entry(fp.clone()).and_modify(|n| *n += 1).or_insert(1);
            format!("{fp}#{n}")
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Ghép cột theo tên tiêu đề
// ---------------------------------------------------------------------------

struct FieldSpec {
    field: &'static str,
    /// Tên tiêu đề kỳ vọng trong sheet.
    header: &'static str,
    /// Cột phải có trong sheet (ô của từng dòng thì kiểm tra riêng).
    required: bool,
}

const fn f(field: &'static str, header: &'static str, required: bool) -> FieldSpec {
    FieldSpec { field, header, required }
}

const EQUIPMENT_FIELDS: &[FieldSpec] = &[
    f("code", "ID THIẾT BỊ", true),
    f("group", "NHÓM THIẾT BỊ", true),
    f("type_label", "LOẠI", false),
    f("device_code", "MÃ THIẾT BỊ", false),
    f("name", "TÊN THIẾT BỊ", true),
    f("location", "VỊ TRÍ", false),
    f("model_code", "MODEL", false),
    f("frequency", "TẦN SUẤT BẢO TRÌ", false),
];

const MAINTENANCE_FIELDS: &[FieldSpec] = &[
    f("date", "NGÀY BẢO TRÌ", true),
    f("code", "ID THIẾT BỊ", true),
    f("group", "NHÓM THIẾT BỊ", false),
    f("type_label", "LOẠI", false),
    f("name", "TÊN THIẾT BỊ", false),
    f("location", "VỊ TRÍ", false),
    f("form", "HÌNH THỨC", false),
    f("content", "NỘI DUNG BẢO TRÌ", false),
    f("image", "HÌNH ẢNH", false),
    f("performed_by", "NGƯỜI THỰC HIỆN", false),
    f("helper", "NGƯỜI HỖ TRỢ", false),
    f("note", "GHI CHÚ", false),
];

const REPAIR_FIELDS: &[FieldSpec] = &[
    f("recorded", "NGÀY GHI NHẬN", true),
    f("started", "NGÀY BẮT ĐẦU SỬA CHỮA", false),
    f("completed", "NGÀY HOÀN THÀNH SỬA CHỮA", false),
    f("code", "ID THIẾT BỊ", true),
    f("name", "TÊN THIẾT BỊ", true),
    f("location", "VỊ TRÍ", false),
    f("status", "TÌNH TRẠNG/ MÃ LỖI", true),
    f("cause", "NGUYÊN NHÂN", false),
    f("solution", "PHƯƠNG ÁN SỬA CHỮA", false),
    f("status_after", "TÌNH TRẠNG SAU SỬA CHỮA", false),
    f("entered_by", "NGƯỜI NHẬP", false),
    f("helper", "NGƯỜI HỖ TRỢ", false),
    f("note", "GHI CHÚ", false),
];

fn specs(kind: Kind) -> &'static [FieldSpec] {
    match kind {
        Kind::Equipment => EQUIPMENT_FIELDS,
        Kind::MaintenanceLog => MAINTENANCE_FIELDS,
        Kind::RepairLog => REPAIR_FIELDS,
    }
}

/// So tên tiêu đề: không phân biệt hoa thường và bỏ mọi khoảng trắng ("Tình Trạng/ Mã lỗi" = "TÌNH TRẠNG/MÃ LỖI").
fn norm_header(s: &str) -> String {
    key(s).chars().filter(|c| !c.is_whitespace()).collect()
}

/// Một cột đã ghép: trường của ứng dụng <-> cột trong sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnMatch {
    pub field: &'static str,
    /// Tên tiêu đề kỳ vọng.
    pub expected: &'static str,
    /// (vị trí cột bắt đầu từ 0, chữ cột, tiêu đề thật trong sheet); None = không thấy.
    pub found: Option<(usize, String, String)>,
}

#[derive(Clone, Debug)]
pub struct Mapping {
    pub matches: Vec<ColumnMatch>,
}

impl Mapping {
    fn idx(&self, field: &str) -> Option<usize> {
        self.matches.iter().find(|m| m.field == field).and_then(|m| m.found.as_ref().map(|(i, _, _)| *i))
    }
}

/// Ghép cột theo tên tiêu đề. Thiếu cột bắt buộc thì trả lỗi liệt kê rõ các cột thiếu và các tiêu đề đang có.
pub fn map_columns(kind: Kind, header: &[String]) -> Result<Mapping, String> {
    let by_name: HashMap<String, usize> = {
        let mut m = HashMap::new();
        for (i, h) in header.iter().enumerate() {
            let k = norm_header(h);
            if !k.is_empty() {
                m.entry(k).or_insert(i);
            }
        }
        m
    };
    let mut matches = Vec::new();
    let mut missing: Vec<&str> = Vec::new();
    for s in specs(kind) {
        let found = by_name
            .get(&norm_header(s.header))
            .map(|&i| (i, column_letter(i), clean(&header[i])));
        if found.is_none() && s.required {
            missing.push(s.header);
        }
        matches.push(ColumnMatch { field: s.field, expected: s.header, found });
    }
    if !missing.is_empty() {
        let have: Vec<String> = header.iter().map(|h| clean(h)).filter(|h| !h.is_empty()).collect();
        return Err(format!(
            "Không tìm thấy cột bắt buộc: {}. Các tiêu đề đang đọc được: {}",
            missing.join(", "),
            if have.is_empty() { "(không có)".to_string() } else { have.join(" | ") }
        ));
    }
    Ok(Mapping { matches })
}

/// Cột trong sheet có tiêu đề nhưng ứng dụng không có chỗ lưu: (chữ cột, tiêu đề, số ô có dữ liệu).
pub fn unsaved_columns(mapping: &Mapping, header: &[String], data: &[&Vec<String>]) -> Vec<(String, String, usize)> {
    let used: HashSet<usize> = mapping.matches.iter().filter_map(|m| m.found.as_ref().map(|(i, _, _)| *i)).collect();
    header
        .iter()
        .enumerate()
        .filter(|(i, h)| !used.contains(i) && !clean(h).is_empty())
        .map(|(i, h)| {
            let n = data.iter().filter(|r| !cell(r, i).is_empty()).count();
            (column_letter(i), clean(h), n)
        })
        .collect()
}

fn cell(row: &[String], i: usize) -> String {
    row.get(i).map(|s| clean(s)).unwrap_or_default()
}

fn opt(row: &[String], mapping: &Mapping, field: &str) -> Option<String> {
    mapping.idx(field).and_then(|i| clean_opt(row.get(i).map(String::as_str).unwrap_or("")))
}

fn text(row: &[String], mapping: &Mapping, field: &str) -> String {
    mapping.idx(field).map(|i| cell(row, i)).unwrap_or_default()
}

fn is_blank_row(row: &[String]) -> bool {
    row.iter().all(|c| c.trim().is_empty())
}

/// Tách hàng tiêu đề khỏi dữ liệu. `header_row` tính từ 1.
fn split_header(rows: &[Vec<String>], header_row: i32) -> Result<(&[String], &[Vec<String>]), String> {
    if header_row < 1 {
        return Err("Đồng bộ ghép cột theo tên tiêu đề nên cần hàng tiêu đề (đặt từ 1 trở lên trong phần Sửa nguồn).".to_string());
    }
    let n = header_row as usize;
    match rows.get(n - 1) {
        Some(h) => Ok((h.as_slice(), &rows[n..])),
        None => Err(format!("Sheet không có dòng {n} để làm hàng tiêu đề.")),
    }
}

// ---------------------------------------------------------------------------
// Danh sách thiết bị
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct EquipmentRow {
    pub line: usize,
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: Option<String>,
    pub device_code: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency: Frequency,
}

#[derive(Debug)]
pub struct Parsed<T> {
    pub mapping: Mapping,
    pub rows: Vec<T>,
    pub issues: Vec<Issue>,
    /// Số dòng có dữ liệu (kể cả dòng bị bỏ qua vì lỗi).
    pub total_rows: usize,
    pub blank_rows: usize,
    pub unsaved: Vec<(String, String, usize)>,
}

fn missing_optional_columns(mapping: &Mapping, issues: &mut Vec<Issue>) {
    for m in &mapping.matches {
        if m.found.is_none() {
            issues.push(Issue::warning(
                0,
                format!("Không thấy cột \"{}\" trong sheet: trường này sẽ để trống", m.expected),
            ));
        }
    }
}

pub fn parse_equipment(rows: &[Vec<String>], header_row: i32) -> Result<Parsed<EquipmentRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let mapping = map_columns(Kind::Equipment, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out: Vec<EquipmentRow> = Vec::new();
    let mut first_line: HashMap<String, usize> = HashMap::new();
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let code = text(row, &mapping, "code");
        let name = text(row, &mapping, "name");
        let group = text(row, &mapping, "group");
        let mut missing = Vec::new();
        if code.is_empty() {
            missing.push("ID THIẾT BỊ");
        }
        if name.is_empty() {
            missing.push("TÊN THIẾT BỊ");
        }
        if group.is_empty() {
            missing.push("NHÓM THIẾT BỊ");
        }
        if !missing.is_empty() {
            issues.push(Issue::error(line, format!("Thiếu {}: dòng này không được đồng bộ", missing.join(", "))));
            continue;
        }
        if let Some(first) = first_line.get(&key(&code)) {
            issues.push(Issue::warning(
                line,
                format!("{code}: trùng ID với dòng {first}, dòng này bị bỏ qua (giữ dòng đầu)"),
            ));
            continue;
        }
        first_line.insert(key(&code), line);

        let frequency = classify_frequency(&text(row, &mapping, "frequency"));
        if let Frequency::Unknown(raw) = &frequency {
            issues.push(Issue::warning(
                line,
                format!("{code}: không hiểu tần suất \"{raw}\", sẽ ghi \"{LABEL_UNSET}\" (sửa lại trong sheet hoặc trong ứng dụng)"),
            ));
        }
        out.push(EquipmentRow {
            line,
            code,
            name,
            group,
            type_label: opt(row, &mapping, "type_label"),
            device_code: opt(row, &mapping, "device_code"),
            location: opt(row, &mapping, "location"),
            model_code: opt(row, &mapping, "model_code"),
            frequency,
        });
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved })
}

/// Thiết bị đang có trong ứng dụng (chưa bị ẩn).
#[derive(Clone, Debug, PartialEq)]
pub struct ExistingEquipment {
    pub code: String,
    pub name: String,
    pub group: String,
    pub type_label: Option<String>,
    pub device_code: Option<String>,
    pub location: Option<String>,
    pub model_code: Option<String>,
    pub frequency_label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldChange {
    /// Khóa dùng trong nhật ký (cùng tên với `Snapshot::json` của trang Thiết bị).
    pub key: &'static str,
    /// Tên tiếng Việt để hiển thị.
    pub field: &'static str,
    pub before: Option<String>,
    pub after: Option<String>,
}

fn differs(a: &Option<String>, b: &Option<String>) -> bool {
    a.as_deref().map(clean).filter(|s| !s.is_empty()) != b.as_deref().map(clean).filter(|s| !s.is_empty())
}

/// Quy tắc 3: sheet thắng với tên, nhóm, loại, vị trí. Mã thiết bị (cột D) và model chỉ ghi đè khi sheet có dữ liệu,
/// để ô trống trong sheet không xóa mất giá trị đã nhập trong ứng dụng. KHÔNG đụng tới tần suất.
pub fn diff_equipment(existing: &ExistingEquipment, row: &EquipmentRow) -> Vec<FieldChange> {
    let mut v = Vec::new();
    if clean(&existing.name) != clean(&row.name) {
        v.push(FieldChange { key: "name", field: "tên", before: Some(existing.name.clone()), after: Some(row.name.clone()) });
    }
    // Nhóm so không phân biệt hoa thường (tên nhóm là duy nhất theo chữ viết, nhưng "Âm thanh" và "ÂM THANH" là một nhóm).
    if key(&existing.group) != key(&row.group) {
        v.push(FieldChange { key: "group", field: "nhóm", before: Some(existing.group.clone()), after: Some(row.group.clone()) });
    }
    if differs(&existing.type_label, &row.type_label) {
        v.push(FieldChange { key: "type_label", field: "loại", before: existing.type_label.clone(), after: row.type_label.clone() });
    }
    if differs(&existing.location, &row.location) {
        v.push(FieldChange { key: "location", field: "vị trí", before: existing.location.clone(), after: row.location.clone() });
    }
    if row.device_code.is_some() && differs(&existing.device_code, &row.device_code) {
        v.push(FieldChange { key: "device_code", field: "mã thiết bị (cột D)", before: existing.device_code.clone(), after: row.device_code.clone() });
    }
    if row.model_code.is_some() && differs(&existing.model_code, &row.model_code) {
        v.push(FieldChange { key: "model_code", field: "model", before: existing.model_code.clone(), after: row.model_code.clone() });
    }
    v
}

#[derive(Debug, Default)]
pub struct EquipmentPlan {
    /// Chỉ số trong `rows` của thiết bị mới.
    pub inserts: Vec<usize>,
    /// (chỉ số trong `rows`, các trường đổi).
    pub updates: Vec<(usize, Vec<FieldChange>)>,
    pub unchanged: usize,
    /// Mã thiết bị có trong ứng dụng nhưng không có trong sheet (quy tắc 4: giữ nguyên, chỉ liệt kê).
    pub not_in_sheet: Vec<String>,
    pub issues: Vec<Issue>,
}

pub fn plan_equipment(
    existing: &[ExistingEquipment],
    hidden_codes: &HashSet<String>,
    rows: &[EquipmentRow],
) -> EquipmentPlan {
    let by_key: HashMap<String, &ExistingEquipment> = existing.iter().map(|e| (key(&e.code), e)).collect();
    let mut plan = EquipmentPlan::default();
    let mut in_sheet: HashSet<String> = HashSet::new();
    for (i, r) in rows.iter().enumerate() {
        let k = key(&r.code);
        in_sheet.insert(k.clone());
        match by_key.get(&k) {
            None => {
                if hidden_codes.contains(&k) {
                    plan.issues.push(Issue::warning(
                        r.line,
                        format!("{}: trước đây thiết bị này đã bị ẩn trong ứng dụng, đồng bộ sẽ tạo thiết bị mới cùng mã", r.code),
                    ));
                }
                plan.inserts.push(i);
            }
            Some(e) => {
                let changes = diff_equipment(e, r);
                let (sheet_label, _) = r.frequency.label_and_months();
                if clean(&e.frequency_label) != clean(&sheet_label) && !matches!(r.frequency, Frequency::Unknown(_)) {
                    plan.issues.push(Issue::info(
                        r.line,
                        format!(
                            "{}: tần suất trong sheet (\"{sheet_label}\") khác ứng dụng (\"{}\"); giữ nguyên tần suất trong ứng dụng",
                            r.code, e.frequency_label
                        ),
                    ));
                }
                if changes.is_empty() {
                    plan.unchanged += 1;
                } else {
                    plan.updates.push((i, changes));
                }
            }
        }
    }
    plan.not_in_sheet = existing
        .iter()
        .filter(|e| !in_sheet.contains(&key(&e.code)))
        .map(|e| e.code.clone())
        .collect();
    plan.not_in_sheet.sort();
    plan
}

// ---------------------------------------------------------------------------
// Lịch sử bảo trì
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct MaintenanceRow {
    pub line: usize,
    pub date: NaiveDate,
    pub code: String,
    pub group: Option<String>,
    pub type_label: Option<String>,
    pub name: Option<String>,
    pub location: Option<String>,
    pub form: Option<String>,
    pub content: Option<String>,
    pub image: Option<String>,
    pub performed_by: Option<String>,
    pub helper: Option<String>,
    pub note: Option<String>,
    /// Đã kèm số lần xuất hiện.
    pub fingerprint: String,
}

pub fn parse_maintenance(rows: &[Vec<String>], header_row: i32) -> Result<Parsed<MaintenanceRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let mapping = map_columns(Kind::MaintenanceLog, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out = Vec::new();
    let mut base_fps = Vec::new();
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let code = text(row, &mapping, "code");
        let raw_date = text(row, &mapping, "date");
        let Some(date) = parse_date(&raw_date) else {
            let why = if raw_date.is_empty() { "thiếu NGÀY BẢO TRÌ".to_string() } else { format!("không đọc được ngày \"{raw_date}\"") };
            issues.push(Issue::error(line, format!("{why}: dòng này không được đồng bộ")));
            continue;
        };
        if code.is_empty() {
            issues.push(Issue::error(line, "Thiếu ID THIẾT BỊ: dòng này không được đồng bộ"));
            continue;
        }
        let form = opt(row, &mapping, "form");
        let content = opt(row, &mapping, "content");
        // Dấu vân tay lịch sử bảo trì: ngày, ID, hình thức, nội dung (đề xuất của tôi, chưa được người dùng chốt riêng).
        base_fps.push(fingerprint(&[
            &date.format("%Y-%m-%d").to_string(),
            &code,
            form.as_deref().unwrap_or(""),
            content.as_deref().unwrap_or(""),
        ]));
        out.push(MaintenanceRow {
            line,
            date,
            code,
            group: opt(row, &mapping, "group"),
            type_label: opt(row, &mapping, "type_label"),
            name: opt(row, &mapping, "name"),
            location: opt(row, &mapping, "location"),
            form,
            content,
            image: opt(row, &mapping, "image"),
            performed_by: opt(row, &mapping, "performed_by"),
            helper: opt(row, &mapping, "helper"),
            note: opt(row, &mapping, "note"),
            fingerprint: String::new(),
        });
    }
    for (r, fp) in out.iter_mut().zip(with_occurrence(base_fps)) {
        r.fingerprint = fp;
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved })
}

// ---------------------------------------------------------------------------
// Sửa chữa
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct RepairRow {
    pub line: usize,
    pub recorded: NaiveDate,
    pub started: Option<NaiveDate>,
    pub completed: Option<NaiveDate>,
    /// Có thể trống (sự cố không gắn với thiết bị nào).
    pub code: Option<String>,
    /// Cột E: tên thiết bị, hoặc mô tả sự cố khi không có ID.
    pub name: String,
    pub location: Option<String>,
    pub status: String,
    pub cause: Option<String>,
    pub solution: Option<String>,
    pub status_after: Option<String>,
    pub entered_by: Option<String>,
    pub helper: Option<String>,
    pub note: Option<String>,
    pub fingerprint: String,
}

/// Các cột tiến độ được cập nhật khi dòng đã có: ngày bắt đầu (B), ngày hoàn thành (C), nguyên nhân (H),
/// phương án (I), tình trạng sau sửa chữa (J).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairProgress {
    pub started: Option<NaiveDate>,
    pub completed: Option<NaiveDate>,
    pub cause: Option<String>,
    pub solution: Option<String>,
    pub status_after: Option<String>,
}

impl RepairRow {
    pub fn progress(&self) -> RepairProgress {
        RepairProgress {
            started: self.started,
            completed: self.completed,
            cause: self.cause.clone(),
            solution: self.solution.clone(),
            status_after: self.status_after.clone(),
        }
    }
}

fn opt_date(row: &[String], mapping: &Mapping, field: &str, line: usize, issues: &mut Vec<Issue>) -> Option<NaiveDate> {
    let raw = text(row, mapping, field);
    if raw.is_empty() {
        return None;
    }
    let d = parse_date(&raw);
    if d.is_none() {
        issues.push(Issue::warning(line, format!("không đọc được ngày \"{raw}\" (cột {field}), để trống")));
    }
    d
}

pub fn parse_repairs(rows: &[Vec<String>], header_row: i32) -> Result<Parsed<RepairRow>, String> {
    let (header, data) = split_header(rows, header_row)?;
    let mapping = map_columns(Kind::RepairLog, header)?;
    let mut issues = Vec::new();
    missing_optional_columns(&mapping, &mut issues);

    let mut out = Vec::new();
    let mut base_fps = Vec::new();
    let mut blank = 0;
    let mut non_blank: Vec<&Vec<String>> = Vec::new();
    for (i, row) in data.iter().enumerate() {
        let line = header_row as usize + 1 + i;
        if is_blank_row(row) {
            blank += 1;
            continue;
        }
        non_blank.push(row);
        let raw_date = text(row, &mapping, "recorded");
        let Some(recorded) = parse_date(&raw_date) else {
            let why = if raw_date.is_empty() { "thiếu NGÀY GHI NHẬN".to_string() } else { format!("không đọc được ngày \"{raw_date}\"") };
            issues.push(Issue::error(line, format!("{why}: dòng này không được đồng bộ")));
            continue;
        };
        let code = opt(row, &mapping, "code");
        let name = text(row, &mapping, "name");
        let status = text(row, &mapping, "status");
        if code.is_none() {
            issues.push(Issue::info(line, format!("Không có ID thiết bị (\"{name}\"): vẫn đồng bộ, hiển thị theo cột TÊN THIẾT BỊ")));
        }
        let started = opt_date(row, &mapping, "started", line, &mut issues);
        let completed = opt_date(row, &mapping, "completed", line, &mut issues);
        // Dấu vân tay sửa chữa (đã chốt): chỉ các cột ổn định A (ngày ghi nhận), D (ID), E (tên), G (tình trạng/mã lỗi).
        // KHÔNG dùng ngày bắt đầu/hoàn thành vì các ô này được điền dần.
        base_fps.push(fingerprint(&[
            &recorded.format("%Y-%m-%d").to_string(),
            code.as_deref().unwrap_or(""),
            &name,
            &status,
        ]));
        out.push(RepairRow {
            line,
            recorded,
            started,
            completed,
            code,
            name,
            location: opt(row, &mapping, "location"),
            status,
            cause: opt(row, &mapping, "cause"),
            solution: opt(row, &mapping, "solution"),
            status_after: opt(row, &mapping, "status_after"),
            entered_by: opt(row, &mapping, "entered_by"),
            helper: opt(row, &mapping, "helper"),
            note: opt(row, &mapping, "note"),
            fingerprint: String::new(),
        });
    }
    for (r, fp) in out.iter_mut().zip(with_occurrence(base_fps)) {
        r.fingerprint = fp;
    }
    let unsaved = unsaved_columns(&mapping, header, &non_blank);
    Ok(Parsed { mapping, rows: out, issues, total_rows: non_blank.len(), blank_rows: blank, unsaved })
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RepairPlan {
    pub inserts: Vec<usize>,
    /// Dòng đã có nhưng cột tiến độ khác sheet.
    pub updates: Vec<usize>,
    pub unchanged: usize,
}

pub fn plan_repairs(existing: &HashMap<String, RepairProgress>, rows: &[RepairRow]) -> RepairPlan {
    let mut p = RepairPlan::default();
    for (i, r) in rows.iter().enumerate() {
        match existing.get(&r.fingerprint) {
            None => p.inserts.push(i),
            Some(old) if *old != r.progress() => p.updates.push(i),
            Some(_) => p.unchanged += 1,
        }
    }
    p
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MaintenancePlan {
    pub inserts: Vec<usize>,
    pub unchanged: usize,
}

pub fn plan_maintenance(existing: &HashSet<String>, rows: &[MaintenanceRow]) -> MaintenancePlan {
    let mut p = MaintenancePlan::default();
    for (i, r) in rows.iter().enumerate() {
        if existing.contains(&r.fingerprint) {
            p.unchanged += 1;
        } else {
            p.inserts.push(i);
        }
    }
    p
}

// ---------------------------------------------------------------------------
// ID lạ (quy tắc 8)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownId {
    pub code: String,
    pub name: Option<String>,
    pub location: Option<String>,
    pub rows: usize,
}

/// ID có trong lịch sử bảo trì/sửa chữa mà chưa có trong danh sách thiết bị. `known` là các mã đã qua `key()`.
pub fn unknown_ids<'a>(
    known: &HashSet<String>,
    entries: impl Iterator<Item = (&'a str, Option<&'a str>, Option<&'a str>)>,
) -> Vec<UnknownId> {
    let mut order: Vec<String> = Vec::new();
    let mut map: HashMap<String, UnknownId> = HashMap::new();
    for (code, name, location) in entries {
        let k = key(code);
        if k.is_empty() || known.contains(&k) {
            continue;
        }
        let e = map.entry(k.clone()).or_insert_with(|| {
            order.push(k.clone());
            UnknownId { code: clean(code), name: None, location: None, rows: 0 }
        });
        e.rows += 1;
        if e.name.is_none() {
            e.name = name.and_then(clean_opt);
        }
        if e.location.is_none() {
            e.location = location.and_then(clean_opt);
        }
    }
    order.into_iter().filter_map(|k| map.remove(&k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn equipment_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "MÃ THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "NCC BẢO TRÌ", "NĂM SẢN XUẤT", "HẠN BẢO HÀNH", "HÌNH THỨC", "TẦN SUẤT BẢO TRÌ", "TÌNH TRẠNG"]),
            r(&["A0001", "ÂM THANH", "AMPLY", "TOA .01", "AMPLIER TOA", "LOBBY", "", "", "", "", "", "Không áp dụng"]),
            r(&["A0002", "ÂM THANH", "AMPLY", "TOA .01", "AMPLIER TOA", "FOYER FELIX", "", "", "", "", "", ""]),
            r(&["", "", "", "", "", ""]),
            r(&["A0003", "ÂM THANH", "AMPLY", "JBL .01", "Amply CSMA-2120", "MỞ NHẠC BACKGROUND", "", "Cty X", "", "", "", "6 tháng", "Tốt"]),
        ]
    }

    #[test]
    fn date_formats() {
        let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd);
        assert_eq!(parse_date("23/12/2024"), d(2024, 12, 23));
        assert_eq!(parse_date("5/1/2025"), d(2025, 1, 5));
        assert_eq!(parse_date("05/01/2025 08:30"), d(2025, 1, 5));
        assert_eq!(parse_date("2025-01-05"), d(2025, 1, 5));
        assert_eq!(parse_date("31/02/2025"), None);
        assert_eq!(parse_date("5/1/25"), None);
        assert_eq!(parse_date("hello"), None);
        assert_eq!(parse_date(""), None);
        assert_eq!(parse_date("1/2"), None);
    }

    #[test]
    fn frequency_rules() {
        assert_eq!(classify_frequency("6 tháng"), Frequency::Months(6));
        assert_eq!(classify_frequency("12 tháng").label_and_months(), ("1 năm".to_string(), Some(12)));
        assert_eq!(classify_frequency("Không áp dụng").label_and_months(), ("Không áp dụng".to_string(), None));
        assert_eq!(classify_frequency("KHÔNG ÁP DỤNG"), Frequency::NotApplicable);
        assert_eq!(classify_frequency("").label_and_months(), ("Chưa đặt".to_string(), None));
        assert_eq!(classify_frequency("  ").label_and_months(), ("Chưa đặt".to_string(), None));
        let f = classify_frequency("hàng quý");
        assert_eq!(f, Frequency::Unknown("hàng quý".to_string()));
        assert_eq!(f.label_and_months(), ("Chưa đặt".to_string(), None)); // và có cảnh báo khi đọc dòng
        // Form thiết bị: nhận 2 nhãn mới, vẫn từ chối chữ lạ và ô trống
        assert_eq!(frequency_from_label("Chưa đặt"), Some(("Chưa đặt".to_string(), None)));
        assert_eq!(frequency_from_label("Không áp dụng"), Some(("Không áp dụng".to_string(), None)));
        assert_eq!(frequency_from_label("3 Tháng"), Some(("3 tháng".to_string(), Some(3))));
        assert_eq!(frequency_from_label("7 ngày"), None);
        assert_eq!(frequency_from_label(""), None);
    }

    #[test]
    fn fingerprints_ignore_case_spacing_and_count_repeats() {
        assert_eq!(fingerprint(&["a", " B  c "]), fingerprint(&["A", "b c"]));
        assert_ne!(fingerprint(&["a", "b"]), fingerprint(&["ab", ""]));
        let fps = with_occurrence(vec!["x".into(), "y".into(), "x".into()]);
        assert_eq!(fps, vec!["x#1", "y#1", "x#2"]);
    }

    #[test]
    fn maps_columns_by_name_not_letter() {
        // Tiêu đề bị đảo thứ tự: vẫn ghép đúng
        let header = r(&["TÊN THIẾT BỊ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "TẦN SUẤT BẢO TRÌ"]);
        let m = map_columns(Kind::Equipment, &header).unwrap();
        assert_eq!(m.idx("code"), Some(1));
        assert_eq!(m.idx("name"), Some(0));
        assert_eq!(m.idx("model_code"), None);
        let err = map_columns(Kind::Equipment, &r(&["ID THIẾT BỊ", "TÊN"])).unwrap_err();
        assert!(err.contains("NHÓM THIẾT BỊ") && err.contains("TÊN THIẾT BỊ"), "{err}");
        // "Tình Trạng/ Mã lỗi" của sheet sửa chữa khớp dù khác hoa thường và khoảng trắng
        let h = r(&["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "Tình Trạng/ Mã lỗi"]);
        assert!(map_columns(Kind::RepairLog, &h).is_ok());
        let h2 = r(&["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "tình trạng/mã lỗi"]);
        assert!(map_columns(Kind::RepairLog, &h2).is_ok());
    }

    #[test]
    fn parses_equipment_sheet_like_the_screenshot() {
        let p = parse_equipment(&equipment_sheet(), 1).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.blank_rows, 1);
        let a1 = &p.rows[0];
        assert_eq!((a1.code.as_str(), a1.group.as_str()), ("A0001", "ÂM THANH"));
        assert_eq!(a1.type_label.as_deref(), Some("AMPLY"));
        assert_eq!(a1.device_code.as_deref(), Some("TOA .01"));
        assert_eq!(a1.model_code, None); // cột MODEL trống
        assert_eq!(a1.frequency, Frequency::NotApplicable);
        assert_eq!(p.rows[1].frequency, Frequency::Unset);
        assert_eq!(p.rows[2].frequency, Frequency::Months(6));
        // Cột không có chỗ lưu được liệt kê kèm số ô có dữ liệu
        let un: Vec<_> = p.unsaved.iter().map(|(l, h, n)| (l.as_str(), h.as_str(), *n)).collect();
        assert!(un.contains(&("H", "NCC BẢO TRÌ", 1)), "{un:?}");
        assert!(un.contains(&("M", "TÌNH TRẠNG", 1)), "{un:?}");
        assert!(un.contains(&("I", "NĂM SẢN XUẤT", 0)));
        assert!(!un.iter().any(|(l, _, _)| *l == "G"), "MODEL phải được lưu, không nằm trong danh sách bỏ qua");
        assert!(p.issues.is_empty(), "{:?}", p.issues);
    }

    #[test]
    fn equipment_row_errors_duplicates_and_odd_frequency() {
        let mut rows = equipment_sheet();
        rows.push(r(&["A0001", "ÂM THANH", "", "", "Trùng", "", "", "", "", "", "", "3 tháng"]));
        rows.push(r(&["A0009", "", "", "", "Thiếu nhóm"]));
        rows.push(r(&["A0010", "NƯỚC", "", "", "Bơm", "", "", "", "", "", "", "hàng quý"]));
        let p = parse_equipment(&rows, 1).unwrap();
        let msgs: Vec<String> = p.issues.iter().map(|i| format!("{:?}:{}:{}", i.severity, i.line, i.message)).collect();
        assert!(msgs.iter().any(|m| m.starts_with("Warning:6:") && m.contains("trùng ID")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.starts_with("Error:7:") && m.contains("NHÓM THIẾT BỊ")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.starts_with("Warning:8:") && m.contains("hàng quý")), "{msgs:?}");
        assert_eq!(p.rows.len(), 4); // A0001, A0002, A0003, A0010
        assert!(parse_equipment(&equipment_sheet(), 0).is_err());
        assert!(parse_equipment(&equipment_sheet(), 40).is_err());
    }

    fn existing(code: &str) -> ExistingEquipment {
        ExistingEquipment {
            code: code.into(),
            name: "AMPLIER TOA".into(),
            group: "Âm thanh".into(),
            type_label: Some("AMPLY".into()),
            device_code: None,
            location: Some("LOBBY".into()),
            model_code: Some("M-1".into()),
            frequency_label: "6 tháng".into(),
        }
    }

    #[test]
    fn diff_follows_rule_3() {
        let p = parse_equipment(&equipment_sheet(), 1).unwrap();
        let sheet = &p.rows[0]; // A0001
        let d = diff_equipment(&existing("A0001"), sheet);
        let fields: Vec<&str> = d.iter().map(|c| c.field).collect();
        // Nhóm "Âm thanh" và "ÂM THANH" là một: không đổi. Model trống trong sheet: không xóa model trong app.
        assert_eq!(fields, vec!["mã thiết bị (cột D)"], "{d:?}");
        // Vị trí khác -> sheet thắng
        let mut e = existing("A0001");
        e.location = Some("Sảnh".into());
        e.name = "Tên cũ".into();
        let f: Vec<&str> = diff_equipment(&e, sheet).iter().map(|c| c.field).collect();
        assert_eq!(f, vec!["tên", "vị trí", "mã thiết bị (cột D)"]);
        // Sheet để trống vị trí -> sheet thắng (xóa vị trí trong app), có ghi nhật ký trước/sau
        let mut blank_loc = sheet.clone();
        blank_loc.location = None;
        let c = diff_equipment(&existing("A0001"), &blank_loc);
        assert!(c.iter().any(|c| c.field == "vị trí" && c.before.as_deref() == Some("LOBBY") && c.after.is_none()));
        // Tần suất không bao giờ nằm trong diff
        assert!(!c.iter().any(|c| c.field.contains("tần suất")));
    }

    #[test]
    fn plan_lists_new_changed_unchanged_and_missing() {
        let p = parse_equipment(&equipment_sheet(), 1).unwrap();
        let mut a1 = existing("a0001"); // khác hoa thường vẫn là một thiết bị
        a1.device_code = Some("TOA .01".into());
        let a2 = ExistingEquipment { location: Some("Cũ".into()), device_code: Some("TOA .01".into()), ..existing("A0002") };
        let old = ExistingEquipment { code: "Z9".into(), ..existing("Z9") };
        let hidden: HashSet<String> = [key("A0003")].into_iter().collect();
        let plan = plan_equipment(&[a1, a2, old], &hidden, &p.rows);
        assert_eq!(plan.unchanged, 1);
        assert_eq!(plan.updates.len(), 1);
        assert_eq!(plan.updates[0].0, 1);
        assert_eq!(plan.inserts, vec![2]);
        assert_eq!(plan.not_in_sheet, vec!["Z9".to_string()]);
        // Cảnh báo thiết bị từng bị ẩn, và ghi chú tần suất khác nhau (A0001: app "6 tháng", sheet "Không áp dụng")
        let msgs: Vec<&str> = plan.issues.iter().map(|i| i.message.as_str()).collect();
        assert!(msgs.iter().any(|m| m.contains("đã bị ẩn")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("giữ nguyên tần suất")), "{msgs:?}");
    }

    fn maintenance_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "HÌNH ẢNH", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"]),
            r(&["11/12/2024", "BN001", "NƯỚC", "BỒN NƯỚC", "Bể nước sinh hoạt", "Tầng trệt", "Bảo trì định kỳ"]),
            r(&["23/12/2024", "BN002", "NƯỚC", "BỒN NƯỚC", "Bồn nước 15m3", "BOH tầng 9", "Bảo trì định kỳ"]),
            r(&["23/12/2024", "BN002", "NƯỚC", "BỒN NƯỚC", "Bồn nước 15m3", "BOH tầng 9", "Bảo trì định kỳ"]),
            r(&["bad", "BN003"]),
            r(&["24/12/2024", ""]),
        ]
    }

    #[test]
    fn maintenance_rows_dedupe_and_errors() {
        let p = parse_maintenance(&maintenance_sheet(), 1).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.issues.iter().filter(|i| matches!(i.severity, crate::server::import::report::Severity::Error)).count(), 2);
        // Hai dòng giống hệt: vân tay khác nhau nhờ số lần xuất hiện, và ổn định giữa các lần đọc
        assert_ne!(p.rows[1].fingerprint, p.rows[2].fingerprint);
        let again = parse_maintenance(&maintenance_sheet(), 1).unwrap();
        assert_eq!(p.rows[1].fingerprint, again.rows[1].fingerprint);
        let existing: HashSet<String> = [p.rows[0].fingerprint.clone(), p.rows[1].fingerprint.clone()].into_iter().collect();
        let plan = plan_maintenance(&existing, &p.rows);
        assert_eq!(plan.inserts, vec![2]);
        assert_eq!(plan.unchanged, 2);
    }

    fn repair_sheet() -> Vec<Vec<String>> {
        vec![
            r(&["NGÀY GHI NHẬN", "NGÀY BẮT ĐẦU SỬA CHỮA", "NGÀY HOÀN THÀNH SỬA CHỮA", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "Tình Trạng/ Mã lỗi", "NGUYÊN NHÂN", "PHƯƠNG ÁN SỬA CHỮA", "TÌNH TRẠNG SAU SỬA CHỮA", "NGƯỜI NHẬP", "NGƯỜI HỖ TRỢ", "GHI CHÚ"]),
            r(&["26/12/2024", "", "", "TDPP0001", "Tủ phân phối", "Phòng điện trung tâm", "Mất điện tủ MSB 1", "Do thiết bị Even"]),
            r(&["05/01/2025", "", "", "", "Mở đèn đón sớm hơn so với yêu cầu của Cô Dâu", "", "Chương trình brief không đúng"]),
            r(&["10/01/2025", "", "", "TMK0005", "Thang máy khách 5", "Trục AB 9-10", "Lỗi tiếp điểm"]),
        ]
    }

    #[test]
    fn repairs_without_id_are_imported_and_progress_updates_not_duplicate() {
        let p = parse_repairs(&repair_sheet(), 1).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert_eq!(p.rows[1].code, None);
        assert_eq!(p.rows[1].name, "Mở đèn đón sớm hơn so với yêu cầu của Cô Dâu");
        assert!(p.issues.iter().any(|i| i.line == 3 && i.message.contains("Không có ID")));

        // Lần đầu: cả 3 dòng là mới. Lưu lại tiến độ như database.
        let mut db: HashMap<String, RepairProgress> =
            p.rows.iter().map(|r| (r.fingerprint.clone(), r.progress())).collect();
        assert_eq!(plan_repairs(&db, &p.rows), RepairPlan { inserts: vec![], updates: vec![], unchanged: 3 });

        // Người dùng điền ngày hoàn thành + phương án ở sheet: vẫn là CÙNG dòng (vân tay không đổi), chỉ cập nhật tiến độ
        let mut sheet = repair_sheet();
        // Google trả dòng "ragged" (bỏ ô trống ở cuối): nới dòng ra trước khi điền ô cuối
        sheet[1].resize(13, String::new());
        sheet[1][2] = "28/12/2024".into();
        sheet[1][8] = "Thay aptomat".into();
        let p2 = parse_repairs(&sheet, 1).unwrap();
        assert_eq!(p2.rows[0].fingerprint, p.rows[0].fingerprint);
        let plan = plan_repairs(&db, &p2.rows);
        assert_eq!((plan.inserts.len(), plan.updates.clone(), plan.unchanged), (0, vec![0], 2));

        // Sửa chữ ở cột G (thuộc vân tay) thì thành dòng mới: hạn chế đã thống nhất
        sheet[2][6] = "Chương trình brief sai".into();
        let p3 = parse_repairs(&sheet, 1).unwrap();
        db.insert(p2.rows[0].fingerprint.clone(), p2.rows[0].progress());
        let plan3 = plan_repairs(&db, &p3.rows);
        assert_eq!(plan3.inserts, vec![1]);
    }

    #[test]
    fn repair_requires_recorded_date() {
        let mut s = repair_sheet();
        s.push(r(&["", "", "", "X1", "Máy", "", "Hỏng"]));
        let p = parse_repairs(&s, 1).unwrap();
        assert_eq!(p.rows.len(), 3);
        assert!(p.issues.iter().any(|i| i.line == 5 && i.message.contains("NGÀY GHI NHẬN")));
    }

    #[test]
    fn unknown_ids_are_counted_once_per_code() {
        let known: HashSet<String> = [key("BN001")].into_iter().collect();
        let entries = vec![
            ("BN001", Some("a"), None),
            ("bn002", None, Some("BOH")),
            ("BN002", Some("Bồn 15m3"), None),
            (" ", None, None),
            ("TMK0005", Some("Thang máy"), Some("Trục AB")),
        ];
        let u = unknown_ids(&known, entries.into_iter());
        assert_eq!(u.len(), 2);
        assert_eq!((u[0].code.as_str(), u[0].rows), ("bn002", 2));
        assert_eq!(u[0].name.as_deref(), Some("Bồn 15m3"));
        assert_eq!(u[0].location.as_deref(), Some("BOH"));
        assert_eq!(u[1].code, "TMK0005");
    }
}
