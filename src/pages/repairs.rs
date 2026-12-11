//! Sửa chữa (đồng bộ từ Google Sheet, TASK-105). Trang chỉ để xem và tìm kiếm.

use leptos::prelude::*;

use crate::api::sheet_sync::{list_repairs, RepairItem};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::page::PageHeader;

fn or_dash(s: &str) -> String {
    if s.trim().is_empty() { "—".to_string() } else { s.to_string() }
}

#[component]
pub fn RepairsPage() -> impl IntoView {
    let search = RwSignal::new(String::new());
    // Chỉ tìm khi người dùng bấm Enter / nút Tìm, để khỏi gọi server sau mỗi phím gõ
    let applied = RwSignal::new(String::new());
    let list = Resource::new(move || applied.get(), |q| list_repairs(q));

    view! {
        <PageHeader title="Sửa chữa" description="Lịch sử sửa chữa đồng bộ từ Google Sheet (chỉ xem)">
            <form
                class="flex items-center gap-2"
                on:submit=move |ev| {
                    ev.prevent_default();
                    applied.set(search.get_untracked());
                }
            >
                <input
                    type="search"
                    placeholder="Tìm theo ID, tên, vị trí, tình trạng..."
                    class="h-10 w-64 rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30"
                    prop:value=move || search.get()
                    on:input=move |ev| search.set(event_target_value(&ev))
                />
                <button type="submit" class="h-10 rounded-xl bg-cyan-400 px-4 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300">
                    "Tìm"
                </button>
            </form>
        </PageHeader>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                list.get().map(|result| match result {
                    Ok(items) if items.is_empty() => view! {
                        <p class="rounded-2xl border border-dashed border-white/10 p-6 text-sm text-slate-400">
                            "Chưa có dữ liệu sửa chữa. Vào Cài đặt → Nguồn Google Sheet, bấm \"Đồng bộ\" ở nguồn Sửa chữa."
                        </p>
                    }
                    .into_any(),
                    Ok(items) => view! { <RepairTable items=items /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được danh sách sửa chữa." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}

#[component]
fn RepairTable(items: Vec<RepairItem>) -> impl IntoView {
    let rows = items
        .into_iter()
        .map(|r| {
            let code_cell = if r.code.trim().is_empty() {
                view! { <span class="text-slate-500">"—"</span> }.into_any()
            } else if r.known {
                let href = format!("/equipment/{}", r.code);
                view! { <a href=href class="font-mono text-cyan-300 hover:text-cyan-200">{r.code.clone()}</a> }.into_any()
            } else {
                view! { <span class="font-mono text-amber-300" title="ID chưa có trong danh sách thiết bị">{r.code.clone()}</span> }
                    .into_any()
            };
            let progress = format!(
                "Bắt đầu: {} · Xong: {}",
                or_dash(&r.started_on),
                or_dash(&r.completed_on)
            );
            view! {
                <tr class="border-t border-white/5 align-top">
                    <td class="whitespace-nowrap px-3 py-2 text-slate-200">{r.recorded_on.clone()}</td>
                    <td class="px-3 py-2">{code_cell}</td>
                    <td class="px-3 py-2 text-slate-100">
                        {or_dash(&r.title)}
                        <span class="block text-xs text-slate-400">{or_dash(&r.location)}</span>
                    </td>
                    <td class="px-3 py-2 text-slate-200">{or_dash(&r.status)}</td>
                    <td class="px-3 py-2 text-slate-300">
                        {format!("Nguyên nhân: {}", or_dash(&r.cause))}
                        <span class="block text-xs text-slate-400">{format!("Phương án: {}", or_dash(&r.solution))}</span>
                    </td>
                    <td class="px-3 py-2 text-slate-300">
                        {or_dash(&r.status_after)}
                        <span class="block text-xs text-slate-400">{progress}</span>
                    </td>
                    <td class="px-3 py-2 text-slate-300">{or_dash(&r.entered_by)}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="overflow-x-auto rounded-2xl border border-white/10 bg-slate-900/60">
            <table class="min-w-full text-left text-sm">
                <thead class="text-xs text-slate-400">
                    <tr>
                        <th class="px-3 py-2.5 font-medium">"Ngày ghi nhận"</th>
                        <th class="px-3 py-2.5 font-medium">"ID"</th>
                        <th class="px-3 py-2.5 font-medium">"Thiết bị / sự cố"</th>
                        <th class="px-3 py-2.5 font-medium">"Tình trạng / mã lỗi"</th>
                        <th class="px-3 py-2.5 font-medium">"Xử lý"</th>
                        <th class="px-3 py-2.5 font-medium">"Sau sửa chữa"</th>
                        <th class="px-3 py-2.5 font-medium">"Người nhập"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}
