//! Bộ lọc nhóm/trạng thái dùng chung cho Kế hoạch năm và Lịch tháng.
//! Chọn xong bấm "Xem kết quả" mới áp dụng (không có ô tìm kiếm).

use leptos::prelude::*;

use super::form::FilterSelect;

/// `status_options`: (mã lọc gửi lên server, nhãn hiện cho người dùng).
/// `on_apply` nhận (nhóm, mã trạng thái); rỗng = tất cả.
#[component]
pub fn PlanFilters(
    groups: Signal<Vec<String>>,
    /// Giá trị đang áp dụng (để chọn lại khi bộ lọc bị đặt lại từ nơi khác).
    group: Signal<String>,
    status: Signal<String>,
    status_all_label: &'static str,
    status_options: &'static [(&'static str, &'static str)],
    on_apply: Callback<(String, String)>,
) -> impl IntoView {
    // Giá trị đang chọn nhưng CHƯA áp dụng
    let group_draft = RwSignal::new(group.get_untracked());
    let status_draft = RwSignal::new(status.get_untracked());

    let labels = Signal::derive(move || status_options.iter().map(|(_, l)| l.to_string()).collect::<Vec<_>>());
    let value = Signal::derive(move || {
        let code = status_draft.get();
        status_options
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, l)| l.to_string())
            .unwrap_or_default()
    });
    let on_label = Callback::new(move |label: String| {
        let code = status_options
            .iter()
            .find(|(_, l)| *l == label)
            .map(|(c, _)| c.to_string())
            .unwrap_or_default();
        status_draft.set(code);
    });

    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                <FilterSelect
                    label="Nhóm thiết bị"
                    all_label="Tất cả nhóm"
                    value=Signal::from(group_draft)
                    options=groups
                    on_change=Callback::new(move |v: String| group_draft.set(v))
                />
                <FilterSelect label="Trạng thái" all_label=status_all_label value=value options=labels on_change=on_label />
                <div class="flex items-end">
                    <button
                        type="button"
                        class="h-10 w-full rounded-xl bg-cyan-400 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
                        on:click=move |_| on_apply.run((group_draft.get_untracked(), status_draft.get_untracked()))
                    >
                        "Xem kết quả"
                    </button>
                </div>
            </div>
        </div>
    }
}
