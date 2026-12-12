use leptos::prelude::*;

/// Thuộc tính đánh dấu "chỗ này đang chờ dữ liệu". Khung xương của bảng (`TableSkeleton`) và dấu hiệu chuyển trang
/// (`RoutingMarker`) mang thuộc tính này. Vòng xoay chỉ dựa vào việc dấu hiệu CÓ THẬT trên màn hình hay không,
/// KHÔNG dựa vào vòng đời của component.
///
/// Lý do (đã đo trên trình duyệt thật): khi hydrate, Leptos vẫn dựng khung xương của `Suspense`/`Transition` rồi
/// chạy Effect của nó dù dữ liệu đã có sẵn và khung xương không bao giờ được hiện, cũng không bị gỡ. Cách cũ (mỗi
/// khung xương tự tăng một bộ đếm sau 2 giây rồi chờ bị gỡ để giảm) khiến bộ đếm kẹt > 0 và vòng xoay hiện mãi
/// trên trang chủ, Thiết bị, Cài đặt, Dashboard.
pub const SLOW_MARK_ATTR: &str = "data-slow-hint";

/// Chu kỳ kiểm tra (mili giây) và số lần kiểm tra liên tiếp phải thấy dấu hiệu trước khi hiện vòng xoay (8 x 250 = 2 giây).
const TICK_MS: u64 = 250;
const SLOW_TICKS: u32 = 8;

/// Dấu hiệu "đang chuyển trang" (không nhìn thấy). Chỉ được dựng khi `is_routing` đang bật.
#[component]
pub fn RoutingMarker() -> impl IntoView {
    view! { <span data-slow-hint="" class="hidden" aria-hidden="true"></span> }
}

/// Có dấu hiệu chờ nào đang nằm trong trang không. Chỉ có nghĩa ở trình duyệt; phía server luôn là `false`.
fn marker_present() -> bool {
    #[cfg(feature = "hydrate")]
    {
        leptos::prelude::document()
            .query_selector(&format!("[{SLOW_MARK_ATTR}]"))
            .ok()
            .flatten()
            .is_some()
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

/// Vòng tròn xoay duy nhất ở góc phải phía dưới màn hình (kiểu dáng `.slow-spinner` trong style/tailwind.css).
/// Đặt một lần ở gốc ứng dụng, NGOÀI mọi khung có hiệu ứng làm mờ. Hiện khi có dấu hiệu chờ liên tục >= 2 giây,
/// tự tắt ngay khi dấu hiệu biến mất khỏi trang.
#[component]
pub fn SlowSpinner() -> impl IntoView {
    let visible = RwSignal::new(false);
    // Chỉ chạy ở trình duyệt (Effect không chạy khi dựng HTML trên server). Bộ hẹn giờ được gỡ khi component bị gỡ.
    Effect::new(move |_| {
        let waited = StoredValue::new(0u32);
        if let Ok(handle) = set_interval_with_handle(
            move || {
                if marker_present() {
                    waited.update_value(|n| *n = n.saturating_add(1));
                } else {
                    waited.set_value(0);
                }
                let show = waited.get_value() >= SLOW_TICKS;
                if visible.get_untracked() != show {
                    visible.set(show);
                }
            },
            std::time::Duration::from_millis(TICK_MS),
        ) {
            on_cleanup(move || handle.clear());
        }
    });
    view! {
        {move || visible.get().then(|| view! {
            <div class="slow-spinner" role="status" aria-label="Đang tải dữ liệu">
                <span class="slow-spinner__ring"></span>
            </div>
        })}
    }
}
