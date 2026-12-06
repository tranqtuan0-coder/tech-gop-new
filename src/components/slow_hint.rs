use leptos::prelude::*;

/// Shows a small "connecting to the database" line if still mounted after `after_ms`.
/// The timer lives in an Effect (never runs on the server), so server HTML and hydration both start hidden.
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
            <p class="slow-hint mt-2 text-xs text-slate-400" role="status">
                "Đang kết nối cơ sở dữ liệu… lần đầu sau khi rỗi có thể mất 5–10 giây."
            </p>
        })}
    }
}
