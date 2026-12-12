use leptos::prelude::*;
use leptos_router::components::Outlet;

use super::app_header::AppHeader;
use super::breadcrumb::Breadcrumb;
use crate::browser::hard_navigate;
use crate::state::UserContext;
use super::toast::ToastHost;
/// Khung giao diện chung: nền, thanh tiêu đề chung và vùng nội dung.
#[component]
pub fn Frame(children: Children) -> impl IntoView {
    let user = expect_context::<UserContext>();

    // Lớp bảo vệ chính nằm ở server. Đây chỉ là lớp phụ cho trường hợp phiên hết hạn
    // trong lúc trình duyệt đang mở sẵn.
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    view! {
        <div class="min-h-screen bg-[#faf7f2]">
            <AppHeader />
            // Khung sáng: bảng màu đảo `.theme-warm` (style/tailwind.css); text-slate-100 ở đây = chữ đậm
            <div class="theme-warm relative overflow-x-hidden text-slate-100">
                // Hai vệt sáng mờ phía sau để nền không bị phẳng
                <div class="pointer-events-none fixed -top-40 left-1/3 size-[40rem] rounded-full bg-cyan-500/10 blur-3xl"></div>
                <div class="pointer-events-none fixed -bottom-40 right-0 size-[36rem] rounded-full bg-blue-600/10 blur-3xl"></div>

                <ToastHost />

                // Điện thoại: không viền, không bo góc, lề 8px để nội dung chiếm hết bề ngang màn hình.
                // Từ màn hình `sm` (640px) trở lên: khung bo tròn như cũ.
                // KHÔNG thêm `backdrop-blur`/`transform`/`filter` vào khung này: chúng làm `position: fixed`
                // bên trong (hộp thoại, thanh nổi, vòng tải) tính theo khung thay vì theo màn hình.
                <main class="relative px-0 pb-6 pt-2 sm:px-4 sm:pb-10 sm:pt-6 lg:px-6">
                    <div class="mx-auto max-w-7xl animate-fade-up rounded-none border-0 bg-transparent px-2 py-3 shadow-none sm:rounded-[2rem] sm:border sm:border-white/10 sm:bg-white/[0.03] sm:p-5 sm:shadow-[0_10px_40px_rgba(28,25,23,0.08)] lg:p-8">
                        <Breadcrumb />
                        {children()}
                    </div>
                </main>
            </div>
        </div>
    }
}

/// Khung dùng cho các trang có route; nội dung từng trang chèn vào Outlet.
#[component]
pub fn AppLayout() -> impl IntoView {
    view! {
        <Frame>
            <Outlet />
        </Frame>
    }
}