//! Homepage ("/", cũng mở được ở "/overview"): standalone dark dashboard (top bar, menu, KPI cards, panels, footer).
pub mod config;
pub mod kpi;
pub mod widgets;

use leptos::prelude::*;

use crate::api::dashboard::dashboard_data;
use crate::browser::hard_navigate;
use crate::components::app_header::{now_hhmm, AppHeader};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::year_select::YearSelect;
use crate::state::{app_visible, AppState, AppsContext, UserContext};
use leptos_router::components::A;
use config::{FOOTER_RIGHT, PANELS};
use kpi::KpiRow;
use widgets::PanelFrame;

#[component]
pub fn HomePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();

    // Same safety net as Frame: session expired while the page is open.
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    let data = Resource::new(move || state.year.get(), |y| dashboard_data(y, None));

    let loaded_at = RwSignal::new("--:--".to_string());
    Effect::new(move |_| {
        if data.get().is_some() {
            loaded_at.set(now_hhmm());
        }
    });

    view! {
        <div class="flex min-h-screen flex-col overflow-x-hidden bg-[#0a0f1c] text-slate-100">
            <AppHeader />
            // Điện thoại: lề hẹp để thấy được nhiều nội dung chính hơn
            <main class="flex-1 space-y-3 px-2 py-2 sm:space-y-4 sm:px-4 sm:py-4 lg:px-6">
                // Số liệu thuộc app Bảo trì: khi app đó tắt hoặc không đủ quyền thì báo rõ thay vì hiện lỗi tải
                {move || (!app_visible(apps, Some("maintenance"))).then(|| view! {
                    <p class="rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-sm text-amber-200" role="status">
                        "Ứng dụng Bảo trì đang tắt hoặc bạn chưa có quyền dùng. Chọn ứng dụng khác ở "
                        <A href="/apps" attr:class="underline">"Tất cả ứng dụng"</A>
                        "."
                    </p>
                })}
                <div class="flex justify-end">
                    <YearSelect />
                </div>
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || {
                        data.get().map(|r| match r {
                            Ok(d) => view! { <KpiRow data=d /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được số liệu." message=e.to_string() /> }.into_any(),
                        })
                    }}
                </Transition>
                <div class="grid grid-cols-1 gap-3 sm:gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {PANELS.iter().map(|p| view! { <PanelFrame panel=p /> }).collect_view()}
                </div>
            </main>
            <HomeFooter loaded_at=loaded_at.into() />
        </div>
    }
}

#[component]
fn HomeFooter(loaded_at: Signal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    view! {
        <footer class="flex flex-wrap items-center justify-between gap-2 border-t border-white/10 px-4 py-2 text-[11px] uppercase tracking-widest text-slate-500 lg:px-6">
            <span class="flex items-center gap-2">
                <span class="size-2 rounded-full bg-emerald-400"></span>
                {move || format!("HỆ THỐNG ỔN ĐỊNH • CẬP NHẬT {} • NĂM {}", loaded_at.get(), state.year.get())}
            </span>
            <span>{FOOTER_RIGHT}</span>
        </footer>
    }
}
