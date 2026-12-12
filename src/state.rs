use leptos::prelude::*;

use crate::api::apps::AppCard;
use crate::api::auth::CurrentUser;

/// Các năm hiển thị trong ô chọn năm. Sẽ lấy từ database ở phase sau.
pub const YEARS: [i32; 3] = [2026, 2027, 2028];

/// Năm theo giờ Việt Nam (UTC+7) của một thời điểm tính bằng giây từ 1970-01-01 UTC.
/// Hàm thuần, dùng chung cho server và trình duyệt để hai bên luôn ra cùng một năm khi hydrate.
pub fn year_at_vn(unix_secs: i64) -> i32 {
    let days = (unix_secs + 7 * 3600).div_euclid(86_400);
    // Chuyển số ngày từ 1970-01-01 sang năm dương lịch (thuật toán civil_from_days của H. Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    year as i32
}

/// Đưa năm về trong khoảng ô chọn năm hỗ trợ (`YEARS`).
pub fn clamp_year(year: i32) -> i32 {
    year.clamp(YEARS[0], YEARS[YEARS.len() - 1])
}

/// Năm hiện tại theo giờ Việt Nam; dùng làm năm mặc định của mọi trang.
pub fn current_year() -> i32 {
    #[cfg(feature = "hydrate")]
    let secs = (web_sys::js_sys::Date::now() / 1000.0) as i64;
    #[cfg(all(feature = "ssr", not(feature = "hydrate")))]
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    #[cfg(not(any(feature = "ssr", feature = "hydrate")))]
    let secs = 0i64;
    clamp_year(year_at_vn(secs))
}

/// Trạng thái toàn ứng dụng, chia sẻ qua context.
#[derive(Clone, Copy)]
pub struct AppState {
    /// Năm đang xem. Mặc định là năm hiện tại; trang nào cần đổi năm thì có ô chọn riêng (`YearSelect`).
    pub year: RwSignal<i32>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            year: RwSignal::new(current_year()),
        }
    }
}

/// Người dùng đang đăng nhập (tải một lần mỗi lần mở trang). `None` = chưa đăng nhập.
#[derive(Clone, Copy)]
pub struct UserContext(pub Resource<Result<Option<CurrentUser>, ServerFnError>>);

/// Các app người dùng được vào (đang bật và đúng vai trò). Menu và trang hub dùng chung.
#[derive(Clone, Copy)]
pub struct AppsContext(pub Resource<Result<Vec<AppCard>, ServerFnError>>);

/// Menu chỉ ẩn một mục khi ĐÃ biết chắc app đó không dùng được. Đang tải hoặc lỗi thì giữ nguyên mục
/// (quyền thật vẫn do server chặn), để menu không nhấp nháy.
pub fn app_visible(apps: AppsContext, key: Option<&str>) -> bool {
    let Some(key) = key else { return true };
    match apps.0.get() {
        Some(Ok(list)) => list.iter().any(|a| a.key == key),
        _ => true,
    }
}

/// Các tính năng người dùng được dùng (khóa trong `apps::FEATURES`). Tính năng bị tắt hoặc không đủ quyền thì ẩn.
#[derive(Clone, Copy)]
pub struct FeaturesContext(pub Resource<Result<Vec<String>, ServerFnError>>);

/// Ẩn một mục khi ĐÃ biết chắc tính năng không dùng được; đang tải hoặc lỗi thì giữ nguyên (quyền thật vẫn do server chặn).
pub fn feature_visible(features: FeaturesContext, key: Option<&str>) -> bool {
    let Some(key) = key else { return true };
    match features.0.get() {
        Some(Ok(list)) => list.iter().any(|k| k == key),
        _ => true,
    }
}

/// App còn ít nhất một tính năng người dùng được dùng không (hết thì ẩn luôn mục chính của app trên menu).
/// Đang tải hoặc lỗi thì coi là còn, như `feature_visible`.
pub fn app_has_feature(features: FeaturesContext, app: &str) -> bool {
    match features.0.get() {
        Some(Ok(list)) => list.iter().any(|k| crate::apps::find_feature(k).is_some_and(|f| f.app() == app)),
        _ => true,
    }
}

/// Mục menu (theo đường dẫn) có hiện không: app của nó dùng được VÀ tính năng của nó dùng được.
/// Trang Nhập / Xuất chứa hai tính năng nên hiện khi có ít nhất một trong hai.
pub fn nav_item_visible(apps: AppsContext, features: FeaturesContext, href: &str) -> bool {
    let path = href.split('?').next().unwrap_or(href);
    if !app_visible(apps, crate::apps::app_for_path(path)) {
        return false;
    }
    if path == "/import-export" {
        return feature_visible(features, Some("maintenance.export")) || feature_visible(features, Some("maintenance.import"));
    }
    feature_visible(features, crate::apps::feature_for_path(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_follows_vietnam_time() {
        // 2026-12-31 16:59:59 UTC = 23:59:59 giờ VN: vẫn 2026
        assert_eq!(year_at_vn(1_798_736_399), 2026);
        // 2026-12-31 17:00:00 UTC = 00:00:00 ngày 1/1/2027 giờ VN
        assert_eq!(year_at_vn(1_798_736_400), 2027);
        assert_eq!(year_at_vn(0), 1970);
        // 2024-02-29 (năm nhuận) và 2000-03-01
        assert_eq!(year_at_vn(1_709_164_800), 2024);
        assert_eq!(year_at_vn(951_868_800), 2000);
    }

    #[test]
    fn year_is_clamped_to_supported_range() {
        assert_eq!(clamp_year(2020), YEARS[0]);
        assert_eq!(clamp_year(2027), 2027);
        assert_eq!(clamp_year(2035), YEARS[YEARS.len() - 1]);
    }
}
