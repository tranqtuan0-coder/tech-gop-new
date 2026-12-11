//! Shared dark header (top bar + main menu + optional sub menu) used by every page after login.
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use super::icons::Icon;
use super::nav::{active_section, is_active, sub_items, SECTIONS};
use crate::api::auth::logout;
use crate::api::monthly::current_month;
use crate::browser::hard_navigate;
use crate::home::config::{APP_NAME, SUBTITLE};
use crate::state::{app_visible, AppState, AppsContext, UserContext, YEARS};

/// Current local time as "hh:mm" (browser only; "--:--" during SSR).
pub(crate) fn now_hhmm() -> String {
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
pub fn AppHeader() -> impl IntoView {
    view! {
        <div class="shrink-0 bg-[#0a0f1c] text-slate-100">
            <TopRow />
            <MainMenu />
            <SubMenu />
            <BottomNav />
        </div>
    }
}

#[component]
fn TopRow() -> impl IntoView {
    let state = expect_context::<AppState>();
    let user = expect_context::<UserContext>();

    let month = Resource::new(|| (), |_| current_month());
    let clock = RwSignal::new("--:--".to_string());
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
                    <span>
                        {move || {
                            let m = month.get().and_then(|r| r.ok()).map(|m| m.to_string()).unwrap_or_else(|| "--".into());
                            format!("KỲ: THÁNG {}/{}", m, state.year.get())
                        }}
                    </span>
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
                        {move || {
                            user.0.get().and_then(|r| r.ok()).flatten().map(|u| {
                                view! { <A href="/settings" attr:class="hover:underline">{u.full_name}</A> }
                            })
                        }}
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

fn is_admin_user(user: UserContext) -> bool {
    user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.is_admin()).unwrap_or(false)
}

#[component]
fn MainMenu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let path = use_location().pathname;
    view! {
        // Điện thoại: menu chính nằm ở thanh dưới cùng (BottomNav), nên ẩn hàng này
        <nav class="hidden flex-wrap gap-1 border-b border-white/10 px-4 py-2 md:flex lg:px-6" aria-label="Menu chính">
            <Suspense fallback=|| ()>
                {move || {
                    let current = active_section(&path.get());
                    let admin = is_admin_user(user);
                    SECTIONS
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| !s.admin_only || admin)
                        .filter(|(_, s)| app_visible(apps, s.app))
                        .map(|(i, s)| {
                            let cls = if Some(i) == current {
                                "bg-cyan-400/20 text-white"
                            } else {
                                "text-slate-400 hover:text-white"
                            };
                            view! {
                                <A
                                    href=s.href
                                    attr:class=format!("px-5 py-2 text-xs font-semibold uppercase tracking-[0.18em] transition [clip-path:polygon(8px_0,100%_0,calc(100%-8px)_100%,0_100%)] {cls}")
                                >
                                    {s.label}
                                </A>
                            }
                        })
                        .collect_view()
                }}
            </Suspense>
        </nav>
    }
}

/// Thanh menu chính dưới cùng, chỉ hiện trên điện thoại (dưới 768px). Ghim sát đáy màn hình;
/// nội dung trang cuộn bình thường phía trên (CSS `body:has(.bottom-nav)` chừa chỗ ở cuối trang).
#[component]
fn BottomNav() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let path = use_location().pathname;
    view! {
        <nav
            class="bottom-nav fixed inset-x-0 bottom-0 z-40 flex border-t border-white/10 bg-[#0a0f1c] pb-[env(safe-area-inset-bottom)] md:hidden"
            aria-label="Menu chính"
        >
            <Suspense fallback=|| ()>
                {move || {
                    let current = active_section(&path.get());
                    let admin = is_admin_user(user);
                    SECTIONS
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| !s.admin_only || admin)
                        .filter(|(_, s)| app_visible(apps, s.app))
                        .map(|(i, s)| {
                            let cls = if Some(i) == current {
                                "text-cyan-300 shadow-[inset_0_2px_0_#22d3ee]"
                            } else {
                                "text-slate-400 active:text-white"
                            };
                            view! {
                                <A
                                    href=s.href
                                    attr:class=format!("flex h-14 min-w-0 flex-1 flex-col items-center justify-center gap-0.5 px-1 text-[10px] font-semibold uppercase tracking-wide transition {cls}")
                                >
                                    <Icon kind=s.icon class="size-5" />
                                    <span class="max-w-full truncate">{s.label}</span>
                                </A>
                            }
                        })
                        .collect_view()
                }}
            </Suspense>
        </nav>
    }
}

#[component]
fn SubMenu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let path = use_location().pathname;
    view! {
        <Suspense fallback=|| ()>
            {move || {
                let p = path.get();
                let sec = active_section(&p);
                let items = sub_items(sec);
                // The QUẢN TRỊ sub menu is for admins only.
                if items.is_empty() || (sec == Some(4) && !is_admin_user(user)) {
                    return ().into_any();
                }
                let links = items
                    .iter()
                    // Mục thuộc app nào thì chỉ hiện khi app đó dùng được (suy ra từ đường dẫn)
                    .filter(|it| app_visible(apps, crate::apps::app_for_path(it.href)))
                    .map(|it| {
                        let cls = if is_active(&p, it.href) {
                            "bg-white/10 text-white"
                        } else {
                            "text-slate-400 hover:text-white"
                        };
                        view! {
                            <A href=it.href attr:class=format!("rounded-full px-3 py-1 text-xs transition {cls}")>
                                {it.label}
                            </A>
                        }
                    })
                    .collect_view();
                view! {
                    // Điện thoại: các mục xuống dòng để thấy hết, không phải lướt ngang
                    <nav
                        class="flex flex-wrap gap-1 border-b border-white/10 px-3 py-1.5 md:flex-nowrap md:overflow-x-auto md:whitespace-nowrap md:px-4 lg:px-6"
                        aria-label="Menu con"
                    >
                        {links}
                    </nav>
                }
                .into_any()
            }}
        </Suspense>
    }
}
