use leptos::prelude::*;

use super::format::fmt_int;
use crate::api::plan::PlanStats;
use super::icons::{Icon, IconKind};

/// Thẻ KPI: tiêu đề + biểu tượng, nội dung là một hay nhiều `SourceLine`.
#[component]
pub fn StatCard(
    #[prop(into)] label: String,
    icon: IconKind,
    tile_class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5 transition duration-200 hover:-translate-y-0.5 hover:border-white/20 hover:bg-slate-900/80">
            <div class="flex items-center gap-3">
                <div class=format!("flex size-9 shrink-0 items-center justify-center rounded-xl {tile_class}")>
                    <Icon kind=icon class="size-4" />
                </div>
                <p class="text-sm text-slate-300">{label}</p>
            </div>
            <div class="mt-4 space-y-2">{children()}</div>
        </div>
    }
}

/// Một dòng số liệu: nguồn dữ liệu + giá trị.
/// Không có dữ liệu (`None`) thì hiện chữ giải thích, KHÔNG hiện số 0 để khỏi bị hiểu nhầm.
#[component]
pub fn SourceLine(
    #[prop(into)] source: String,
    value: Option<i64>,
    #[prop(into)] empty: String,
    #[prop(optional, into)] unit: String,
) -> impl IntoView {
    view! {
        <div class="flex items-baseline justify-between gap-3">
            <span class="text-xs text-slate-400">{source}</span>
            {match value {
                Some(v) => view! {
                    <span class="text-right text-2xl font-semibold tracking-tight text-white">
                        {fmt_int(v)}
                        " "
                        <span class="text-xs font-normal text-slate-400">{unit}</span>
                    </span>
                }
                .into_any(),
                None => view! {
                    <span class="text-right text-sm italic text-slate-500">{empty}</span>
                }
                .into_any(),
            }}
        </div>
    }
}

/// Dòng ghi chú nhỏ dưới các số liệu.
#[component]
pub fn CardNote(#[prop(into)] text: String) -> impl IntoView {
    view! { <p class="pt-1 text-[11px] leading-snug text-slate-500">{text}</p> }
}

/// Khung chứa biểu đồ hoặc danh sách: tiêu đề + nội dung bên trong.
#[component]
pub fn ChartCard(
    #[prop(into)] title: String,
    #[prop(into)] subtitle: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="h-full rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <h2 class="text-base font-semibold text-white">{title}</h2>
            <p class="mb-4 mt-0.5 text-xs text-slate-400">{subtitle}</p>
            {children()}
        </div>
    }
}
/// Các dòng số liệu của kế hoạch tự tính: thiết bị cần bảo trì, lượt, đã thực hiện (kèm thanh), chưa thực hiện.
/// Không có thiết bị nào có tần suất thì hiện chữ giải thích thay vì số 0.
#[component]
pub fn PlanLines(stats: PlanStats, #[prop(into)] empty: String) -> impl IntoView {
    if stats.devices_with_frequency == 0 {
        return view! { <p class="text-sm italic text-slate-500">{empty}</p> }.into_any();
    }
    let total = stats.total();
    let pct = if total > 0 { (stats.done * 100 / total) as i32 } else { 0 };
    let overdue_note = (stats.overdue > 0).then(|| {
        view! { <CardNote text=format!("Trong đó {} lượt đã quá hạn. Tính từ tần suất và Lịch sử bảo trì.", fmt_int(stats.overdue)) /> }
    });
    let no_history_note = (stats.no_history > 0).then(|| {
        view! { <CardNote text=format!("{} thiết bị chưa có lịch sử bảo trì nên chưa tính được kỳ.", fmt_int(stats.no_history)) /> }
    });
    view! {
        <SourceLine source="Cần bảo trì" value=Some(stats.devices_in_period) empty="" unit="thiết bị" />
        <SourceLine source="Đã thực hiện" value=Some(stats.done) empty="" unit="lượt" />
        <div class="h-1.5 w-full overflow-hidden rounded-full bg-white/10" aria-hidden="true">
            <div class="h-full rounded-full bg-emerald-400" style=format!("width: {pct}%")></div>
        </div>
        <SourceLine source="Chưa thực hiện" value=Some(stats.pending) empty="" unit="lượt" />
        {overdue_note}
        {no_history_note}
    }
    .into_any()
}
