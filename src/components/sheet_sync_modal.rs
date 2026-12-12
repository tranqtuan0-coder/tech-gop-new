//! Hộp thoại đồng bộ Google Sheet -> ứng dụng (TASK-105): xem trước rồi mới lưu.
//! Mở hộp thoại là tự chạy "xem trước" (đọc sheet, chạy thử, hoàn tác). Chỉ nút "Đồng bộ" mới ghi dữ liệu.

use leptos::prelude::*;

use super::modal::Modal;
use super::toast::Toasts;
use crate::api::sheet_sync::{commit_sheet_sync, preview_sheet_sync, SyncPreview};
use crate::event_visual::api::{commit_banquet_sync, preview_banquet_sync};

const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

fn kind_noun(kind: &str) -> &'static str {
    match kind {
        "equipment" => "thiết bị",
        "maintenance_log" => "dòng lịch sử bảo trì",
        "repair_log" => "dòng sửa chữa",
        "banquet" => "dòng lịch tiệc",
        _ => "dòng",
    }
}

#[component]
pub fn SheetSyncModal(
    source_id: String,
    /// Loại nguồn: "banquet" dùng hàm đồng bộ riêng của lịch Banquet, các loại khác dùng hàm bảo trì.
    kind: String,
    label: String,
    on_close: Callback<()>,
    /// Gọi sau khi đồng bộ thật thành công (để làm mới dữ liệu nếu cần).
    on_done: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();

    // Kết quả đang hiển thị: lúc đầu là bản xem trước, sau khi bấm "Đồng bộ" là kết quả thật.
    let shown = RwSignal::new(None::<SyncPreview>);

    let is_banquet = kind == "banquet";
    let id_for_preview = source_id.clone();
    let preview = Action::new(move |_: &()| {
        let id = id_for_preview.clone();
        async move {
            if is_banquet { preview_banquet_sync(id).await } else { preview_sheet_sync(id).await }
        }
    });
    // Tự xem trước ngay khi mở hộp thoại
    preview.dispatch(());

    let id_for_commit = source_id.clone();
    let commit = Action::new(move |_: &()| {
        let id = id_for_commit.clone();
        async move {
            if is_banquet { commit_banquet_sync(id).await } else { commit_sheet_sync(id).await }
        }
    });

    Effect::new(move |_| match preview.value().get() {
        Some(Ok(p)) => shown.set(Some(p)),
        Some(Err(_)) => shown.set(Some(SyncPreview::blocked(NETWORK_ERROR))),
        None => {}
    });
    Effect::new(move |_| match commit.value().get() {
        Some(Ok(p)) => {
            if p.committed {
                toasts.push(true, p.message.clone());
                on_done.run(());
            } else if !p.ok {
                toasts.push(false, p.message.clone());
            }
            shown.set(Some(p));
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let loading = Signal::derive(move || preview.pending().get() && shown.with(|s| s.is_none()));
    let saving = Signal::derive(move || commit.pending().get());
    let can_commit = Signal::derive(move || {
        shown.with(|s| s.as_ref().is_some_and(|p| p.ok && !p.committed)) && !saving.get() && !preview.pending().get()
    });
    let done = Signal::derive(move || shown.with(|s| s.as_ref().is_some_and(|p| p.committed)));

    view! {
        <Modal title=format!("Đồng bộ: {label}") on_close=on_close wide=true>
            {move || {
                if loading.get() {
                    view! { <p class="py-8 text-center text-sm text-slate-400">"Đang đọc Google Sheet và kiểm tra dữ liệu..."</p> }
                        .into_any()
                } else {
                    match shown.get() {
                        Some(p) => view! { <PreviewBody p=p /> }.into_any(),
                        None => view! { <span></span> }.into_any(),
                    }
                }
            }}
            <div class="mt-6 flex flex-wrap items-center justify-end gap-3">
                <p class="mr-auto text-xs text-slate-500">
                    "Chỉ đọc từ sheet. Ứng dụng không bao giờ ghi ngược vào sheet."
                </p>
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>
                    {move || if done.get() { "Đóng" } else { "Hủy" }}
                </button>
                {move || {
                    (!done.get()).then(|| view! {
                        <button
                            type="button"
                            class=SUBMIT_CLASS
                            disabled=move || !can_commit.get()
                            on:click=move |_| { commit.dispatch(()); }
                        >
                            {move || if saving.get() { "Đang đồng bộ..." } else { "Đồng bộ" }}
                        </button>
                    })
                }}
            </div>
        </Modal>
    }
}

#[component]
fn Stat(label: &'static str, value: usize) -> impl IntoView {
    view! {
        <div class="rounded-xl border border-white/10 bg-white/5 px-3 py-2">
            <p class="text-xs text-slate-400">{label}</p>
            <p class="text-lg font-semibold text-white">{value}</p>
        </div>
    }
}

#[component]
fn PreviewBody(p: SyncPreview) -> impl IntoView {
    if !p.ok {
        return view! {
            <p class="rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200" role="alert">
                {p.message}
            </p>
        }
        .into_any();
    }

    let noun = kind_noun(&p.kind);
    let headline = if p.committed {
        view! {
            <p class="rounded-xl border border-emerald-400/30 bg-emerald-400/10 px-3.5 py-2.5 text-sm text-emerald-200" role="status">
                {p.message.clone()}
            </p>
        }
        .into_any()
    } else {
        view! {
            <p class="rounded-xl border border-amber-400/30 bg-amber-400/10 px-3.5 py-2.5 text-sm text-amber-200" role="status">
                "Đây là bản xem trước, chưa lưu gì. Kiểm tra rồi bấm \"Đồng bộ\" để lưu."
            </p>
        }
        .into_any()
    };

    let columns = (!p.columns.is_empty()).then(|| {
        let found: Vec<_> = p.columns.iter().filter(|c| !c.letter.is_empty()).cloned().collect();
        let missing: Vec<_> = p.columns.iter().filter(|c| c.letter.is_empty()).cloned().collect();
        let chips = found
            .into_iter()
            .map(|c| {
                view! {
                    <span class="rounded-md bg-white/5 px-2 py-1 text-xs text-slate-200">
                        <b class="mr-1 text-cyan-300">{c.letter}</b>{c.expected}
                    </span>
                }
            })
            .collect_view();
        let missing_view = (!missing.is_empty()).then(|| {
            let names = missing.iter().map(|c| c.expected.clone()).collect::<Vec<_>>().join(", ");
            view! { <p class="mt-2 text-xs text-slate-400">"Không thấy cột (không bắt buộc): " {names}</p> }
        });
        view! {
            <div class="mt-4">
                <p class="mb-1.5 text-xs text-slate-400">"Cột đã ghép theo tên tiêu đề:"</p>
                <div class="flex flex-wrap gap-1.5">{chips}</div>
                {missing_view}
            </div>
        }
    });

    let unsaved = (!p.unsaved_columns.is_empty()).then(|| {
        let items = p
            .unsaved_columns
            .iter()
            .map(|u| {
                view! {
                    <li>
                        <b class="text-slate-200">{u.letter.clone()}</b>" · "{u.header.clone()}
                        {format!(" ({} dòng có dữ liệu)", u.filled)}
                    </li>
                }
            })
            .collect_view();
        view! {
            <Section title="Cột chưa có chỗ lưu trong ứng dụng (không nhập, chỉ liệt kê)">
                <ul class="list-disc space-y-0.5 pl-5 text-xs text-slate-300">{items}</ul>
            </Section>
        }
    });

    let changes = (!p.changes.is_empty()).then(|| {
        let rows = p
            .changes
            .iter()
            .map(|c| {
                view! {
                    <tr class="border-t border-white/5 align-top">
                        <td class="whitespace-nowrap px-2 py-1.5 font-mono text-cyan-300">{c.code.clone()}</td>
                        <td class="px-2 py-1.5 text-slate-200">{c.fields.clone()}</td>
                        <td class="px-2 py-1.5 text-slate-400">{c.detail.clone()}</td>
                    </tr>
                }
            })
            .collect_view();
        view! {
            <Section title=format!("Sẽ sửa {} {noun}", p.updated_rows)>
                <div class="overflow-x-auto rounded-xl border border-white/10">
                    <table class="min-w-full text-left text-xs"><tbody>{rows}</tbody></table>
                </div>
                {(p.updated_rows > p.changes.len()).then(|| view! {
                    <p class="mt-1 text-xs text-slate-500">
                        {format!("Chỉ hiện {} dòng đầu.", p.changes.len())}
                    </p>
                })}
            </Section>
        }
    });

    let new_items = (!p.new_items.is_empty()).then(|| {
        let items = p
            .new_items
            .iter()
            .map(|l| {
                view! {
                    <li><span class="font-mono text-cyan-300">{l.code.clone()}</span>" · "{l.text.clone()}</li>
                }
            })
            .collect_view();
        view! {
            <Section title=format!("Sẽ thêm {} {noun} mới", p.new_rows)>
                <ul class="max-h-40 list-disc space-y-0.5 overflow-y-auto pl-5 text-xs text-slate-300">{items}</ul>
                {(p.new_rows > p.new_items.len()).then(|| view! {
                    <p class="mt-1 text-xs text-slate-500">
                        {format!("Chỉ hiện {} dòng đầu.", p.new_items.len())}
                    </p>
                })}
            </Section>
        }
    });

    let unknown = (!p.unknown_ids.is_empty()).then(|| {
        let items = p
            .unknown_ids
            .iter()
            .map(|u| {
                view! {
                    <li>
                        <span class="font-mono text-amber-300">{u.code.clone()}</span>
                        {format!(" · {} · {} · {} dòng", u.name, u.location, u.rows)}
                    </li>
                }
            })
            .collect_view();
        view! {
            <Section title=format!("ID chưa có trong danh sách thiết bị ({}). Vẫn nhập, không tự tạo thiết bị", p.unknown_total)>
                <ul class="max-h-40 list-disc space-y-0.5 overflow-y-auto pl-5 text-xs text-slate-300">{items}</ul>
            </Section>
        }
    });

    let is_banquet = p.kind == "banquet";
    let not_in_sheet = (!p.not_in_sheet.is_empty()).then(|| {
        let text = p.not_in_sheet.join(", ");
        let title = if is_banquet {
            format!("Có trong ứng dụng nhưng không còn trong sheet ({}): SẼ BỊ XÓA khi đồng bộ", p.not_in_sheet_total)
        } else {
            format!("Có trong ứng dụng nhưng không có trong sheet ({}): giữ nguyên", p.not_in_sheet_total)
        };
        view! {
            <Section title=title>
                <p class="break-words text-xs text-slate-300">{text}</p>
            </Section>
        }
    });

    let issues = (!p.issues.is_empty()).then(|| {
        let items = p
            .issues
            .iter()
            .map(|i| {
                let class = match i.severity.as_str() {
                    "ERROR" => "text-rose-300",
                    "WARNING" => "text-amber-300",
                    _ => "text-slate-300",
                };
                let line = if i.line == 0 { String::new() } else { format!("Dòng {}: ", i.line) };
                view! { <li class=class>{line}{i.message.clone()}</li> }
            })
            .collect_view();
        view! {
            <Section title="Cảnh báo và lỗi">
                <ul class="max-h-48 list-disc space-y-0.5 overflow-y-auto pl-5 text-xs">{items}</ul>
                {p.issues_truncated.then(|| view! { <p class="mt-1 text-xs text-slate-500">"Còn nhiều mục nữa, chỉ hiện các mục đầu."</p> })}
            </Section>
        }
    });

    view! {
        {headline}
        <div class="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-5">
            <Stat label="Dòng có dữ liệu" value=p.total_rows />
            <Stat label="Thêm mới" value=p.new_rows />
            <Stat label="Cập nhật" value=p.updated_rows />
            <Stat label="Không đổi" value=p.unchanged_rows />
            <Stat label="Bỏ qua (lỗi)" value=p.error_rows />
        </div>
        {columns}
        {changes}
        {new_items}
        {unknown}
        {not_in_sheet}
        {unsaved}
        {issues}
    }
    .into_any()
}

#[component]
fn Section(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <div class="mt-4">
            <p class="mb-1.5 text-xs font-medium text-slate-300">{title}</p>
            {children()}
        </div>
    }
}
