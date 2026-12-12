//! Cài đặt → Nguồn dữ liệu → Mail (ADMIN): quét hộp thư thủ công, đọc PDF phiếu và lưu vào cơ sở dữ liệu.
//! Dùng hàm server `scan_mail` / `refresh_mail`; quyền vẫn do server kiểm (chỉ ADMIN).

use leptos::form::ActionForm;
use leptos::prelude::*;

use crate::event_visual::api::{RefreshMail, ScanMail, ScanReport};

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60 sm:w-56";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const SUBMIT_CLASS: &str = "h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const SECONDARY_CLASS: &str = "h-11 rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";

fn err_text(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        other => other.to_string(),
    }
}

/// Báo cáo sau khi quét: số liệu và các dòng thông báo; hoặc lỗi.
fn report_view(r: Result<ScanReport, ServerFnError>) -> AnyView {
    match r {
        Ok(rep) => view! {
            <div class="mt-4 rounded-xl border border-white/10 bg-slate-900/70 p-4 text-sm text-slate-200" role="status">
                <p>
                    {format!(
                        "Mail tìm thấy: {} · PDF đã đọc: {} · Thêm mới: {} · Ghi đè: {} · Bỏ qua (phiếu cũ hơn): {}",
                        rep.mails_found, rep.pdfs_read, rep.inserted, rep.updated, rep.skipped_older,
                    )}
                </p>
                <ul class="mt-2 list-disc space-y-1 pl-5 text-xs text-slate-400">
                    {rep.messages.iter().map(|m| view! { <li>{m.clone()}</li> }).collect_view()}
                </ul>
            </div>
        }
        .into_any(),
        Err(e) => view! { <p class=format!("mt-4 {ERROR_CLASS}") role="alert">{err_text(&e)}</p> }.into_any(),
    }
}

#[component]
pub fn MailScanPanel() -> impl IntoView {
    let scan = ServerAction::<ScanMail>::new();
    let refresh = ServerAction::<RefreshMail>::new();
    let busy = Signal::derive(move || scan.pending().get() || refresh.pending().get());
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <h3 class="text-sm font-semibold text-white">"Mail lịch tiệc (WP.VVK)"</h3>
            <p class="mb-4 mt-1 text-sm text-slate-400">
                "Lấy mail có tiêu đề [beo.np.vvk], đọc PDF WP.VVK và lưu vào cơ sở dữ liệu. "
                "Để trống ngày để chỉ lấy mail mới từ lần quét trước."
            </p>
            <div class="flex flex-wrap items-end gap-3">
                <ActionForm action=scan attr:class="flex flex-wrap items-end gap-3">
                    <div>
                        <label class=LABEL_CLASS for="mail-since">"Quét lại từ ngày (tùy chọn)"</label>
                        <input id="mail-since" type="date" name="since" class=INPUT_CLASS />
                    </div>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || busy.get()>
                        {move || if scan.pending().get() { "Đang quét…" } else { "Quét ngay" }}
                    </button>
                </ActionForm>
                <ActionForm action=refresh>
                    <button
                        type="submit"
                        class=SECONDARY_CLASS
                        title="Chỉ lấy mail mới trong 3 ngày gần đây"
                        disabled=move || busy.get()
                    >
                        {move || if refresh.pending().get() { "Đang quét…" } else { "Quét mail mới (3 ngày gần đây)" }}
                    </button>
                </ActionForm>
            </div>
            {move || scan.value().get().map(report_view)}
            {move || refresh.value().get().map(report_view)}
        </div>
    }
}
