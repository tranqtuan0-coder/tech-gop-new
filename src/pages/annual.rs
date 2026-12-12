use leptos::prelude::*;

use crate::api::annual::{list_annual_plan, AnnualFilter};
use crate::api::equipment::equipment_filter_options;
use crate::api::export::annual_query;
use crate::components::annual_grid::AnnualGrid;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::export_links::ExportLinks;
use crate::components::page::PageHeader;
use crate::components::plan_filters::PlanFilters;
use crate::components::year_select::YearSelect;
use crate::state::AppState;

/// (mã lọc, nhãn). Mã khớp `api::plan::STATUS_*`.
const STATUS_OPTIONS: &[(&str, &str)] = &[
    ("pending", "Có kỳ chưa làm"),
    ("overdue", "Đã quá hạn"),
    ("no_history", "Chưa có lịch sử bảo trì"),
];

/// Kế hoạch bảo trì năm: chỉ xem, tự tính từ tần suất và Lịch sử bảo trì (xem `server/auto_plan.rs`).
#[component]
pub fn AnnualPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    let filter = RwSignal::new(AnnualFilter::default());
    let rows = Resource::new(
        move || (state.year.get(), filter.get()),
        |(year, f)| list_annual_plan(year, f),
    );
    let options = Resource::new(|| (), |_| equipment_filter_options());

    // Đổi năm: về trang đầu
    Effect::new(move |previous: Option<i32>| {
        let year = state.year.get();
        if previous.is_some_and(|p| p != year) {
            filter.update(|f| f.page = 1);
        }
        year
    });

    let draft = RwSignal::new(String::new());
    let groups = Signal::derive(move || {
        options.get().and_then(|r| r.ok()).map(|o| o.groups).unwrap_or_default()
    });

    view! {
        <PageHeader
            title="Kế hoạch bảo trì năm"
            description="Tự tính từ tần suất của thiết bị và ngày bảo trì gần nhất trong Lịch sử bảo trì. Không cần nhập tay."
        >
            <YearSelect />
            <ExportLinks dataset="annual" query=Signal::derive(move || annual_query(state.year.get(), &filter.get())) />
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
            status_all_label="Tất cả thiết bị có tần suất"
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
                filter.set(AnnualFilter::default());
            })
        />

        <div class="mt-4">
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || {
                    rows.get().map(|result| match result {
                        Ok(data) => view! { <AnnualGrid data=data filter=filter /> }.into_any(),
                        Err(e) => view! {
                            <ErrorNotice title="Không tải được kế hoạch năm." message=e.to_string() />
                        }
                        .into_any(),
                    })
                }}
            </Transition>
        </div>
    }
}
