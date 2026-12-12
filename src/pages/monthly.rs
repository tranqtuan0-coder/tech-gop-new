use leptos::prelude::*;

use crate::api::equipment::equipment_filter_options;
use crate::api::export::monthly_query;
use crate::api::monthly::{current_month, list_monthly_grid, month_calendar, MonthlyFilter};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::export_links::ExportLinks;
use crate::components::icons::{Icon, IconKind};
use crate::components::monthly_grid::{CalendarBoard, MonthlyGridTable};
use crate::components::page::PageHeader;
use crate::components::plan_filters::PlanFilters;
use crate::components::segmented::Segmented;
use crate::state::{AppState, YEARS};

static MODES: &[&str] = &["Bảng", "Lịch"];

/// (mã lọc, nhãn). Mã khớp `api::plan::STATUS_*`.
const STATUS_OPTIONS: &[(&str, &str)] = &[("pending", "Có kỳ chưa làm"), ("overdue", "Đã quá hạn")];

/// Lịch bảo trì tháng: chỉ xem, tự tính từ tần suất và Lịch sử bảo trì (xem `server/auto_plan.rs`).
#[component]
pub fn MonthlyPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    // Tháng: người dùng đã chọn, hoặc tháng hiện tại (giờ Việt Nam) do server cho biết
    let today = Resource::new(|| (), |_| current_month());
    let month_sel = RwSignal::new(None::<i32>);
    let shown_month = move || month_sel.get().or_else(|| today.get().and_then(|r| r.ok()));

    let filter = RwSignal::new(MonthlyFilter::default());
    let mode = RwSignal::new(0usize);
    let options = Resource::new(|| (), |_| equipment_filter_options());

    // Đổi năm hoặc tháng: về trang đầu
    Effect::new(move |previous: Option<(i32, i32)>| {
        let key = (state.year.get(), shown_month().unwrap_or(0));
        if let Some(prev) = previous {
            if prev != key && prev.1 != 0 {
                filter.update(|f| f.page = 1);
            }
        }
        key
    });

    // ---- Chuyển tháng (ranh giới theo danh sách năm của ứng dụng) ----
    let min_year = YEARS[0];
    let max_year = YEARS[YEARS.len() - 1];
    let go = move |delta: i32| {
        let Some(m) = shown_month() else { return };
        let total = state.year.get_untracked() * 12 + (m - 1) + delta;
        let (year, month) = (total.div_euclid(12), total.rem_euclid(12) + 1);
        if year < min_year || year > max_year {
            return;
        }
        state.year.set(year);
        month_sel.set(Some(month));
    };
    let at_start = move || {
        shown_month()
            .map(|m| state.year.get() == min_year && m == 1)
            .unwrap_or(true)
    };
    let at_end = move || {
        shown_month()
            .map(|m| state.year.get() == max_year && m == 12)
            .unwrap_or(true)
    };
    let month_label = move || match shown_month() {
        Some(m) => format!("Tháng {m}/{}", state.year.get()),
        None => "…".to_string(),
    };

    let draft = RwSignal::new(String::new());
    let groups = Signal::derive(move || {
        options.get().and_then(|r| r.ok()).map(|o| o.groups).unwrap_or_default()
    });

    view! {
        <PageHeader
            title="Lịch bảo trì tháng"
            description="Tự tính từ tần suất và ngày bảo trì gần nhất. Tuần bắt đầu từ thứ Hai (số tuần theo ISO 8601). Tuần vắt qua hai tháng hiện ở cả hai tháng, mỗi tháng chỉ tính các ngày thuộc tháng đó."
        >
            // Nhãn tháng và link Xuất phụ thuộc Resource (tháng hiện tại): bọc Suspense để hydrate khớp
            <Suspense fallback=|| view! { <div class="h-9 w-64"></div> }>
                <div class="inline-flex items-center gap-1 rounded-full border border-white/10 bg-slate-900/60 p-1">
                    <button
                        type="button"
                        aria-label="Tháng trước"
                        class="flex size-8 items-center justify-center rounded-full text-slate-300 transition enabled:hover:bg-white/10 enabled:hover:text-white disabled:opacity-30"
                        disabled=move || at_start()
                        on:click=move |_| go(-1)
                    >
                        <Icon kind=IconKind::ChevronRight class="size-4 rotate-180" />
                    </button>
                    <span class="min-w-28 px-2 text-center text-xs font-medium text-white">{move || month_label()}</span>
                    <button
                        type="button"
                        aria-label="Tháng sau"
                        class="flex size-8 items-center justify-center rounded-full text-slate-300 transition enabled:hover:bg-white/10 enabled:hover:text-white disabled:opacity-30"
                        disabled=move || at_end()
                        on:click=move |_| go(1)
                    >
                        <Icon kind=IconKind::ChevronRight class="size-4" />
                    </button>
                </div>
                <Segmented options=MODES selected=mode />
                <ExportLinks
                    dataset="monthly"
                    query=Signal::derive(move || {
                        monthly_query(state.year.get(), shown_month().unwrap_or(1), &filter.get())
                    })
                />
            </Suspense>
        </PageHeader>

        <PlanFilters
            draft=draft
            on_search=Callback::new(move |text: String| {
                filter.update(|f| {
                    f.search = text;
                    f.page = 1;
                })
            })
            groups=groups
            group=Signal::derive(move || filter.with(|f| f.group.clone()))
            on_group=Callback::new(move |v: String| {
                filter.update(|f| {
                    f.group = v;
                    f.page = 1;
                })
            })
            status_all_label="Tất cả thiết bị trong tháng"
            status_options=STATUS_OPTIONS
            status=Signal::derive(move || filter.with(|f| f.status.clone()))
            on_status=Callback::new(move |v: String| {
                filter.update(|f| {
                    f.status = v;
                    f.page = 1;
                })
            })
            on_clear=Callback::new(move |_| {
                draft.set(String::new());
                filter.set(MonthlyFilter::default());
            })
        />

        <div class="mt-4">
            <Suspense fallback=|| view! { <TableSkeleton /> }>
                {move || match shown_month() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(month) => {
                        let year = state.year.get();
                        if mode.get() == 0 {
                            view! { <TableView year=year month=month filter=filter /> }.into_any()
                        } else {
                            view! { <CalendarView year=year month=month filter=filter /> }.into_any()
                        }
                    }
                }}
            </Suspense>
        </div>
    }
}

/// Chế độ Bảng: chỉ dựng khi được chọn, nên chỉ chế độ đang xem mới gọi server.
#[component]
fn TableView(year: i32, month: i32, filter: RwSignal<MonthlyFilter>) -> impl IntoView {
    let grid = Resource::new(move || filter.get(), move |f| list_monthly_grid(year, month, f));

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                grid.get().map(|result| match result {
                    Ok(data) => view! { <MonthlyGridTable data=data filter=filter /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được lịch tháng." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}

/// Chế độ Lịch: chỉ phụ thuộc vào ô tìm kiếm và nhóm, không phụ thuộc phân trang.
#[component]
fn CalendarView(year: i32, month: i32, filter: RwSignal<MonthlyFilter>) -> impl IntoView {
    let calendar = Resource::new(
        move || filter.with(|f| (f.search.clone(), f.group.clone())),
        move |(search, group)| month_calendar(year, month, search, group),
    );

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                calendar.get().map(|result| match result {
                    Ok(data) => view! { <CalendarBoard data=data /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được lịch tháng." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>
    }
}
