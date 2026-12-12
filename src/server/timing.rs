//! Đo thời gian xử lý của server cho mỗi yêu cầu, để biết chậm ở đâu (server hay mạng / tải file giao diện).
//!
//! - Gắn tiêu đề `Server-Timing: app;dur=<ms>` vào mọi phản hồi: mở DevTools → Network → chọn một yêu cầu → Timing
//!   sẽ thấy dòng "app" (thời gian server xử lý). So với "Waiting for server response": phần chênh là mạng/hàng đợi.
//! - Yêu cầu xử lý quá `SLOW_MS` thì ghi một dòng vào log (Render → Logs) để tra lại sau.
use std::time::{Duration, Instant};

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;

const SLOW_MS: u128 = 1000;

pub async fn timing_layer(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let mut response = next.run(request).await;
    let elapsed = started.elapsed();
    if let Ok(v) = HeaderValue::from_str(&server_timing_value(elapsed)) {
        response.headers_mut().insert("server-timing", v);
    }
    // File tĩnh (/pkg/...) không ghi log: chỉ quan tâm trang và hàm server
    if elapsed.as_millis() >= SLOW_MS && !path.starts_with("/pkg/") {
        eprintln!("Yêu cầu chậm: {method} {path} mất {} ms", elapsed.as_millis());
    }
    response
}

fn server_timing_value(d: Duration) -> String {
    format!("app;dur={:.1}", d.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_value_is_milliseconds() {
        assert_eq!(server_timing_value(Duration::from_millis(1500)), "app;dur=1500.0");
        assert_eq!(server_timing_value(Duration::from_micros(2500)), "app;dur=2.5");
    }
}
