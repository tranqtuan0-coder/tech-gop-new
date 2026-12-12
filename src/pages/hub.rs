//! Trang hub ("/apps"): các app người dùng được vào. App tắt hoặc không đủ quyền thì không hiện.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use crate::api::apps::AppCard;
use crate::browser::hard_navigate;
use crate::components::app_header::AppHeader;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::state::{AppsContext, UserContext};

#[component]
pub fn HubPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let apps = expect_context::<AppsContext>();
    let query = use_query_map();

    // Phiên hết hạn khi đang mở trang: về trang đăng nhập (giống HomePage).
    Effect::new(move |_| {
        if let Some(Ok(None)) = user.0.get() {
            hard_navigate("/login");
        }
    });

    // Lời nhắn khi server vừa chuyển người dùng về đây vì app đang tắt hoặc không đủ quyền.
    let notice = move || {
        let q = query.get();
        let key = q.get("app")?;
        let app = crate::apps::find(&key).map(|a| a.name).unwrap_or("Ứng dụng này");
        // Chặn ở mức tính năng: nêu tên tính năng; không thì nêu cả ứng dụng.
        let name = match q.get("feature").and_then(|f| crate::apps::find_feature(&f)) {
            Some(f) => format!("{app} › {}", f.name),
            None => app.to_string(),
        };
        Some(match q.get("why").as_deref() {
            Some("off") => format!("\"{name}\" đang tắt. Liên hệ quản trị viên nếu bạn cần dùng."),
            _ => format!("Bạn không có quyền dùng \"{name}\". Liên hệ quản trị viên nếu bạn cần dùng."),
        })
    };

    view! {
        <div class="flex min-h-screen flex-col overflow-x-hidden bg-[#0a0f1c] text-slate-100">
            <AppHeader />
            <main class="mx-auto w-full max-w-5xl flex-1 px-4 py-6 lg:px-6">
                <h1 class="text-xl font-semibold text-white">"Ứng dụng"</h1>
                <p class="mt-1 text-sm text-slate-400">"Chọn một ứng dụng để bắt đầu."</p>
                {move || notice().map(|m| view! {
                    <p class="mt-4 rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-sm text-amber-200" role="status">
                        {m}
                    </p>
                })}
                <Suspense fallback=|| view! { <div class="mt-6"><TableSkeleton /></div> }>
                    {move || {
                        apps.0.get().map(|r| match r {
                            Ok(list) => view! { <AppGrid list=list /> }.into_any(),
                            Err(e) => view! {
                                <div class="mt-6">
                                    <ErrorNotice title="Không tải được danh sách ứng dụng." message=e.to_string() />
                                </div>
                            }
                            .into_any(),
                        })
                    }}
                </Suspense>
                {move || {
                    let admin = user.0.get().and_then(|r| r.ok()).flatten().is_some_and(|u| u.is_admin());
                    admin.then(|| view! {
                        <p class="mt-8 text-xs text-slate-500">
                            "Quản trị viên: bật/tắt ứng dụng và đặt quyền tại "
                            <A href="/settings" attr:class="text-cyan-300 hover:text-cyan-200">"Cài đặt → Ứng dụng"</A>
                            "."
                        </p>
                    })
                }}
            </main>
        </div>
    }
}

#[component]
fn AppGrid(list: Vec<AppCard>) -> impl IntoView {
    if list.is_empty() {
        return view! {
            <p class="mt-6 rounded-2xl border border-dashed border-white/10 p-6 text-sm text-slate-400">
                "Bạn chưa được cấp quyền dùng ứng dụng nào đang bật. Liên hệ quản trị viên."
            </p>
        }
        .into_any();
    }
    let cards = list
        .into_iter()
        .map(|a| {
            view! {
                <A
                    href=a.href.clone()
                    attr:class="group block rounded-2xl border border-white/10 bg-slate-900/60 p-5 transition hover:border-cyan-400/40 hover:bg-slate-900"
                >
                    <div class="flex items-center gap-3">
                        <span class="flex h-11 w-11 items-center justify-center rounded-xl bg-cyan-400/10 text-2xl" aria-hidden="true">
                            {a.icon.clone()}
                        </span>
                        <span class="text-base font-semibold text-white group-hover:text-cyan-200">{a.name.clone()}</span>
                        {(!a.enabled).then(|| view! {
                            <span class="rounded-full bg-amber-400/15 px-2 py-0.5 text-xs font-medium text-amber-200">
                                "Đang tắt · chỉ quản trị viên thấy"
                            </span>
                        })}
                    </div>
                    <p class="mt-3 text-sm text-slate-400">{a.description.clone()}</p>
                </A>
            }
        })
        .collect_view();
    view! { <div class="mt-6 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">{cards}</div> }.into_any()
}
