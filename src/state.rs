use leptos::prelude::*;

use crate::api::apps::AppCard;
use crate::api::auth::CurrentUser;

/// Các năm hiển thị trong ô chọn năm. Sẽ lấy từ database ở phase sau.
pub const YEARS: [i32; 3] = [2026, 2027, 2028];

/// Kế hoạch năm trong file CSV là năm 2027.
pub const DEFAULT_YEAR: i32 = 2027;

/// Trạng thái toàn ứng dụng, chia sẻ qua context.
#[derive(Clone, Copy)]
pub struct AppState {
    pub year: RwSignal<i32>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            year: RwSignal::new(DEFAULT_YEAR),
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
