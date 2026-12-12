use leptos::prelude::*;

/// Bộ đếm dùng chung: số nơi đang chờ lâu (chuyển trang, khung xương của bảng...). Chỉ có MỘT vòng xoay
/// (`SlowSpinner`) được vẽ ở gốc ứng dụng, nên dù nhiều nơi cùng chờ vẫn chỉ thấy một vòng, luôn nằm ở góc màn hình
/// (nếu vẽ trong khung trang có `backdrop-blur`, `position: fixed` sẽ bị kẹt vào góc của khung và thành hai vòng).
#[derive(Clone, Copy)]
pub struct SlowCount(RwSignal<u32>);

impl SlowCount {
    pub fn new() -> Self {
        Self(RwSignal::new(0))
    }
}

impl Default for SlowCount {
    fn default() -> Self {
        Self::new()
    }
}

/// Đặt ở nơi đang chờ dữ liệu. Sau `after_ms` mili giây vẫn còn hiện thì báo "đang chờ lâu" (tăng bộ đếm); khi bị gỡ khỏi
/// trang thì tự giảm. Bộ hẹn giờ nằm trong Effect (không bao giờ chạy trên server), nên HTML từ server và lúc hydrate khớp nhau.
#[component]
pub fn SlowHint(#[prop(default = 2000)] after_ms: u64) -> impl IntoView {
    let count = use_context::<SlowCount>();
    Effect::new(move |_| {
        let counted = StoredValue::new(false);
        let handle = set_timeout_with_handle(
            move || {
                if let Some(c) = count {
                    counted.set_value(true);
                    c.0.update(|n| *n += 1);
                }
            },
            std::time::Duration::from_millis(after_ms),
        )
        .ok();
        on_cleanup(move || {
            if let Some(h) = handle {
                h.clear();
            }
            if counted.get_value() {
                if let Some(c) = count {
                    c.0.update(|n| *n = n.saturating_sub(1));
                }
            }
        });
    });
}

/// Vòng tròn xoay duy nhất ở góc phải phía dưới màn hình (kiểu dáng `.slow-spinner` trong style/tailwind.css).
/// Đặt một lần ở gốc ứng dụng, NGOÀI mọi khung có hiệu ứng làm mờ.
#[component]
pub fn SlowSpinner() -> impl IntoView {
    let count = expect_context::<SlowCount>();
    view! {
        {move || (count.0.get() > 0).then(|| view! {
            <div class="slow-spinner" role="status" aria-label="Đang tải dữ liệu">
                <span class="slow-spinner__ring"></span>
            </div>
        })}
    }
}
