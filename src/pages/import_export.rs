use leptos::prelude::*;

use crate::api::import::{commit_import, list_imports, preview_import, template_href};
use crate::browser::read_chosen_file;
use crate::components::cards::ChartCard;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::import_panels::{summary_text, PreviewPanel, RecentImportsTable};
use crate::components::modal::Modal;
use crate::components::page::PageHeader;
use crate::components::toast::Toasts;
use crate::state::UserContext;
use crate::components::export_links::ExportPanel;

#[component]
pub fn ImportExportPage() -> impl IntoView {
    let user = expect_context::<UserContext>();

    view! {
        <PageHeader
            title="Nhập / Xuất dữ liệu"
            description="Xuất dữ liệu ra CSV hoặc Excel. Quản trị viên có thể nhập từ file CSV (luôn xem trước, rồi xác nhận mới ghi)."
        />
        <div class="space-y-4">
            <ExportPanel />
            // UserContext là Resource: phải đọc trong Suspense để server và client hydrate khớp nhau
            <Suspense fallback=|| view! { <TableSkeleton /> }>
                {move || match user.0.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Ok(Some(u))) if u.is_admin() => view! { <ImportSection /> }.into_any(),
                    _ => view! {
                        <div class="rounded-2xl border border-dashed border-white/15 bg-white/[0.02] p-8 text-center">
                            <p class="text-sm font-medium text-slate-200">"Chỉ quản trị viên được nhập dữ liệu"</p>
                            <p class="mt-1 text-sm text-slate-400">
                                "Nếu bạn cần cập nhật dữ liệu từ file, hãy liên hệ quản trị viên."
                            </p>
                        </div>
                    }
                    .into_any(),
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn ImportSection() -> impl IntoView {
    let toasts = expect_context::<Toasts>();

    // (tên file, nội dung) của file đã chọn
    let file = RwSignal::new(None::<(String, String)>);
    let file_error = RwSignal::new(None::<String>);
    let confirm_open = RwSignal::new(false);
    let commit_error = RwSignal::new(None::<String>);
    let refresh = RwSignal::new(0u32);
    // Đổi số này để dựng lại ô chọn file (xóa tên file cũ) sau khi nhập xong
    let input_key = RwSignal::new(0u32);

    // ---- Xem trước: tự chạy khi chọn file ----
    let preview_action = Action::new(|input: &(String, String)| {
        let (name, text) = input.clone();
        async move { preview_import(name, text).await }
    });
    let checking = preview_action.pending();

    Effect::new(move |_| {
        if let Some((name, text)) = file.get() {
            preview_action.dispatch((name, text));
        }
    });

    let on_file = move |ev: leptos::ev::Event| {
        file_error.set(None);
        read_chosen_file(ev, move |result| match result {
            Ok(picked) => file.set(picked),
            Err(message) => {
                file.set(None);
                file_error.set(Some(message));
            }
        });
    };

    // ---- Nhập thật ----
    let commit_action = Action::new(|input: &(String, String)| {
        let (name, text) = input.clone();
        async move { commit_import(name, text).await }
    });
    let committing = commit_action.pending();

    Effect::new(move |_| match commit_action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            confirm_open.set(false);
            file.set(None);
            input_key.update(|n| *n += 1);
            refresh.update(|n| *n += 1);
        }
        Some(Ok(r)) => commit_error.set(Some(r.message)),
        Some(Err(_)) => commit_error.set(Some("Không kết nối được máy chủ. Vui lòng thử lại.".to_string())),
        None => {}
    });

    let on_commit = Callback::new(move |_| {
        commit_error.set(None);
        confirm_open.set(true);
    });

    let imports = Resource::new(move || refresh.get(), |_| list_imports());

    view! {
        <div class="space-y-4">
            <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
                <p class="text-sm font-semibold text-white">"Nhập lịch sử bảo trì từ file (dự phòng)"</p>
                <p class="mb-4 mt-1 text-xs text-slate-400">
                    "Dùng khi chưa đồng bộ được Google Sheet hoặc cần bổ sung dữ liệu thủ công. Dữ liệu nhập vào được dùng y như dữ liệu từ Google Sheet: Kế hoạch năm, Lịch tháng và Tổng quan tự cập nhật."
                </p>

                <p class="mb-3 text-sm font-semibold text-white">"1. Tải file mẫu và điền"</p>
                <div class="flex flex-wrap items-center gap-3">
                    <a
                        href=template_href()
                        download="mau_lich_su_bao_tri.csv"
                        class="inline-flex h-9 items-center rounded-full border border-white/10 px-4 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white"
                    >
                        "Tải file mẫu (CSV)"
                    </a>
                </div>
                <p class="mt-2 text-xs text-slate-500">
                    "Các cột: NGÀY BẢO TRÌ · ID THIẾT BỊ · HÌNH THỨC · NỘI DUNG BẢO TRÌ · NGƯỜI THỰC HIỆN · NGƯỜI HỖ TRỢ · GHI CHÚ (cùng tên cột với sheet Lịch sử bảo trì). Chỉ ID và NGÀY là bắt buộc. Ngày dạng dd/mm/yyyy hoặc yyyy-mm-dd, không được sau hôm nay."
                </p>

                <p class="mb-3 mt-6 text-sm font-semibold text-white">"2. Chọn file CSV"</p>
                {move || {
                    let _ = input_key.get();
                    view! {
                        <input
                            type="file"
                            accept=".csv,text/csv"
                            class="block w-full max-w-md cursor-pointer rounded-xl border border-white/10 bg-slate-900/70 text-sm text-slate-300 file:mr-3 file:cursor-pointer file:border-0 file:bg-cyan-400 file:px-4 file:py-2.5 file:text-sm file:font-semibold file:text-slate-950 hover:file:bg-cyan-300"
                            on:change=on_file
                        />
                    }
                }}
                <p class="mt-2 text-xs text-slate-500">
                    "Dạng CSV UTF-8, tối đa 500 KB. Trong Excel: Lưu thành → CSV UTF-8."
                </p>
                <p
                    class="mt-3 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
                    class:hidden=move || file_error.get().is_none()
                    role="alert"
                >
                    {move || file_error.get()}
                </p>
            </div>

            {move || {
                if file.with(|f| f.is_none()) {
                    return ().into_any();
                }
                if checking.get() {
                    return view! { <TableSkeleton /> }.into_any();
                }
                match preview_action.value().get() {
                    Some(Ok(p)) => view! { <PreviewPanel preview=p on_commit=on_commit /> }.into_any(),
                    Some(Err(e)) => view! {
                        <ErrorNotice title="Không kiểm tra được file." message=e.to_string() />
                    }
                    .into_any(),
                    None => view! { <TableSkeleton /> }.into_any(),
                }
            }}

            <ChartCard title="Nhập gần đây" subtitle="20 lần nhập mới nhất">
                <Transition fallback=|| view! { <p class="py-6 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                    {move || {
                        imports.get().map(|result| match result {
                            Ok(items) => view! { <RecentImportsTable items=items /> }.into_any(),
                            Err(e) => view! { <p class="py-6 text-center text-sm text-rose-300">{e.to_string()}</p> }
                                .into_any(),
                        })
                    }}
                </Transition>
            </ChartCard>
        </div>

        {move || {
            confirm_open.get().then(|| {
                let summary = preview_action
                    .value()
                    .get_untracked()
                    .and_then(|r| r.ok())
                    .map(|p| summary_text(&p))
                    .unwrap_or_default();
                view! {
                    <Modal title="Xác nhận nhập dữ liệu" on_close=Callback::new(move |_| confirm_open.set(false))>
                        <p class="text-sm leading-relaxed text-slate-300">{summary}</p>
                        <p class="mt-3 text-xs text-slate-500">
                            "Thao tác này ghi vào hệ thống và được lưu vào nhật ký. Dữ liệu đã có không bị ghi đè."
                        </p>
                        <p
                            class="mt-4 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
                            class:hidden=move || commit_error.get().is_none()
                            role="alert"
                        >
                            {move || commit_error.get()}
                        </p>
                        <div class="mt-6 flex justify-end gap-2">
                            <button
                                type="button"
                                class="h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white"
                                on:click=move |_| confirm_open.set(false)
                            >
                                "Quay lại"
                            </button>
                            <button
                                type="button"
                                class="h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60"
                                disabled=move || committing.get()
                                on:click=move |_| {
                                    if let Some((name, text)) = file.get_untracked() {
                                        commit_action.dispatch((name, text));
                                    }
                                }
                            >
                                {move || if committing.get() { "Đang nhập..." } else { "Xác nhận nhập" }}
                            </button>
                        </div>
                    </Modal>
                }
            })
        }}
    }
}
