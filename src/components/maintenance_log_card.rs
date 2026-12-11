//! Lịch sử bảo trì (từ Google Sheet) của một thiết bị, hiện ở trang chi tiết thiết bị.
//! Chỉ để xem: không tự đánh dấu "đã làm" vào lịch tuần.

use leptos::prelude::*;

use super::equipment_table::{ErrorNotice, TableSkeleton};
use crate::api::sheet_sync::{equipment_maintenance_log, MaintenanceLogItem};

#[component]
pub fn MaintenanceLogCard(#[prop(into)] code: String) -> impl IntoView {
    let log = Resource::new(move || code.clone(), |c| equipment_maintenance_log(c));

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                log.get().map(|result| match result {
                    Ok(items) if items.is_empty() => view! {
                        <p class="text-sm text-slate-400">
                            "Chưa có lịch sử bảo trì nào từ Google Sheet cho thiết bị này."
                        </p>
                    }
                    .into_any(),
                    Ok(items) => view! { <LogTable items=items /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được lịch sử bảo trì." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}

fn or_dash(s: &str) -> String {
    if s.trim().is_empty() { "—".to_string() } else { s.to_string() }
}

#[component]
fn LogTable(items: Vec<MaintenanceLogItem>) -> impl IntoView {
    let rows = items
        .into_iter()
        .map(|i| {
            let who = match (i.performed_by.trim().is_empty(), i.helper.trim().is_empty()) {
                (true, true) => "—".to_string(),
                (false, true) => i.performed_by.clone(),
                (true, false) => format!("Hỗ trợ: {}", i.helper),
                (false, false) => format!("{} (hỗ trợ: {})", i.performed_by, i.helper),
            };
            view! {
                <tr class="border-t border-white/5 align-top">
                    <td class="whitespace-nowrap px-3 py-2 text-slate-200">{i.date.clone()}</td>
                    <td class="px-3 py-2 text-slate-300">{or_dash(&i.form)}</td>
                    <td class="px-3 py-2 text-slate-100">
                        {or_dash(&i.content)}
                        {(!i.note.trim().is_empty()).then(|| view! {
                            <span class="mt-0.5 block text-xs text-slate-400">{format!("Ghi chú: {}", i.note)}</span>
                        })}
                    </td>
                    <td class="px-3 py-2 text-slate-300">{who}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="overflow-x-auto rounded-xl border border-white/10">
            <table class="min-w-full text-left text-sm">
                <thead class="text-xs text-slate-400">
                    <tr>
                        <th class="px-3 py-2 font-medium">"Ngày"</th>
                        <th class="px-3 py-2 font-medium">"Hình thức"</th>
                        <th class="px-3 py-2 font-medium">"Nội dung"</th>
                        <th class="px-3 py-2 font-medium">"Người thực hiện"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
}
