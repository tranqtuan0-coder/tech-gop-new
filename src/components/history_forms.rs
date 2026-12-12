use leptos::prelude::*;

use super::modal::Modal;
use super::toast::Toasts;
use crate::api::history::{add_history_entry, delete_history_entry, DeviceOption, HistoryItem};
use crate::browser::scroll_into_view;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";
const TEXTAREA_CLASS: &str = "w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 py-2.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-500 px-5 text-sm font-semibold text-white transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";

/// Hiện lỗi trong hộp thoại, cuộn tới nó và báo thêm bằng toast.
fn show_error(error: RwSignal<Option<String>>, toasts: Toasts, message: String) {
    toasts.push(false, message.clone());
    error.set(Some(message));
    set_timeout(|| scroll_into_view(".fixed p[role=alert]:not(.hidden)"), std::time::Duration::from_millis(50));
}

/// Thêm tay một lần bảo trì.
#[component]
pub fn AddHistoryModal(
    devices: Vec<DeviceOption>,
    /// Hôm nay, dạng YYYY-MM-DD (ngày bảo trì không được sau hôm nay)
    today: String,
    on_close: Callback<()>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();

    let code = RwSignal::new(String::new());
    let date = RwSignal::new(today.clone());
    let form = RwSignal::new(String::new());
    let content = RwSignal::new(String::new());
    let by = RwSignal::new(String::new());
    let helper = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);

    type Input = (String, String, String, String, String, String, String);
    let action = Action::new(move |input: &Input| {
        let (code, date, form, content, by, helper, note) = input.clone();
        async move { add_history_entry(code, date, form, content, by, helper, note).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_saved.run(());
        }
        Some(Ok(r)) => show_error(error, toasts, r.message),
        Some(Err(_)) => show_error(error, toasts, "Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
        None => {}
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error.set(None);
        if code.get().trim().is_empty() {
            error.set(Some("Hãy chọn thiết bị (ID).".to_string()));
            return;
        }
        if date.get().trim().is_empty() {
            error.set(Some("Hãy chọn ngày bảo trì.".to_string()));
            return;
        }
        action.dispatch((code.get(), date.get(), form.get(), content.get(), by.get(), helper.get(), note.get()));
    };

    let options = devices
        .into_iter()
        .map(|d| view! { <option value=d.code.clone()>{d.name}</option> })
        .collect_view();

    view! {
        <Modal title="Thêm lần bảo trì" on_close=on_close>
            <form class="space-y-4" on:submit=on_submit>
                <label class="block">
                    <span class=LABEL_CLASS>"Thiết bị (ID)"</span>
                    <input
                        type="text"
                        list="history-device-options"
                        placeholder="Gõ ID hoặc chọn, ví dụ A0004"
                        autocomplete="off"
                        class=INPUT_CLASS
                        prop:value=move || code.get()
                        on:input=move |ev| code.set(event_target_value(&ev))
                    />
                    <datalist id="history-device-options">{options}</datalist>
                </label>

                <label class="block">
                    <span class=LABEL_CLASS>"Ngày bảo trì"</span>
                    <input
                        type="date"
                        class=INPUT_CLASS
                        max=today
                        prop:value=move || date.get()
                        on:input=move |ev| date.set(event_target_value(&ev))
                    />
                </label>

                <label class="block">
                    <span class=LABEL_CLASS>"Hình thức"</span>
                    <input
                        type="text"
                        placeholder="Định kỳ, đột xuất..."
                        class=INPUT_CLASS
                        prop:value=move || form.get()
                        on:input=move |ev| form.set(event_target_value(&ev))
                    />
                </label>

                <label class="block">
                    <span class=LABEL_CLASS>"Nội dung bảo trì"</span>
                    <textarea
                        rows="3"
                        class=TEXTAREA_CLASS
                        prop:value=move || content.get()
                        on:input=move |ev| content.set(event_target_value(&ev))
                    ></textarea>
                </label>

                <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                    <label class="block">
                        <span class=LABEL_CLASS>"Người thực hiện"</span>
                        <input
                            type="text"
                            class=INPUT_CLASS
                            prop:value=move || by.get()
                            on:input=move |ev| by.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="block">
                        <span class=LABEL_CLASS>"Người hỗ trợ"</span>
                        <input
                            type="text"
                            class=INPUT_CLASS
                            prop:value=move || helper.get()
                            on:input=move |ev| helper.set(event_target_value(&ev))
                        />
                    </label>
                </div>

                <label class="block">
                    <span class=LABEL_CLASS>"Ghi chú"</span>
                    <input
                        type="text"
                        class=INPUT_CLASS
                        prop:value=move || note.get()
                        on:input=move |ev| note.set(event_target_value(&ev))
                    />
                </label>

                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>

                <div class="flex justify-end gap-2 pt-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="submit" class=SUBMIT_CLASS disabled=move || pending.get()>
                        {move || if pending.get() { "Đang lưu..." } else { "Thêm" }}
                    </button>
                </div>
            </form>
        </Modal>
    }
}

/// Xác nhận xóa một dòng nhập tay hoặc từ file.
#[component]
pub fn DeleteHistoryModal(item: HistoryItem, on_close: Callback<()>, on_deleted: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_history_entry(id).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_deleted.run(());
        }
        Some(Ok(r)) => show_error(error, toasts, r.message),
        Some(Err(_)) => show_error(error, toasts, "Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
        None => {}
    });

    view! {
        <Modal title="Xóa lần bảo trì" on_close=on_close>
            <div class="space-y-4">
                <div class="rounded-xl border border-white/10 bg-white/[0.03] px-3.5 py-3">
                    <p class="font-mono text-sm text-cyan-300">{item.code.clone()}</p>
                    <p class="text-sm text-white">{item.name.clone()}</p>
                    <p class="mt-1 text-xs text-slate-400">{format!("Ngày {}", item.date)}</p>
                </div>
                <p class="text-sm text-slate-300">
                    "Xóa dòng này khỏi Lịch sử bảo trì? Kế hoạch bảo trì sẽ tự tính lại. Không hoàn tác được."
                </p>
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">
                    {move || error.get()}
                </p>
                <div class="flex justify-end gap-2 pt-2">
                    <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                    <button type="button" class=DANGER_CLASS disabled=move || pending.get() on:click=move |_| { action.dispatch(()); }>
                        {move || if pending.get() { "Đang xóa..." } else { "Xóa" }}
                    </button>
                </div>
            </div>
        </Modal>
    }
}
