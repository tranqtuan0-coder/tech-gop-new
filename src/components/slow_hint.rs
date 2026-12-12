use leptos::prelude::*;

/// Hiện một vòng tròn xoay ở góc phải phía dưới màn hình nếu còn đang tải sau `after_ms` mili giây
/// (kiểu dáng ở `.slow-spinner` trong style/tailwind.css). Không có chữ: người dùng thấy ngay là đang tải.
/// Bộ hẹn giờ nằm trong Effect (không bao giờ chạy trên server), nên HTML từ server và lúc hydrate đều bắt đầu ở trạng thái ẩn.
#[component]
pub fn SlowHint(#[prop(default = 2000)] after_ms: u64) -> impl IntoView {
    let show = RwSignal::new(false);
    Effect::new(move |_| {
        let handle = set_timeout_with_handle(
            move || show.set(true),
            std::time::Duration::from_millis(after_ms),
        )
        .ok();
        on_cleanup(move || {
            if let Some(h) = handle {
                h.clear();
            }
        });
    });
    view! {
        {move || show.get().then(|| view! {
            <div class="slow-spinner" role="status" aria-label="Đang tải dữ liệu">
                <span class="slow-spinner__ring"></span>
            </div>
        })}
    }
}
