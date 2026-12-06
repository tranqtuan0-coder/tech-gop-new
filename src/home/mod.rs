//! Homepage ("/"): standalone dark dashboard (top bar, menu, KPI cards, panels, footer).
pub mod config;
pub mod kpi;
pub mod widgets;

use leptos::prelude::*;

use crate::api::auth::logout;
use crate::api::dashboard::dashboard_data;
use crate::browser::hard_navigate;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::state::{AppState, UserContext, YEARS};
use config::{APP_NAME, FOOTER_RIGHT, PANELS, SUBTITLE};
use kpi::KpiRow;
use widgets::PanelFrame;

/// Current local time as "hh:mm" (browser only; "--:--" during SSR).
fn now_hhmm() -> String {
    #[cfg(feature = "hydrate")]
    {
        let d = web_sys::js_sys::Date::new_0();
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        "--:--".to_string()
    }
}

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

    let clock = RwSignal::new("--:--".to_string());
    let loaded_at = RwSignal::new("--:--".to_string());
    // Browser only (effects do not run during SSR). The interval is cleared when the page is left.
    Effect::new(move |_| {
        clock.set(now_hhmm());
        if let Ok(handle) = set_interval_with_handle(
            move || clock.set(now_hhmm()),
            std::time::Duration::from_secs(30),
        ) {
            on_cleanup(move || handle.clear());
        }
    });
    Effect::new(move |_| {
        if data.get().is_some() {
            loaded_at.set(now_hhmm());
        }
    });

    let month = move || data.get().and_then(|r| r.ok()).map(|d| d.month.to_string()).unwrap_or_else(|| "--".into());

    view! {
        <div class="flex min-h-screen flex-col overflow-x-hidden bg-[#0a0f1c] text-slate-100">
            <HomeTopbar month=Signal::derive(month) clock=clock.into() />
            <HomeMenu />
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
fn HomeTopbar(month: Signal<String>, clock: Signal<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let user = expect_context::<UserContext>();

    let logout_action = Action::new(|_: &()| async move { logout().await });
    Effect::new(move |_| {
        if logout_action.value().get().is_some() {
            hard_navigate("/login");
        }
    });

    let year_options = YEARS
        .iter()
        .map(|y| {
            let y = *y;
            view! {
                <option class="bg-slate-900" value=y.to_string() selected=move || state.year.get() == y>
                    {y.to_string()}
                </option>
            }
        })
        .collect_view();
    let on_year = move |ev: leptos::ev::Event| {
        if let Ok(y) = event_target_value(&ev).parse::<i32>() {
            state.year.set(y);
        }
    };

    view! {
        <header class="flex flex-wrap items-center justify-between gap-3 border-b border-white/10 px-4 py-3 lg:px-6">
            <div class="flex items-center gap-3">
                <svg viewBox="0 0 32 32" class="size-8" aria-hidden="true">
                    <circle cx="16" cy="16" r="13" fill="none" stroke-width="2" class="stroke-cyan-400" />
                    <circle cx="16" cy="16" r="4" class="fill-cyan-400" />
                </svg>
                <span class="text-sm font-semibold uppercase tracking-[0.2em] text-cyan-300">{APP_NAME}</span>
                <span class="hidden text-xs tracking-widest text-slate-400 sm:inline">{SUBTITLE}</span>
            </div>
            <div class="flex flex-wrap items-center gap-3 text-xs uppercase tracking-widest text-slate-300">
                <Suspense fallback=|| view! { <span>"KỲ: THÁNG --"</span> }>
                    <span>{move || format!("KỲ: THÁNG {}/{}", month.get(), state.year.get())}</span>
                </Suspense>
                <span class="font-mono text-slate-400">{move || clock.get()}</span>
                <select
                    class="h-7 rounded-full border border-white/10 bg-slate-900/60 px-3 text-xs text-slate-100 focus:outline-none focus:ring-2 focus:ring-cyan-400/40"
                    aria-label="Chọn năm"
                    on:change=on_year
                >
                    {year_options}
                </select>
            </div>
            <div class="flex items-center gap-3 rounded-full border border-cyan-400/40 bg-cyan-400/5 py-1 pl-3 pr-1 text-xs">
                <span class="size-2 rounded-full bg-emerald-400"></span>
                <span class="uppercase tracking-widest text-slate-200">
                    "HOẠT ĐỘNG • "
                    <Suspense fallback=|| ()>
                        {move || user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.full_name).unwrap_or_default()}
                    </Suspense>
                </span>
                <button
                    type="button"
                    class="rounded-full bg-white/10 px-3 py-1 text-slate-100 transition hover:bg-white/20"
                    on:click=move |_| { logout_action.dispatch(()); }
                >
                    "Đăng xuất"
                </button>
            </div>
        </header>
    }
}

#[component]
fn HomeMenu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let is_admin = move || user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.is_admin()).unwrap_or(false);
    let item = |label: &'static str, href: &'static str| {
        let cls = if href == "/" {
            "bg-cyan-400/20 text-white"
        } else {
            "text-slate-400 hover:text-white"
        };
        view! {
            <a
                href=href
                class=format!("px-5 py-2 text-xs font-semibold uppercase tracking-[0.18em] transition [clip-path:polygon(8px_0,100%_0,calc(100%-8px)_100%,0_100%)] {cls}")
            >
                {label}
            </a>
        }
    };
    view! {
        <nav class="flex flex-wrap gap-1 border-b border-white/10 px-4 py-2 lg:px-6" aria-label="Menu chính">
            {item("TRANG CHỦ", "/")}
            {item("BẢO TRÌ", "/dashboard")}
            {item("LỊCH", "/events")}
            {item("BANQUET", "/events/banquet")}
            <Suspense fallback=|| ()>
                {move || is_admin().then(|| item("QUẢN TRỊ", "/events/admin"))}
            </Suspense>
        </nav>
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
