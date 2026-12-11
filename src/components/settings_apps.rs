//! Cài đặt → Ứng dụng (ADMIN): công tắc bật/tắt từng app và vai trò được dùng.
//! Mỗi app là một dòng độc lập: đổi app này không chạm tới các app khác.

use leptos::prelude::*;

use super::equipment_table::{ErrorNotice, TableSkeleton};
use super::toast::Toasts;
use crate::api::apps::{list_apps_admin, set_app_enabled, set_app_roles, AppAdminItem};
use crate::state::AppsContext;

const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

#[component]
pub fn AppsPanel() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| list_apps_admin());
    let apps_ctx = expect_context::<AppsContext>();
    // Sau mỗi thay đổi: tải lại bảng này và cả menu/hub đang dùng chung
    let on_changed = Callback::new(move |_: ()| {
        version.update(|v| *v += 1);
        apps_ctx.0.refetch();
    });

    view! {
        <p class="mb-4 text-sm text-slate-400">
            "Tắt một ứng dụng thì mọi người (kể cả quản trị viên) không vào được ứng dụng đó, các ứng dụng khác vẫn chạy bình thường. "
            "Trang đăng nhập, hub và Cài đặt luôn bật. Quản trị viên luôn được dùng ứng dụng đang bật."
        </p>
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                list.get().map(|r| match r {
                    Ok(items) => items
                        .into_iter()
                        .map(|a| view! { <AppRow item=a on_changed=on_changed /> })
                        .collect_view()
                        .into_any(),
                    Err(e) => view! { <ErrorNotice title="Không tải được danh sách ứng dụng." message=e.to_string() /> }.into_any(),
                })
            }}
        </Transition>
    }
}

#[component]
fn AppRow(item: AppAdminItem, on_changed: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let key = item.key.clone();
    let busy = RwSignal::new(false);
    let enabled = item.enabled;
    let roles = item.allowed_roles.clone();

    let toggle = {
        let key = key.clone();
        move |_| {
            busy.set(true);
            let key = key.clone();
            leptos::task::spawn_local(async move {
                match set_app_enabled(key, !enabled).await {
                    Ok(r) => {
                        toasts.push(r.ok, r.message);
                        on_changed.run(());
                    }
                    Err(_) => toasts.push(false, NETWORK_ERROR),
                }
                busy.set(false);
            });
        }
    };

    // Đổi một vai trò: gửi lại cả danh sách mới
    let change_role = {
        let key = key.clone();
        let roles = roles.clone();
        move |role: &'static str, on: bool| {
            let mut next: Vec<String> = roles.iter().filter(|r| *r != role).cloned().collect();
            if on {
                next.push(role.to_string());
            }
            busy.set(true);
            let key = key.clone();
            leptos::task::spawn_local(async move {
                match set_app_roles(key, next).await {
                    Ok(r) => {
                        toasts.push(r.ok, r.message);
                        on_changed.run(());
                    }
                    Err(_) => toasts.push(false, NETWORK_ERROR),
                }
                busy.set(false);
            });
        }
    };

    let role_box = |role: &'static str, label: &'static str| {
        let checked = roles.iter().any(|r| r == role);
        let change_role = change_role.clone();
        view! {
            <label class="inline-flex items-center gap-1.5 text-xs text-slate-300">
                <input
                    type="checkbox"
                    prop:checked=checked
                    disabled=move || busy.get()
                    on:change=move |ev| change_role(role, event_target_checked(&ev))
                />
                {label}
            </label>
        }
    };

    let switch_class = if enabled {
        "h-9 rounded-full bg-emerald-400/20 px-4 text-xs font-semibold text-emerald-200 transition hover:bg-emerald-400/30 disabled:opacity-60"
    } else {
        "h-9 rounded-full bg-slate-400/15 px-4 text-xs font-semibold text-slate-300 transition hover:bg-slate-400/25 disabled:opacity-60"
    };

    view! {
        <div class="mb-3 flex flex-wrap items-center justify-between gap-4 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <div class="min-w-0">
                <p class="flex items-center gap-2 text-sm font-semibold text-white">
                    <span aria-hidden="true">{item.icon.clone()}</span>
                    {item.name.clone()}
                </p>
                <p class="mt-1 text-xs text-slate-400">{item.description.clone()}</p>
            </div>
            <div class="flex flex-wrap items-center gap-4">
                <div class="flex items-center gap-3">
                    <span class="text-xs text-slate-500">"Được dùng:"</span>
                    <span class="text-xs text-slate-400">"Quản trị viên"</span>
                    {role_box("EDITOR", "Biên tập viên")}
                    {role_box("VIEWER", "Chỉ xem")}
                </div>
                <button type="button" class=switch_class disabled=move || busy.get() on:click=toggle>
                    {if enabled { "Đang bật · Bấm để tắt" } else { "Đang tắt · Bấm để bật" }}
                </button>
            </div>
        </div>
    }
}
