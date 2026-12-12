use leptos::prelude::*;

use crate::api::dashboard::{dashboard_data, DashboardData};
use crate::components::cards::{CardNote, ChartCard, PlanLines, SourceLine, StatCard};
use crate::components::charts::{BarChart, GroupDonut};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::format::fmt_int;
use crate::components::icons::{Icon, IconKind};
use crate::components::page::PageHeader;
use crate::components::year_select::YearSelect;
use crate::state::AppState;

#[component]
pub fn DashboardPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    // None = chưa chọn: server dùng tháng hiện tại (giờ Việt Nam)
    let month = RwSignal::new(None::<i32>);
    let data = Resource::new(
        move || (state.year.get(), month.get()),
        |(year, month)| dashboard_data(year, month),
    );

    // Tháng đang hiển thị: người dùng đã chọn, hoặc tháng hiện tại do server trả về
    let shown_month = move || {
        month
            .get()
            .or_else(|| data.get().and_then(|r| r.ok()).map(|d| d.month))
            .unwrap_or(0)
    };

    let month_options = move || {
        (1..=12)
            .map(|m| {
                view! {
                    <option class="bg-slate-900" value=m.to_string() selected=move || shown_month() == m>
                        {format!("Tháng {m}")}
                    </option>
                }
            })
            .collect_view()
    };

    let on_month_change = move |ev: leptos::ev::Event| {
        if let Ok(m) = event_target_value(&ev).parse::<i32>() {
            month.set(Some(m));
        }
    };

    view! {
        <PageHeader
            title="Tổng quan"
            description="Tình trạng bảo trì thiết bị theo năm và tháng được chọn"
        >
            <YearSelect />
            // Ô chọn tháng phụ thuộc Resource (tháng do server trả về): bọc cả <select> trong Suspense
            <Suspense fallback=|| view! {
                <select
                    disabled
                    class="h-9 rounded-full border border-white/10 bg-slate-900/60 px-4 text-xs font-medium text-slate-100"
                    aria-label="Chọn tháng"
                ></select>
            }>
                <select
                    class="h-9 rounded-full border border-white/10 bg-slate-900/60 px-4 text-xs font-medium text-slate-100 focus:outline-none focus:ring-2 focus:ring-cyan-400/40"
                    aria-label="Chọn tháng"
                    on:change=on_month_change
                >
                    {month_options}
                </select>
            </Suspense>
            <a
                href="/import-export"
                class="inline-flex h-9 items-center gap-2 rounded-full bg-white px-4 text-xs font-medium text-slate-900 transition hover:bg-slate-200"
            >
                <Icon kind=IconKind::Download class="size-4" />
                "Xuất dữ liệu"
            </a>
        </PageHeader>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                data.get().map(|result| match result {
                    Ok(d) => view! { <DashboardBody data=d /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được số liệu tổng quan." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}


/// Danh sách "Sắp đến hạn" (dùng ở Tổng quan và trang chủ).
pub fn upcoming_list(items: Vec<crate::api::dashboard::UpcomingItem>) -> AnyView {
    if items.is_empty() {
        view! { <p class="py-10 text-center text-sm text-slate-500">"Không có thiết bị nào sắp đến hạn."</p> }
            .into_any()
    } else {
        let rows = items
            .into_iter()
            .map(|item| {
                let href = format!("/equipment/{}", item.code);
                view! {
                    <li class="flex items-start justify-between gap-3 py-3">
                        <div class="min-w-0">
                            <a href=href class="font-mono text-xs text-cyan-300 hover:text-cyan-200">{item.code}</a>
                            <p class="truncate text-sm text-slate-100">{item.name}</p>
                        </div>
                        <div class="shrink-0 text-right">
                            <p class="text-xs text-slate-300">{item.week_label}</p>
                            <span class="mt-1 inline-block rounded-full bg-white/5 px-2 py-0.5 text-[11px] text-slate-400">
                                {item.group_name}
                            </span>
                        </div>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="divide-y divide-white/5">{rows}</ul> }.into_any()
    }
}

/// Danh sách "Quá hạn" (trang chủ): thiết bị có kỳ đã đến hạn mà chưa có thực hiện. `total` là số thiết bị quá hạn thật sự,
/// có thể lớn hơn số dòng đang hiện.
pub fn overdue_list(items: Vec<crate::api::dashboard::OverdueItem>, total: i64) -> AnyView {
    if items.is_empty() {
        return view! { <p class="py-10 text-center text-sm text-slate-500">"Không có thiết bị nào quá hạn."</p> }.into_any();
    }
    let more = total - items.len() as i64;
    let rows = items
        .into_iter()
        .map(|item| {
            let href = format!("/equipment/{}", item.code);
            let late = if item.periods > 1 {
                format!("Trễ {} ngày · {} kỳ", item.days_late, item.periods)
            } else {
                format!("Trễ {} ngày", item.days_late)
            };
            view! {
                <li class="flex items-start justify-between gap-3 py-3">
                    <div class="min-w-0">
                        <a href=href class="font-mono text-xs text-cyan-300 hover:text-cyan-200">{item.code}</a>
                        <p class="truncate text-sm text-slate-100">{item.name}</p>
                    </div>
                    <div class="shrink-0 text-right">
                        <p class="text-xs text-slate-300">{format!("Đến hạn {}", item.due_label)}</p>
                        <span class="mt-1 inline-block rounded-full bg-rose-500/15 px-2 py-0.5 text-[11px] font-semibold text-rose-300">
                            {late}
                        </span>
                    </div>
                </li>
            }
        })
        .collect_view();
    view! {
        <ul class="divide-y divide-white/5">{rows}</ul>
        {(more > 0).then(|| view! {
            <p class="border-t border-white/5 pt-3 text-center text-xs text-slate-500">
                {format!("Còn {more} thiết bị quá hạn khác")}
            </p>
        })}
    }
    .into_any()
}

/// Danh sách "Hoạt động gần đây" (dùng ở Tổng quan và trang chủ).
pub fn recent_list(items: Vec<crate::api::dashboard::RecentItem>) -> AnyView {
    if items.is_empty() {
        view! { <p class="py-10 text-center text-sm text-slate-500">"Chưa có hoạt động nào."</p> }.into_any()
    } else {
        let rows = items
            .into_iter()
            .map(|item| {
                let meta = format!(
                    "{} · {}",
                    item.when,
                    item.who.unwrap_or_else(|| "Hệ thống".to_string())
                );
                view! {
                    <li class="py-3">
                        <p class="text-sm text-slate-100">{item.summary.unwrap_or_default()}</p>
                        <p class="mt-0.5 text-xs text-slate-500">{meta}</p>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="divide-y divide-white/5">{rows}</ul> }.into_any()
    }
}

#[component]
fn DashboardBody(data: DashboardData) -> impl IntoView {
    let year = data.year;
    let month = data.month;
    let yp = data.year_plan.clone();
    let mp = data.month_plan.clone();
    // Ba thẻ thực hiện chỉ có số khi năm đó có ít nhất một lượt trong kế hoạch tự tính
    let has_plan = yp.total() > 0;
    let (done_n, in_progress_n, overdue_n) = (yp.done, yp.in_progress(), yp.overdue);
    let plan_empty = "Chưa có lượt bảo trì nào";
    let no_history_note = (yp.no_history > 0).then(|| {
        view! {
            <CardNote text=format!(
                "{} thiết bị có tần suất nhưng chưa bảo trì lần nào nên chưa tính được kỳ",
                fmt_int(yp.no_history)
            ) />
        }
    });
    let upcoming = upcoming_list(data.upcoming);
    let recent = recent_list(data.recent);
        // Biểu đồ cột chỉ hiện thông báo khi năm đó chưa có kế hoạch năm
    let chart_message = if mp.total() > 0 {
        String::new()
    } else {
        format!("Tháng {month}/{year} chưa có lượt bảo trì nào (cần thiết bị có tần suất và lịch sử bảo trì)")
    };
    // Lấy sẵn các giá trị dùng trong nhiều thẻ, vì nội dung mỗi thẻ là một hàm `move`
    let equipment_total = data.equipment_total;
    let group_count = data.groups.len();
    let groups = data.groups;
    let week_counts: Vec<i64> = data.week_plan.iter().map(|w| w.count).collect();
    let week_labels: Vec<String> = data.week_plan.iter().map(|w| format!("Tuần {}", w.week)).collect();
    let week_ranges: Vec<String> = data.week_plan.iter().map(|w| w.range.clone()).collect();
    let current_week = data.week_plan.iter().position(|w| w.current).map(|i| i as i32 + 1).unwrap_or(0);
    view! {
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3">
            <StatCard label="Tổng số thiết bị" icon=IconKind::Equipment tile_class="bg-cyan-400/15 text-cyan-300">
                                <SourceLine source="Đang quản lý" value=Some(equipment_total) empty="" unit="thiết bị" />
                <CardNote text=format!("{group_count} nhóm thiết bị") />
            </StatCard>

            <StatCard
                label=format!("Cần bảo trì trong năm {year}")
                icon=IconKind::CalendarYear
                tile_class="bg-blue-400/15 text-blue-300"
            >
                <PlanLines stats=yp empty="Chưa có thiết bị nào có tần suất bảo trì" />
            </StatCard>

            <StatCard
                label=format!("Cần bảo trì trong tháng {month}/{year}")
                icon=IconKind::CalendarMonth
                tile_class="bg-violet-400/15 text-violet-300"
            >
                <PlanLines stats=mp empty="Chưa có thiết bị nào có tần suất bảo trì" />
            </StatCard>

            <StatCard label="Công việc đã hoàn thành" icon=IconKind::Check tile_class="bg-emerald-400/15 text-emerald-300">
                <SourceLine source=format!("Năm {year}") value=has_plan.then_some(done_n) empty=plan_empty unit="lượt" />
                {has_plan.then(|| view! { <CardNote text="Lượt có ngày bảo trì thật trong Lịch sử bảo trì." /> })}
            </StatCard>

            <StatCard label="Công việc đang thực hiện" icon=IconKind::History tile_class="bg-amber-400/15 text-amber-300">
                <SourceLine source=format!("Năm {year}") value=has_plan.then_some(in_progress_n) empty=plan_empty unit="lượt" />
                {has_plan.then(|| view! { <CardNote text="Đã đến kỳ nhưng chưa quá hạn (hiện X vàng ở Kế hoạch năm)." /> })}
            </StatCard>

            <StatCard label="Công việc trễ hạn" icon=IconKind::Alert tile_class="bg-rose-400/15 text-rose-300">
                <SourceLine source=format!("Năm {year}") value=has_plan.then_some(overdue_n) empty=plan_empty unit="lượt" />
                {no_history_note}
            </StatCard>
        </div>

        <div class="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-3">
            <div class="lg:col-span-2">
                <ChartCard
                    title=format!("Kế hoạch bảo trì theo tuần · tháng {month}/{year}")
                    subtitle="Số thiết bị có ngày bảo trì hoặc đến kỳ mỗi tuần, chỉ tính các ngày thuộc tháng này"
                >
                    <BarChart
                        counts=week_counts
                        labels=week_labels
                        sub_labels=week_ranges
                        selected=current_week
                        empty_message=chart_message
                    />
                </ChartCard>
            </div>
            <ChartCard title="Phân bổ theo nhóm thiết bị" subtitle="Tỷ trọng số thiết bị của từng nhóm">
                                <GroupDonut groups=groups />
            </ChartCard>
        </div>

        <div class="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-2">
            <ChartCard title="Sắp đến hạn" subtitle="Thiết bị đến hạn trong 30 ngày tới">
                {upcoming}
            </ChartCard>
            <ChartCard title="Hoạt động gần đây" subtitle="Nhập dữ liệu và thay đổi dữ liệu mới nhất">
                {recent}
            </ChartCard>
        </div>
    }
}