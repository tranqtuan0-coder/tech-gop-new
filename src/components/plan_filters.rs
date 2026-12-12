//! Ô tìm kiếm + bộ lọc nhóm/trạng thái dùng chung cho Kế hoạch năm và Lịch tháng.

use leptos::prelude::*;

use super::form::FilterSelect;
use super::icons::{Icon, IconKind};

/// `status_options`: (mã lọc gửi lên server, nhãn hiện cho người dùng).
#[component]
pub fn PlanFilters(
    draft: RwSignal<String>,
    on_search: Callback<String>,
    groups: Signal<Vec<String>>,
    group: Signal<String>,
    on_group: Callback<String>,
    status_all_label: &'static str,
    status_options: &'static [(&'static str, &'static str)],
    status: Signal<String>,
    on_status: Callback<String>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let labels = Signal::derive(move || status_options.iter().map(|(_, l)| l.to_string()).collect::<Vec<_>>());
    let value = Signal::derive(move || {
        let code = status.get();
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
        on_status.run(code);
    });

    view! {
        <div class="space-y-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <form
                class="flex gap-2"
                on:submit=move |ev: leptos::ev::SubmitEvent| {
                    ev.prevent_default();
                    on_search.run(draft.get());
                }
            >
                <div class="relative flex-1">
                    <span class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400">
                        <Icon kind=IconKind::Search class="size-4" />
                    </span>
                    <input
                        type="search"
                        placeholder="Tìm theo ID, tên hoặc vị trí..."
                        class="h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 pl-10 pr-3 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                    />
                </div>
                <button
                    type="submit"
                    class="h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
                >
                    "Tìm"
                </button>
            </form>
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                <FilterSelect
                    label="Nhóm thiết bị"
                    all_label="Tất cả nhóm"
                    value=group
                    options=groups
                    on_change=on_group
                />
                <FilterSelect
                    label="Trạng thái"
                    all_label=status_all_label
                    value=value
                    options=labels
                    on_change=on_label
                />
                <div class="flex items-end">
                    <button
                        type="button"
                        class="h-10 w-full rounded-xl border border-white/10 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white"
                        on:click=move |_| on_clear.run(())
                    >
                        "Xóa bộ lọc"
                    </button>
                </div>
            </div>
        </div>
    }
}
