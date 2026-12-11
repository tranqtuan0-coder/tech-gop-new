//! Cài đặt → Ứng dụng (ADMIN): công tắc bật/tắt từng app và vai trò được dùng.
//! Mỗi app là một dòng độc lập: đổi app này không chạm tới các app khác.

use leptos::prelude::*;

use super::equipment_table::{ErrorNotice, TableSkeleton};
use super::toast::Toasts;
use crate::api::apps::{
    list_apps_admin, set_app_enabled, set_app_roles, set_feature_enabled, set_feature_roles, AppAdminItem,
    FeatureAdminItem,
};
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
            "Tắt một ứng dụng thì mọi người trừ quản trị viên không vào được ứng dụng đó, các ứng dụng khác vẫn chạy bình thường. "
            "Trong mỗi ứng dụng có thể tắt riêng từng tính năng và đặt vai trò được dùng; tắt một tính năng không ảnh hưởng tính năng khác. "
            "Trang đăng nhập, hub và Cài đặt luôn bật. Quản trị viên luôn xem và dùng được mọi ứng dụng, tính năng, kể cả khi đang tắt. "
            "Công tắc chỉ thu hẹp được quyền: một tính năng chỉ dành cho biên tập viên trở lên sẽ không mở cho người chỉ xem."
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

    let app_on = item.enabled;
    let features = item.features.clone();
    let feature_rows = features
        .into_iter()
        .map(|f| view! { <FeatureRow item=f app_on=app_on on_changed=on_changed /> })
        .collect_view();

    view! {
        <div class="mb-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
        <div class="flex flex-wrap items-center justify-between gap-4">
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
        <div class="mt-3 border-t border-white/10 pt-3">
            <p class="mb-2 text-xs font-semibold uppercase tracking-wider text-slate-500">"Tính năng"</p>
            {feature_rows}
        </div>
        </div>
    }
}

/// Một tính năng trong app: công tắc riêng và các vai trò được dùng (chỉ các vai trò từ mức tối thiểu trở lên).
#[component]
fn FeatureRow(item: FeatureAdminItem, app_on: bool, on_changed: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let busy = RwSignal::new(false);
    let enabled = item.enabled;
    let roles = item.allowed_roles.clone();
    let key = item.key.clone();
    // Vai trò nào cho chọn: từ mức tối thiểu của tính năng trở lên (không tính ADMIN, luôn được dùng)
    let editor_ok = item.min_role != "ADMIN";
    let viewer_ok = item.min_role == "VIEWER";

    let toggle = {
        let key = key.clone();
        move |_| {
            busy.set(true);
            let key = key.clone();
            leptos::task::spawn_local(async move {
                match set_feature_enabled(key, !enabled).await {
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
                match set_feature_roles(key, next).await {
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
        "h-8 rounded-full bg-emerald-400/20 px-3 text-xs font-semibold text-emerald-200 transition hover:bg-emerald-400/30 disabled:opacity-60"
    } else {
        "h-8 rounded-full bg-slate-400/15 px-3 text-xs font-semibold text-slate-300 transition hover:bg-slate-400/25 disabled:opacity-60"
    };
    // Khi cả app đang tắt thì mọi tính năng trong đó đều không dùng được, nên làm mờ cho dễ thấy
    let row_class = if app_on {
        "flex flex-wrap items-center justify-between gap-3 rounded-xl px-2 py-2"
    } else {
        "flex flex-wrap items-center justify-between gap-3 rounded-xl px-2 py-2 opacity-50"
    };

    view! {
        <div class=row_class>
            <div class="min-w-0">
                <p class="text-sm text-white">{item.name.clone()}</p>
                <p class="text-xs text-slate-500">{item.description.clone()}</p>
            </div>
            <div class="flex flex-wrap items-center gap-3">
                <span class="text-xs text-slate-400">"Quản trị viên"</span>
                {editor_ok.then(|| role_box("EDITOR", "Biên tập viên"))}
                {viewer_ok.then(|| role_box("VIEWER", "Chỉ xem"))}
                <button type="button" class=switch_class disabled=move || busy.get() on:click=toggle>
                    {if enabled { "Bật" } else { "Tắt" }}
                </button>
            </div>
        </div>
    }
}
