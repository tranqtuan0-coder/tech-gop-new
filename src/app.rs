use leptos::prelude::*;
use leptos_meta::{provide_meta_context, HashedStylesheet, MetaTags, Title};
use leptos_router::{
    components::{ParentRoute, Route, Router, RoutingProgress, Routes},
    path,
};

use crate::api::apps::{my_apps, my_features};
use crate::api::auth::current_user;
use crate::components::layout::{AppLayout, Frame};
use crate::components::slow_hint::{RoutingMarker, SlowSpinner};
use crate::pages::{
    annual::AnnualPage, change_password::ChangePasswordPage, dashboard::DashboardPage,
    equipment::EquipmentPage, equipment_detail::EquipmentDetailPage, history::HistoryPage, repairs::RepairsPage,
    import_export::ImportExportPage, login::LoginPage, monthly::MonthlyPage,
    not_found::NotFoundPage, settings::SettingsPage,
};
use crate::state::{AppState, AppsContext, FeaturesContext, UserContext};
use crate::components::toast::Toasts;
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="vi">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
                <AutoReload options=options.clone() />
                <HashedStylesheet options=options.clone() id="leptos"/>
                <HydrationScripts options/>
                <MetaTags/>
                <link rel="preconnect" href="https://fonts.googleapis.com"/>
                <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>
                <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Chakra+Petch:wght@400;600;700&family=JetBrains+Mono:wght@400;600&display=swap"/>
                <link rel="stylesheet" href="/event-visual.css"/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_context(AppState::new());
    provide_context(Toasts::new());
    // Người dùng hiện tại: tải một lần, mọi trang dùng chung qua context
    let user = Resource::new(|| (), |_| current_user());
    provide_context(UserContext(user));
    // Các app người dùng được vào: menu và trang hub dùng chung
    let apps = Resource::new(|| (), |_| my_apps());
    provide_context(AppsContext(apps));
    // Các tính năng được dùng: ẩn menu con, nút và khối trang chủ của tính năng bị tắt
    let features = Resource::new(|| (), |_| my_features());
    provide_context(FeaturesContext(features));

    // Cờ "đang chuyển trang": Router bật khi bắt đầu điều hướng, tắt khi trang mới đã tải xong
    let (is_routing, set_is_routing) = signal(false);

    view! {
        <Title text="Quản lý bảo trì thiết bị"/>

        <Router set_is_routing>
            // Thanh tiến trình mảnh ở mép trên + vòng tròn xoay ở góc phải dưới khi chờ lâu
            <div class="route-progress">
                <RoutingProgress is_routing max_time=std::time::Duration::from_millis(1500) />
            </div>
            {move || is_routing.get().then(|| view! { <RoutingMarker /> })}
            // Vòng xoay duy nhất của cả ứng dụng: hiện khi có khung xương/dấu chuyển trang (data-slow-hint) nằm trên trang >= 2 giây
            <SlowSpinner />
            // Đường dẫn không khớp route nào (và không phải file tĩnh) -> trang 404 trong khung giao diện
            <Routes fallback=|| view! { <Frame><NotFoundPage /></Frame> }>
                // Hai trang này không có sidebar/header
                // "/" là trang Tổng quan (KPI) như cũ. Danh sách ứng dụng (hub) ở /apps; trên điện thoại chọn ứng dụng
                // bằng nút dropdown ở thanh dưới cùng. /overview là đường dẫn cũ của Tổng quan, giữ lại để không gãy liên kết.
                <Route path=path!("/") view=crate::home::HomePage/>
                <Route path=path!("/overview") view=crate::home::HomePage/>
                <Route path=path!("/apps") view=crate::pages::hub::HubPage/>
                <Route path=path!("/login") view=LoginPage/>
                <Route path=path!("/change-password") view=ChangePasswordPage/>

                // Mọi trang còn lại nằm trong AppLayout (dock + thanh trên)
                <ParentRoute path=path!("") view=AppLayout>
                    <Route path=path!("/dashboard") view=DashboardPage/>
                    <Route path=path!("/equipment") view=EquipmentPage/>
                    <Route path=path!("/equipment/:id") view=EquipmentDetailPage/>
                    <Route path=path!("/maintenance/annual") view=AnnualPage/>
                    <Route path=path!("/maintenance/monthly") view=MonthlyPage/>
                    <Route path=path!("/maintenance/history") view=HistoryPage/>
                    <Route path=path!("/maintenance/repairs") view=RepairsPage/>
                    <Route path=path!("/import-export") view=ImportExportPage/>
                    <Route path=path!("/settings") view=SettingsPage/>
                </ParentRoute>
                // Phân hệ Event Visual dùng chung Router và xác thực, nhưng có bố cục riêng.
                <Route path=path!("/events") view=crate::event_visual::app::HomePage/>
                // Quét mail đã chuyển vào Cài đặt → Nguồn dữ liệu; giữ đường dẫn cũ để liên kết cũ vẫn dùng được
                <Route path=path!("/events/admin") view=|| view! {
                    <leptos_router::components::Redirect path="/settings?tab=sources" />
                    <p class="p-6 text-sm text-slate-400">
                        "Quét mail đã chuyển vào "
                        <a class="text-cyan-300 underline" href="/settings?tab=sources">"Cài đặt → Nguồn dữ liệu"</a>"."
                    </p>
                } />
                <Route path=path!("/events/banquet") view=crate::event_visual::app::BanquetPage/>
                <Route path=path!("/events/:id/stage") view=crate::event_visual::app::StageScreen/>
                <Route path=path!("/events/:id") view=crate::event_visual::app::EventPage/>
            </Routes>
        </Router>
    }
}
