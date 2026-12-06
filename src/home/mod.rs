//! Homepage ("/"): standalone dark dashboard (top bar, menu, KPI cards, panels, footer).
pub mod config;
pub mod kpi;
pub mod widgets;

use leptos::prelude::*;

use crate::api::dashboard::dashboard_data;
use crate::browser::hard_navigate;
use crate::components::app_header::{now_hhmm, AppHeader};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::state::{AppState, UserContext};
use config::{FOOTER_RIGHT, PANELS};
use kpi::KpiRow;
use widgets::PanelFrame;

#[component]
pub fn HomePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let user = expect_context::<UserContext>();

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
            <main class="flex-1 space-y-4 px-4 py-4 lg:px-6">
                <Transition fallback=|| view! { <TableSkeleton /> }>
                    {move || {
                        data.get().map(|r| match r {
                            Ok(d) => view! { <KpiRow data=d /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được số liệu." message=e.to_string() /> }.into_any(),
                        })
                    }}
                </Transition>
                <div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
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
