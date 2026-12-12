//! Shared dark header (top bar + main menu + optional sub menu) used by every page after login.
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_query_map};

use super::icons::{Icon, IconKind};
use super::nav::{active_section, sub_item_active, sub_items, MAINTENANCE_SUB, SECTIONS};
use crate::api::auth::logout;
use crate::browser::hard_navigate;
use crate::home::config::{APP_NAME, SUBTITLE};
use crate::state::{app_has_feature, app_visible, nav_item_visible, AppsContext, FeaturesContext, UserContext};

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
    let user = expect_context::<UserContext>();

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

    view! {
        // Điện thoại: một hàng mỏng (logo + tên, tài khoản + đăng xuất) để nhường chỗ cho nội dung chính.
        // Kỳ/năm không hiện ở đây nữa: năm mặc định là năm hiện tại, trang nào cần đổi năm có ô chọn riêng.
        <header class="flex items-center justify-between gap-2 border-b border-white/10 px-3 py-1.5 md:px-4 md:py-3 lg:px-6">
            <div class="flex min-w-0 items-center gap-2 md:gap-3">
                <svg viewBox="0 0 32 32" class="size-6 shrink-0 md:size-8" aria-hidden="true">
                    <circle cx="16" cy="16" r="13" fill="none" stroke-width="2" class="stroke-cyan-400" />
                    <circle cx="16" cy="16" r="4" class="fill-cyan-400" />
                </svg>
                <span class="truncate text-xs font-semibold uppercase tracking-[0.2em] text-cyan-300 md:text-sm">{APP_NAME}</span>
                <span class="hidden text-xs tracking-widest text-slate-400 md:inline">{SUBTITLE}</span>
            </div>
            <div class="flex shrink-0 items-center gap-2 text-xs uppercase tracking-widest text-slate-300 md:gap-3">
                <span class="hidden font-mono text-slate-400 md:inline">{move || clock.get()}</span>
                <span class="flex items-center gap-2">
                    <span class="size-2 shrink-0 rounded-full bg-emerald-400"></span>
                    <span class="max-w-[6rem] truncate uppercase tracking-widest text-slate-200 md:max-w-none">
                        <span class="hidden md:inline">"HOẠT ĐỘNG • "</span>
                        <Suspense fallback=|| ()>
                            {move || {
                                user.0.get().and_then(|r| r.ok()).flatten().map(|u| {
                                    view! { <A href="/settings" attr:class="hover:underline">{u.full_name}</A> }
                                })
                            }}
                        </Suspense>
                    </span>
                </span>
                <button
                    type="button"
                    class="rounded-full bg-white/10 px-2.5 py-1 text-slate-100 transition hover:bg-white/20 md:px-3"
                    on:click=move |_| { logout_action.dispatch(()); }
                >
                    "Đăng xuất"
                </button>
            </div>
        </header>
    }
}

/// Mục chính hiện khi app còn ít nhất một tính năng dùng được; riêng BẢO TRÌ còn cần ít nhất một mục con dùng được.
fn section_has_items(index: usize, apps: AppsContext, features: FeaturesContext) -> bool {
    match SECTIONS[index].app {
        // Mục chính của một app chỉ hiện khi người dùng còn dùng được ít nhất một tính năng của app đó
        Some(app) if !app_has_feature(features, app) => false,
        _ => index != 1 || MAINTENANCE_SUB.iter().any(|it| nav_item_visible(apps, features, it.href)),
    }
}

/// Đường dẫn của mục chính. BẢO TRÌ mở mục con đầu tiên còn dùng được (không phải lúc nào cũng là Tổng quan).
fn section_href(index: usize, default: &'static str, apps: AppsContext, features: FeaturesContext) -> &'static str {
    if index == 1 {
        return MAINTENANCE_SUB.iter().find(|it| nav_item_visible(apps, features, it.href)).map(|it| it.href).unwrap_or(default);
    }
    default
}

fn is_admin_user(user: UserContext) -> bool {
    user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.is_admin()).unwrap_or(false)
}

#[component]
fn MainMenu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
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
                        .filter(|(i, _)| section_has_items(*i, apps, features))
                        .map(|(i, s)| {
                            let cls = if Some(i) == current {
                                "bg-cyan-400/20 text-white"
                            } else {
                                "text-slate-400 hover:text-white"
                            };
                            view! {
                                <A
                                    href=section_href(i, s.href, apps, features)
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

/// Thanh chọn ứng dụng ở dòng cuối màn hình, chỉ hiện trên điện thoại (dưới 768px).
/// Một hàng ngang: nút dropdown (bấm để mở danh sách ứng dụng) + các tab của ứng dụng đang mở, kéo ngang được.
/// Nội dung trang cuộn bình thường phía trên (CSS `body:has(.bottom-nav)` chừa chỗ ở cuối trang).
#[component]
fn BottomNav() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    let query = use_query_map();
    let open = RwSignal::new(false);
    // Chuyển trang xong thì đóng danh sách
    Effect::new(move |_| {
        path.track();
        open.set(false);
    });

    view! {
        <nav
            class="bottom-nav fixed inset-x-0 bottom-0 z-40 border-t border-white/10 bg-[#0a0f1c] pb-[env(safe-area-inset-bottom)] md:hidden"
            aria-label="Chọn ứng dụng"
        >
            // Lớp trong suốt phủ màn hình: bấm ra ngoài danh sách thì đóng
            {move || open.get().then(|| view! { <div class="fixed inset-0" on:click=move |_| open.set(false)></div> })}
            <div class="relative">
                <Suspense fallback=|| ()>
                    {move || {
                        let p = path.get();
                        let tab = query.get().get("tab");
                        let current = active_section(&p);
                        let admin = is_admin_user(user);
                        let sections = SECTIONS
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| !s.admin_only || admin)
                            .filter(|(_, s)| app_visible(apps, s.app))
                            .filter(|(i, _)| section_has_items(*i, apps, features))
                            .collect::<Vec<_>>();
                        let (label, icon) = match current {
                            Some(i) => (SECTIONS[i].label, SECTIONS[i].icon),
                            None => ("ỨNG DỤNG", IconKind::Apps),
                        };
                        // Mục con của ứng dụng đang mở (QUẢN TRỊ chỉ dành cho quản trị viên)
                        let subs = if current == Some(4) && !admin { &[][..] } else { sub_items(current) };
                        let tabs = subs
                            .iter()
                            .filter(|it| nav_item_visible(apps, features, it.href))
                            .map(|it| {
                                let cls = if sub_item_active(&p, tab.as_deref(), it) {
                                    "bg-white/10 text-cyan-300"
                                } else {
                                    "text-slate-400 active:text-white"
                                };
                                view! {
                                    <A
                                        href=it.href
                                        attr:class=format!("shrink-0 whitespace-nowrap rounded-full px-3 py-2 text-xs font-medium transition {cls}")
                                    >
                                        {it.label}
                                    </A>
                                }
                            })
                            .collect_view();
                        let has_tabs = !subs.is_empty();
                        view! {
                            {move || open.get().then(|| view! {
                                <div
                                    class="absolute bottom-full left-2 right-2 mb-2 max-h-[70vh] overflow-y-auto rounded-2xl border border-white/10 bg-slate-900 p-1.5 shadow-2xl"
                                    role="menu"
                                >
                                    {sections
                                        .iter()
                                        .map(|(i, s)| {
                                            // Sao chép sang biến cục bộ: view không được giữ tham chiếu tới `sections`
                                            let (href, label, icon) = (section_href(*i, s.href, apps, features), s.label, s.icon);
                                            let cls = if Some(*i) == current {
                                                "bg-white/10 text-cyan-300"
                                            } else {
                                                "text-slate-200 active:bg-white/10"
                                            };
                                            view! {
                                                <A
                                                    href=href
                                                    attr:class=format!("flex items-center gap-3 rounded-xl px-3 py-3 text-sm font-semibold tracking-wide {cls}")
                                                >
                                                    <Icon kind=icon class="size-5" />
                                                    {label}
                                                </A>
                                            }
                                        })
                                        .collect_view()}
                                    <A
                                        href="/apps"
                                        attr:class="mt-1 block rounded-xl border-t border-white/10 px-3 py-2.5 text-center text-xs text-slate-400 active:bg-white/10"
                                    >
                                        "Tất cả ứng dụng"
                                    </A>
                                </div>
                            })}
                            <div class="flex h-14 items-center gap-1 px-2">
                                <button
                                    type="button"
                                    class=if has_tabs {
                                        "flex h-10 shrink-0 items-center gap-2 rounded-xl border border-white/10 bg-white/5 px-3 text-xs font-semibold uppercase tracking-wide text-cyan-300"
                                    } else {
                                        "flex h-10 flex-1 items-center justify-center gap-2 rounded-xl border border-white/10 bg-white/5 px-3 text-xs font-semibold uppercase tracking-wide text-cyan-300"
                                    }
                                    aria-haspopup="menu"
                                    aria-expanded=move || open.get().to_string()
                                    on:click=move |_| open.update(|o| *o = !*o)
                                >
                                    <Icon kind=icon class="size-5" />
                                    <span>{label}</span>
                                    <Icon kind=IconKind::ChevronUp class="size-4" />
                                </button>
                                {has_tabs.then(|| view! {
                                    <div class="flex min-w-0 flex-1 touch-pan-x items-center gap-1 overflow-x-auto overscroll-x-contain [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
                                        {tabs}
                                    </div>
                                })}
                            </div>
                        }
                    }}
                </Suspense>
            </div>
        </nav>
    }
}

#[component]
fn SubMenu() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let features = expect_context::<FeaturesContext>();
    let path = use_location().pathname;
    let query = use_query_map();
    view! {
        <Suspense fallback=|| ()>
            {move || {
                let p = path.get();
                let tab = query.get().get("tab");
                let sec = active_section(&p);
                let items = sub_items(sec);
                // The QUẢN TRỊ sub menu is for admins only.
                if items.is_empty() || (sec == Some(4) && !is_admin_user(user)) {
                    return ().into_any();
                }
                let links = items
                    .iter()
                    // Mục chỉ hiện khi app và tính năng của nó dùng được (suy ra từ đường dẫn)
                    .filter(|it| nav_item_visible(apps, features, it.href))
                    .map(|it| {
                        let cls = if sub_item_active(&p, tab.as_deref(), it) {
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
                    // Điện thoại: các tab nằm ở thanh dưới cùng (BottomNav), nên ẩn hàng này
                    <nav
                        class="hidden gap-1 overflow-x-auto whitespace-nowrap border-b border-white/10 px-4 py-1.5 md:flex lg:px-6"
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
