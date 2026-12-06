use std::path::Path;

use leptos::prelude::LeptosOptions;

/// When hash-files is on, make sure hash.txt sits next to the executable and every hashed
/// file it names exists in <site_root>/<pkg_dir>. Returns a Vietnamese error message otherwise.
pub fn check_hashed_assets(options: &LeptosOptions) -> Result<(), String> {
    if !options.hash_files {
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| format!("Không xác định được vị trí file chạy: {e}"))?;
    let dir = exe.parent().ok_or_else(|| "Không xác định được thư mục file chạy.".to_string())?;
    check_in(dir, options)
}

fn check_in(exe_dir: &Path, options: &LeptosOptions) -> Result<(), String> {
    if !options.hash_files {
        return Ok(());
    }
    let hash_path = exe_dir.join(&*options.hash_file);
    let text = std::fs::read_to_string(&hash_path).map_err(|_| {
        format!(
            "Đang bật LEPTOS_HASH_FILES nhưng không thấy {}. File này phải nằm cạnh file chạy (Dockerfile cần COPY hash.txt).",
            hash_path.display()
        )
    })?;
    let pkg_dir = Path::new(&*options.site_root).join(&*options.site_pkg_dir);
    for ext in ["js", "wasm", "css"] {
        let hash = text
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.trim() == ext)
            .map(|(_, v)| v.trim())
            .filter(|v| !v.is_empty())
            .ok_or_else(|| format!("{} thiếu dòng \"{ext}:\".", hash_path.display()))?;
        let file = pkg_dir.join(format!("{}.{hash}.{ext}", options.output_name));
        if !file.is_file() {
            return Err(format!("Thiếu file giao diện {} (hash.txt nói phải có).", file.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const H: &str = "AbCdEfGhIjKlMnOpQrStUv";

    fn options(site_root: &str, hash: bool) -> LeptosOptions {
        LeptosOptions::builder()
            .output_name("maintenance_dashboard")
            .site_root(site_root.to_string())
            .site_pkg_dir("pkg")
            .hash_files(hash)
            .build()
    }

    fn setup(tag: &str, with_hash_txt: bool, with_wasm: bool) -> (std::path::PathBuf, std::path::PathBuf) {
        let base = std::env::temp_dir().join(format!("assets-test-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let exe = base.join("exe");
        let pkg = base.join("site").join("pkg");
        fs::create_dir_all(&exe).unwrap();
        fs::create_dir_all(&pkg).unwrap();
        if with_hash_txt {
            fs::write(exe.join("hash.txt"), format!("js: {H}\nwasm: {H}\ncss: {H}\n")).unwrap();
        }
        for ext in ["js", "css"] {
            fs::write(pkg.join(format!("maintenance_dashboard.{H}.{ext}")), "x").unwrap();
        }
        if with_wasm {
            fs::write(pkg.join(format!("maintenance_dashboard.{H}.wasm")), "x").unwrap();
        }
        (base, exe)
    }

    #[test]
    fn disabled_is_ok() {
        let o = options("/nonexistent", false);
        assert!(check_in(Path::new("/nonexistent"), &o).is_ok());
    }

    #[test]
    fn complete_layout_is_ok() {
        let (base, exe) = setup("ok", true, true);
        let o = options(base.join("site").to_str().unwrap(), true);
        assert!(check_in(&exe, &o).is_ok());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn missing_hash_txt_fails() {
        let (base, exe) = setup("nohash", false, true);
        let o = options(base.join("site").to_str().unwrap(), true);
        let err = check_in(&exe, &o).unwrap_err();
        assert!(err.contains("hash.txt"), "{err}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn missing_wasm_fails() {
        let (base, exe) = setup("nowasm", true, false);
        let o = options(base.join("site").to_str().unwrap(), true);
        let err = check_in(&exe, &o).unwrap_err();
        assert!(err.contains(".wasm"), "{err}");
        let _ = fs::remove_dir_all(&base);
    }
}
