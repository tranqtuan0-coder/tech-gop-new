use leptos::prelude::*;

use crate::api::history::{origin_badge_class, origin_label, HistoryFilter, HistoryItem, HistoryRows};

#[component]
fn HistoryRowView(item: HistoryItem, can_edit: bool, on_delete: Callback<HistoryItem>) -> impl IntoView {
    let for_delete = item.clone();
    let href = format!("/equipment/{}", item.code);
    let name = if item.name.is_empty() { "(ID chưa có trong danh sách thiết bị)".to_string() } else { item.name.clone() };
    let name_class = if item.known { "block truncate text-slate-100" } else { "block truncate text-amber-300" };
    let name_title = name.clone();
    let group = if item.group_name.is_empty() { "—".to_string() } else { item.group_name.clone() };
    let content_title = item.content.clone();
    let content = if item.content.is_empty() { "—".to_string() } else { item.content.clone() };
    let form = if item.form.is_empty() { "—".to_string() } else { item.form.clone() };
    let who = if item.performed_by.is_empty() { "—".to_string() } else { item.performed_by.clone() };
    let note_title = item.note.clone();
    let next = if item.next_due.is_empty() {
        view! { <span class="text-slate-500">"—"</span> }.into_any()
    } else if item.next_overdue {
        view! { <span class="text-rose-300">{format!("{} · quá hạn", item.next_due)}</span> }.into_any()
    } else {
        view! { <span class="text-slate-300">{item.next_due.clone()}</span> }.into_any()
    };
    let date_cell = if item.future {
        view! {
            <span class="text-amber-300" title="Ngày sau hôm nay: chưa được tính là đã bảo trì">
                {item.date.clone()}
                <span class="mt-0.5 block text-[10px] italic text-amber-300/80">"chưa tính vào kế hoạch"</span>
            </span>
        }
        .into_any()
    } else {
        view! { <span class="text-slate-200">{item.date.clone()}</span> }.into_any()
    };

    view! {
        <tr class="border-t border-white/5 transition hover:bg-white/[0.03]">
            <td class="whitespace-nowrap px-3 py-2 text-xs">{date_cell}</td>
            <td class="whitespace-nowrap px-3 py-2 font-mono text-xs">
                <a href=href class="text-cyan-300 hover:text-cyan-200">{item.code.clone()}</a>
            </td>
            <td class="max-w-[12rem] px-3 py-2"><span class=name_class title=name_title>{name}</span></td>
            <td class="px-3 py-2"><span class="rounded-full bg-white/5 px-2.5 py-1 text-xs text-slate-300">{group}</span></td>
            <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{form}</td>
            <td class="max-w-[16rem] px-3 py-2 text-xs text-slate-300">
                <span class="block truncate" title=content_title>{content}</span>
                {(!item.note.is_empty()).then(|| view! {
                    <span class="block truncate text-[11px] italic text-slate-500" title=note_title.clone()>{note_title.clone()}</span>
                })}
            </td>
            <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{who}</td>
            <td class="px-3 py-2"><span class=origin_badge_class(&item.origin)>{origin_label(&item.origin)}</span></td>
            <td class="whitespace-nowrap px-3 py-2 text-xs">{next}</td>
            {can_edit.then(|| view! {
                <td class="px-3 py-2 text-right">
                    {item.deletable.then(|| view! {
                        <button
                            type="button"
                            class="rounded-full px-3 py-1 text-xs text-slate-400 transition hover:bg-rose-400/10 hover:text-rose-300"
                            on:click=move |_| on_delete.run(for_delete.clone())
                        >
                            "Xóa"
                        </button>
                    })}
                </td>
            })}
        </tr>
    }
}

#[component]
pub fn HistoryTable(
    data: HistoryRows,
    filter: RwSignal<HistoryFilter>,
    can_edit: bool,
    on_delete: Callback<HistoryItem>,
) -> impl IntoView {
    let total_pages = data.total_pages();
    let HistoryRows { items, total, page, page_size, .. } = data;

    let empty = items.is_empty();
    let first = if empty { 0 } else { (page - 1) * page_size + 1 };
    let last = if empty { 0 } else { first + items.len() as i64 - 1 };
    let at_first = page <= 1;
    let at_last = page >= total_pages;

    let rows = items
        .into_iter()
        .map(|item| view! { <HistoryRowView item=item can_edit=can_edit on_delete=on_delete /> })
        .collect_view();

    view! {
        <div class="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/60">
            <div class="overflow-x-auto">
                <table class="w-full min-w-[70rem] text-sm">
                    <thead class="bg-white/[0.03] text-xs uppercase tracking-wide text-slate-400">
                        <tr>
                            <th class="px-3 py-3 text-left font-medium">"Ngày"</th>
                            <th class="px-3 py-3 text-left font-medium">"ID"</th>
                            <th class="px-3 py-3 text-left font-medium">"Tên thiết bị"</th>
                            <th class="px-3 py-3 text-left font-medium">"Nhóm"</th>
                            <th class="px-3 py-3 text-left font-medium">"Hình thức"</th>
                            <th class="px-3 py-3 text-left font-medium">"Nội dung"</th>
                            <th class="px-3 py-3 text-left font-medium">"Người thực hiện"</th>
                            <th class="px-3 py-3 text-left font-medium">"Nguồn"</th>
                            <th class="px-3 py-3 text-left font-medium">"Kỳ kế tiếp"</th>
                            {can_edit.then(|| view! { <th class="px-3 py-3"></th> })}
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>

            {empty.then(|| view! {
                <div class="px-4 py-14 text-center">
                    <p class="text-sm text-slate-300">"Không có lần bảo trì nào phù hợp."</p>
                    <p class="mt-1 text-xs text-slate-500">
                        "Lịch sử được đồng bộ từ Google Sheet (Cài đặt → Nguồn dữ liệu), nhập từ file CSV ở Nhập / Xuất, hoặc thêm tay. Hãy chọn đúng năm ở thanh trên."
                    </p>
                </div>
            })}

            <div class="flex flex-wrap items-center justify-between gap-3 border-t border-white/10 px-4 py-3 text-xs text-slate-400">
                <p>
                    {format!("Hiển thị {first}–{last} trên {total} dòng. ")}
                    "“Kỳ kế tiếp” = ngày bảo trì gần nhất của thiết bị + tần suất, chỉ hiện ở dòng gần nhất của mỗi thiết bị."
                </p>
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
