//! Cài đặt → Nguồn dữ liệu (ADMIN): mọi nơi lấy dữ liệu vào ứng dụng, tách hai nhóm.
//! - Google Sheet: danh sách thiết bị, lịch sử bảo trì, sửa chữa và lịch Banquet (khai báo, kiểm tra kết nối, đồng bộ).
//! - Mail: quét hộp thư lấy phiếu lịch tiệc.

use leptos::prelude::*;

use super::settings_mail::MailScanPanel;
use super::settings_sheets::SheetSourcesPanel;

const GROUP_TITLE: &str = "mb-1 text-sm font-semibold uppercase tracking-wide text-slate-300";

#[component]
pub fn DataSourcesPanel() -> impl IntoView {
    view! {
        <section class="mb-8">
            <h2 class=GROUP_TITLE>"Google Sheet"</h2>
            <p class="mb-4 text-xs text-slate-400">
                "Các sheet cấp dữ liệu cho Bảo trì và lịch Banquet. Mọi nút đồng bộ nằm ở đây, các trang Lịch và Banquet chỉ để xem."
            </p>
            <SheetSourcesPanel />
        </section>
        <section>
            <h2 class=GROUP_TITLE>"Mail"</h2>
            <p class="mb-4 text-xs text-slate-400">"Hộp thư nhận phiếu lịch tiệc."</p>
            <MailScanPanel />
        </section>
    }
}
