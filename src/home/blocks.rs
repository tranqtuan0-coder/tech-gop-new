//! Các khối của trang chủ. Mỗi khối gắn với một tính năng (`crate::apps::FEATURES`) và CHỈ được dựng khi người dùng
//! được dùng tính năng đó: tính năng bị tắt thì khối ẩn hẳn và không gọi dữ liệu của nó.
use leptos::prelude::*;
use leptos_router::components::A;

use super::config::SHORTCUTS;
use super::kpi::KpiRow;
use crate::api::apps::home_recent_activity;
use crate::api::dashboard::{dashboard_data, DashboardData};
use crate::components::cards::ChartCard;
use crate::components::charts::{BarChart, GroupDonut};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::icons::Icon;
use crate::components::year_select::YearSelect;
use crate::event_visual::api::{load_week, upcoming_banquet, EventSummary};
use crate::pages::dashboard::{overdue_list, recent_list, upcoming_list};
use crate::state::AppState;

const NOT_LOADED: &str = "Không tải được dữ liệu.";

/// Buổi trong ngày theo giờ bắt đầu (8, 11, 18 giờ).
fn slot_label(slot: i32) -> &'static str {
    match slot {
        8 => "Sáng",
        11 => "Trưa",
        18 => "Tối",
        _ => "",
    }
}

/// "2026-12-12" -> "12/12". Chuỗi lạ thì giữ nguyên.
fn short_date(iso: &str) -> String {
    match iso.split('-').collect::<Vec<_>>().as_slice() {
        [_, m, d] => format!("{d}/{m}"),
        _ => iso.to_string(),
    }
}

/// `with_slot`: có ghi buổi (Sáng/Trưa/Tối) không. Banquet chỉ phân buổi gần đúng (trước/sau 14 giờ) nên không ghi buổi,
/// giờ thật nằm ở nhãn bên phải.
fn event_list(items: Vec<EventSummary>, empty: &'static str, with_slot: bool) -> AnyView {
    if items.is_empty() {
        return view! { <p class="py-8 text-center text-sm text-slate-500">{empty}</p> }.into_any();
    }
    let rows = items
        .into_iter()
        .map(|e| {
            let when = if with_slot { format!("{} · {}", short_date(&e.date), slot_label(e.slot)) } else { short_date(&e.date) };
            view! {
                <li class="flex items-start justify-between gap-3 py-3">
                    <div class="min-w-0">
                        <p class="text-xs text-slate-400">{when}</p>
                        <p class="truncate text-sm text-slate-100">{e.event_name}</p>
                    </div>
                    <span class="shrink-0 rounded-full bg-cyan-400/10 px-2 py-0.5 text-[11px] text-cyan-300">{e.event_type}</span>
                </li>
            }
        })
        .collect_view();
    view! { <ul class="divide-y divide-white/5">{rows}</ul> }.into_any()
}

/// Toàn bộ phần thân trang chủ, theo danh sách tính năng người dùng được dùng.
#[component]
pub fn HomeBlocks(features: Vec<String>) -> impl IntoView {
    let state = expect_context::<AppState>();
    let has = |k: &str| features.iter().any(|f| f == k);
    let overview = has("maintenance.overview");
    // Một lần gọi dữ liệu Tổng quan cho cả các thẻ lẫn khối "Theo nhóm"; không được dùng Tổng quan thì không gọi
    let data = Resource::new(move || state.year.get(), move |y| async move {
        if overview { dashboard_data(y, None).await.map(Some) } else { Ok(None) }
    });
    let banquet = has("banquet.view");
    let events = has("events.week");

    let tiles = SHORTCUTS
        .iter()
        .filter(|s| s.features.iter().any(|k| has(k)))
        .map(|s| {
            view! {
                <A
                    href=s.href
                    attr:class="flex items-center gap-3 rounded-xl border border-white/10 bg-slate-900/60 px-3.5 py-3 transition hover:border-cyan-400/40 hover:bg-slate-900"
                >
                    <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-cyan-400/15 text-cyan-300">
                        <Icon kind=s.icon class="size-5" />
                    </span>
                    <span class="min-w-0">
                        <span class="block text-sm font-semibold text-slate-100">{s.label}</span>
                        <span class="block text-xs text-slate-400">{s.desc}</span>
                    </span>
                </A>
            }
        })
        .collect_view();
    let has_tiles = SHORTCUTS.iter().any(|s| s.features.iter().any(|k| has(k)));

    view! {
        {has_tiles.then(|| view! {
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4">{tiles}</div>
        })}
        {overview.then(|| view! { <OverviewBlocks data=data /> })}
        <div class="grid grid-cols-1 gap-3 sm:gap-4 md:grid-cols-2 xl:grid-cols-3">
            {overview.then(|| view! { <GroupCard data=data /> })}
            {banquet.then(|| view! { <BanquetCard /> })}
            {events.then(|| view! { <WeekEventsCard /> })}
            <ActivityCard />
        </div>
    }
}

/// Thẻ số, biểu đồ tuần, sắp đến hạn, theo nhóm: cùng thuộc tính năng Tổng quan, dùng chung một lần gọi dữ liệu.
#[component]
fn OverviewBlocks(data: Resource<Result<Option<DashboardData>, ServerFnError>>) -> impl IntoView {
    view! {
        <div class="flex justify-end">
            <YearSelect />
        </div>
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                data.get().map(|r| match r {
                    Ok(None) => ().into_any(),
                    Ok(Some(d)) => {
                        let (year, month) = (d.year, d.month);
                        let mp_total = d.month_plan.total();
                        let counts: Vec<i64> = d.week_plan.iter().map(|w| w.count).collect();
                        let labels: Vec<String> = d.week_plan.iter().map(|w| format!("Tuần {}", w.week)).collect();
                        let ranges: Vec<String> = d.week_plan.iter().map(|w| w.range.clone()).collect();
                        let current = d.week_plan.iter().position(|w| w.current).map(|i| i as i32 + 1).unwrap_or(0);
                        let empty = if mp_total > 0 {
                            String::new()
                        } else {
                            format!("Tháng {month}/{year} chưa có lượt bảo trì nào (cần thiết bị có tần suất và lịch sử bảo trì)")
                        };
                        // Trang chủ xếp "Sắp đến hạn" và "Quá hạn" chồng nhau cạnh biểu đồ: mỗi thẻ 3 dòng cho vừa chiều cao
                        // biểu đồ (ảnh mẫu đã duyệt). Danh sách đầy đủ ở Bảo trì → Tổng quan.
                        let upcoming: Vec<_> = d.upcoming.iter().take(3).cloned().collect();
                        let overdue: Vec<_> = d.overdue.iter().take(3).cloned().collect();
                        let overdue_total = d.overdue_total;
                        let year_label = d.year;
                        view! {
                            <KpiRow data=d />
                            <div class="grid grid-cols-1 gap-3 sm:gap-4 lg:grid-cols-3">
                                <div class="lg:col-span-2">
                                    <ChartCard
                                        title=format!("Kế hoạch bảo trì theo tuần · tháng {month}/{year}")
                                        subtitle="Số thiết bị có ngày bảo trì hoặc đến kỳ mỗi tuần"
                                    >
                                        <BarChart counts=counts labels=labels sub_labels=ranges selected=current empty_message=empty />
                                    </ChartCard>
                                </div>
                                <div class="flex flex-col gap-3 sm:gap-4">
                                    <ChartCard title="Sắp đến hạn" subtitle="Đến hạn trong 30 ngày tới">
                                        {upcoming_list(upcoming)}
                                    </ChartCard>
                                    <ChartCard
                                        title="Quá hạn"
                                        subtitle=format!("Kỳ bảo trì năm {year_label} đã đến hạn mà chưa có thực hiện")
                                    >
                                        {overdue_list(overdue, overdue_total)}
                                    </ChartCard>
                                </div>
                            </div>
                        }
                        .into_any()
                    }
                    Err(e) => view! { <ErrorNotice title="Không tải được số liệu." message=e.to_string() /> }.into_any(),
                })
            }}
        </Transition>
    }
}

/// Khối "Theo nhóm thiết bị": cùng nguồn dữ liệu với các thẻ Tổng quan, nằm chung hàng với lịch tiệc, sự kiện, hoạt động.
#[component]
fn GroupCard(data: Resource<Result<Option<DashboardData>, ServerFnError>>) -> impl IntoView {
    view! {
        <ChartCard title="Theo nhóm thiết bị" subtitle="Tỷ trọng số thiết bị của từng nhóm">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || data.get().map(|r| match r {
                    Ok(Some(d)) => view! { <GroupDonut groups=d.groups /> }.into_any(),
                    _ => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}

#[component]
fn BanquetCard() -> impl IntoView {
    let list = Resource::new(|| (), |_| upcoming_banquet(7));
    view! {
        <ChartCard title="Lịch tiệc 7 ngày tới" subtitle="Từ Banquet, kèm giờ">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || list.get().map(|r| match r {
                    Ok(items) => event_list(items, "Không có tiệc nào trong 7 ngày tới.", false),
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}

#[component]
fn WeekEventsCard() -> impl IntoView {
    let week = Resource::new(|| (), |_| load_week(None, None));
    view! {
        <ChartCard title="Lịch sự kiện tuần này" subtitle="Từ mục Lịch, từ hôm nay trở đi">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || week.get().map(|r| match r {
                    Ok(w) => {
                        let today = w.today.clone();
                        let items: Vec<EventSummary> = w.events.into_iter().filter(|e| e.date >= today).take(6).collect();
                        event_list(items, "Không còn sự kiện nào trong tuần này.", true)
                    }
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}

#[component]
fn ActivityCard() -> impl IntoView {
    let recent = Resource::new(|| (), |_| home_recent_activity());
    view! {
        <ChartCard title="Hoạt động gần đây" subtitle="Nhập dữ liệu và thay đổi dữ liệu mới nhất">
            <Transition fallback=|| view! { <p class="py-8 text-center text-sm text-slate-500">"Đang tải..."</p> }>
                {move || recent.get().map(|r| match r {
                    Ok(items) => recent_list(items),
                    Err(_) => view! { <p class="py-8 text-center text-sm text-slate-500">{NOT_LOADED}</p> }.into_any(),
                })}
            </Transition>
        </ChartCard>
    }
}
