use leptos::prelude::*;

use super::format::fmt_int;
use super::plan_cell::{PlanCellView, PlanLegend, PlanSummary};
use crate::api::annual::{AnnualFilter, AnnualItem, AnnualRows};

#[component]
fn PlanRow(item: AnnualItem) -> impl IntoView {
    let AnnualItem { code, name, group_name, frequency_label, last_done, cells, .. } = item;
    let href = format!("/equipment/{code}");
    let name_title = name.clone();
    let no_history = last_done.is_none();
    let last_text = last_done.unwrap_or_else(|| "—".to_string());

    let cells = cells
        .into_iter()
        .map(|cell| view! { <td class="px-0.5 py-2 text-center"><PlanCellView cell=cell /></td> })
        .collect_view();

    view! {
        <tr class="border-t border-white/5 transition hover:bg-white/[0.03]">
            <td class="sticky left-0 z-10 whitespace-nowrap bg-slate-900 px-3 py-2 font-mono text-xs">
                <a href=href class="text-cyan-300 hover:text-cyan-200">{code}</a>
            </td>
            <td class="max-w-[12rem] px-3 py-2">
                <span class="block truncate text-slate-100" title=name_title>{name}</span>
                {no_history.then(|| view! {
                    <p class="mt-0.5 text-[11px] italic text-slate-500">
                        "Chưa có lịch sử bảo trì nên chưa tính được kỳ"
                    </p>
                })}
            </td>
            <td class="whitespace-nowrap px-3 py-2">
                <span class="rounded-full bg-white/5 px-2.5 py-1 text-xs text-slate-300">{group_name}</span>
            </td>
            <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{frequency_label}</td>
            <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-400">{last_text}</td>
            {cells}
        </tr>
    }
}

#[component]
pub fn AnnualGrid(data: AnnualRows, filter: RwSignal<AnnualFilter>) -> impl IntoView {
    let total_pages = data.total_pages();
    let page = data.page;
    let total = data.total;
    let (first, last) = data.range();
    let at_first = page <= 1;
    let at_last = page >= total_pages;
    let empty = data.items.is_empty();
    let lead = format!(
        "Năm {}: {} thiết bị có tần suất bảo trì",
        data.year,
        fmt_int(data.stats.devices_with_frequency)
    );
    let no_history = data.stats.no_history;
    let stats = data.stats.clone();

    let month_headers = (1..=12)
        .map(|m| view! { <th class="px-0.5 py-3 text-center font-medium">{format!("T{m}")}</th> })
        .collect_view();
    let rows = data
        .items
        .into_iter()
        .map(|item| view! { <PlanRow item=item /> })
        .collect_view();

    view! {
        <PlanSummary lead=lead stats=stats />
        {(no_history > 0).then(|| view! {
            <p class="mb-2 text-xs text-slate-500">
                {format!("{} thiết bị chưa có dòng nào trong Lịch sử bảo trì nên chưa tính được kỳ bảo trì.", fmt_int(no_history))}
            </p>
        })}
        <PlanLegend />
        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
            <div class="overflow-x-auto">
                <table class="w-full min-w-[60rem] text-sm">
                    <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                        <tr>
                            <th class="sticky left-0 z-10 bg-slate-900 px-3 py-3 text-left font-medium">"ID"</th>
                            <th class="px-3 py-3 text-left font-medium">"Tên thiết bị"</th>
                            <th class="px-3 py-3 text-left font-medium">"Nhóm"</th>
                            <th class="px-3 py-3 text-left font-medium">"Tần suất"</th>
                            <th class="px-3 py-3 text-left font-medium">"Gần nhất"</th>
                            {month_headers}
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>

            {empty.then(|| view! {
                <div class="px-4 py-14 text-center">
                    <p class="text-sm text-slate-300">"Không có thiết bị nào phù hợp với bộ lọc."</p>
                    <p class="mt-1 text-xs text-slate-500">
                        "Chỉ thiết bị có tần suất bảo trì (ví dụ 1 tháng, 6 tháng, 1 năm) mới được lên kế hoạch."
                    </p>
                </div>
            })}

            <div class="flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-4 py-3 text-xs text-slate-400">
                <p>{format!("Hiển thị {first}–{last} trên {total} thiết bị")}</p>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 transition enabled:hover:bg-white/5 enabled:hover:text-white disabled:opacity-40"
                        disabled=at_first
                        on:click=move |_| filter.update(|f| f.page = (page - 1).max(1))
                    >
                        "Trước"
                    </button>
                    <span class="px-1">{format!("Trang {page} / {total_pages}")}</span>
                    <button
                        type="button"
                        class="rounded-full border border-white/10 px-3 py-1.5 transition enabled:hover:bg-white/5 enabled:hover:text-white disabled:opacity-40"
                        disabled=at_last
                        on:click=move |_| filter.update(|f| f.page = page + 1)
                    >
                        "Sau"
                    </button>
                </div>
            </div>
        </div>
    }
}
