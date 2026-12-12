//! Hub ứng dụng: mỗi hàm server phải nằm đúng app của nó, nếu không việc tắt app sẽ không chặn được hàm đó
//! (hoặc chặn nhầm sang app khác). Test này đọc mã nguồn, giống tests/security_audit.rs.

use std::fs;
use std::path::PathBuf;

use maintenance_dashboard::apps::APPS;

/// File trong src/api -> app sở hữu. `None` = phần lõi (không bị chặn bởi bất kỳ công tắc nào).
fn app_of_api_file(file: &str) -> Option<Option<&'static str>> {
    Some(match file {
        "annual.rs" | "dashboard.rs" | "equipment.rs" | "history.rs" | "import.rs" | "monthly.rs" | "sheet_sync.rs" => {
            Some("maintenance")
        }
        "auth.rs" | "settings.rs" | "sheet_sources.rs" | "apps.rs" => None,
        _ => return None,
    })
}

/// Ngoại lệ theo tên hàm: thuộc phần lõi dù nằm trong file của một app (thanh trên dùng chung cho mọi app).
const CORE_FUNCTIONS: &[&str] = &["current_month", "current_user"];

fn app_of_event_fn(name: &str) -> Option<Option<&'static str>> {
    Some(match name {
        "load_week" | "get_event" | "get_stage" => Some("events"),
        "load_banquet" | "load_banquet_week" | "upcoming_banquet" | "preview_banquet_sync" | "commit_banquet_sync" => Some("banquet"),
        "refresh_mail" | "scan_mail" => Some("mail"),
        "current_user" => None,
        _ => return None,
    })
}

struct Found {
    file: String,
    name: String,
    attr: String,
}

fn scan(path: &PathBuf, out: &mut Vec<Found>) {
    let text = fs::read_to_string(path).expect("không đọc được file");
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if !line.trim_start().starts_with("#[server") {
            continue;
        }
        let name = lines[i + 1..]
            .iter()
            .find_map(|l| l.split("async fn ").nth(1))
            .and_then(|rest| rest.split('(').next())
            .expect("không đọc được tên hàm")
            .trim()
            .to_string();
        out.push(Found {
            file: path.to_string_lossy().to_string(),
            name,
            attr: line.trim().to_string(),
        });
    }
}

fn all_server_functions() -> Vec<Found> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<PathBuf> = fs::read_dir(root.join("api"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    files.push(root.join("event_visual").join("api.rs"));
    let mut out = Vec::new();
    for f in &files {
        scan(f, &mut out);
    }
    out
}

#[test]
fn every_server_function_has_the_prefix_of_its_app() {
    let fns = all_server_functions();
    assert!(fns.len() > 40, "đọc được quá ít hàm server: {}", fns.len());
    let mut problems = Vec::new();
    for f in &fns {
        let expected: Option<&str> = if f.file.ends_with("event_visual/api.rs") {
            match app_of_event_fn(&f.name) {
                Some(app) => app,
                None => {
                    problems.push(format!("{}: hàm {} chưa được xếp vào app nào", f.file, f.name));
                    continue;
                }
            }
        } else {
            let file = f.file.rsplit('/').next().unwrap();
            match app_of_api_file(file) {
                Some(app) if CORE_FUNCTIONS.contains(&f.name.as_str()) => {
                    let _ = app;
                    None
                }
                Some(app) => app,
                None => {
                    problems.push(format!("{file}: file chưa được xếp vào app nào (sửa app_of_api_file)"));
                    continue;
                }
            }
        };
        match expected {
            Some(key) => {
                assert!(APPS.iter().any(|a| a.key == key), "app {key} không có trong danh mục");
                let want = format!("prefix = \"/api/{key}\"");
                if !f.attr.contains(&want) {
                    problems.push(format!("{} ({}): thiếu {want}, đang là {}", f.name, f.file, f.attr));
                }
            }
            None => {
                if f.attr.contains("prefix") {
                    problems.push(format!("{} ({}): hàm của phần lõi không được có prefix app", f.name, f.file));
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// App ghi trong `#[server(prefix = "/api/<app>")]`, nếu có.
fn prefix_app(attr: &str) -> Option<&str> {
    attr.split("prefix = \"/api/").nth(1)?.split('"').next()
}

/// Mỗi hàm server của một app phải thuộc đúng một tính năng của chính app đó, để công tắc tính năng không bỏ sót
/// hàm nào và không chặn nhầm sang app khác.
#[test]
fn every_app_function_belongs_to_a_feature_of_the_same_app() {
    use maintenance_dashboard::apps::{find_feature, FEATURE_FNS};

    let fns = all_server_functions();
    let mut problems = Vec::new();
    for f in &fns {
        let Some(app) = prefix_app(&f.attr) else { continue };
        if f.name.ends_with(|c: char| c.is_ascii_digit()) {
            problems.push(format!("{}: tên hàm tận cùng bằng số, sẽ bị nhầm với mã hash trong đường dẫn", f.name));
        }
        let hits: Vec<_> = FEATURE_FNS.iter().filter(|(n, _)| *n == f.name).collect();
        match hits.as_slice() {
            [] => problems.push(format!("{}: chưa thuộc tính năng nào (thêm vào FEATURE_FNS trong src/apps.rs)", f.name)),
            [(_, key)] => match find_feature(key) {
                Some(def) if def.app() == app => {}
                Some(def) => problems.push(format!("{}: prefix app {app} nhưng tính năng {} thuộc {}", f.name, key, def.app())),
                None => problems.push(format!("{}: tính năng {key} không tồn tại", f.name)),
            },
            _ => problems.push(format!("{}: nằm trong FEATURE_FNS nhiều lần", f.name)),
        }
    }
    // Ngược lại: không có dòng thừa trỏ tới hàm không còn tồn tại
    for (name, key) in FEATURE_FNS {
        if !fns.iter().any(|f| f.name == *name && prefix_app(&f.attr).is_some()) {
            problems.push(format!("FEATURE_FNS: {name} -> {key} không có hàm server tương ứng"));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}
