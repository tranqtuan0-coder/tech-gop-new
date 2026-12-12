use leptos::prelude::*;

use crate::api::equipment::equipment_filter_options;
use crate::api::export::history_query;
use crate::api::history::{
    history_device_options, list_history, origin_label, HistoryFilter, HistoryItem, HistoryRows, ORIGINS,
};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::export_links::ExportLinks;
use crate::components::form::FilterSelect;
use crate::components::history_forms::{AddHistoryModal, DeleteHistoryModal};
use crate::components::history_table::HistoryTable;
use crate::components::icons::{Icon, IconKind};
use crate::components::page::PageHeader;
use crate::components::year_select::YearSelect;
use crate::state::{feature_visible, AppState, FeaturesContext, UserContext};

const SELECT_CLASS: &str = "h-10 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3 text-sm text-slate-100 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30";

fn fmt(n: i64) -> String {
    crate::components::format::fmt_int(n)
}

/// Dòng tóm tắt phía trên bảng.
#[component]
fn Summary(data: HistoryRows) -> impl IntoView {
    let s = data.stats;
    view! {
        <p class="mb-2 mt-4 text-sm text-slate-300">
            {format!("Năm {}: ", data.year)}<b>{fmt(s.entries)}</b>" lần bảo trì · "<b>{fmt(s.devices)}</b>" thiết bị · "
            {origin_label("sheet")}" "<b class="text-cyan-300">{fmt(s.sheet)}</b>" · "
            {origin_label("file")}" "<b class="text-violet-300">{fmt(s.file)}</b>" · "
            {origin_label("manual")}" "<b class="text-emerald-300">{fmt(s.manual)}</b>
            {(s.unknown_devices > 0).then(|| view! {
                " · "<b class="text-amber-300">{fmt(s.unknown_devices)}</b>" ID chưa có trong danh sách thiết bị"
            })}
        </p>
    }
}

/// Lịch sử bảo trì: danh sách các lần đã làm. Kế hoạch năm/tháng tự tính từ dữ liệu này.
#[component]
pub fn HistoryPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let user = expect_context::<UserContext>();

    // Chỉ để ẩn/hiện nút; server vẫn kiểm tra quyền thật ở mỗi thao tác ghi
    let features = expect_context::<FeaturesContext>();
    // Nút Thêm/Xóa chỉ hiện khi tính năng "Thêm, xóa lịch sử bảo trì" đang bật cho tài khoản này
    let can_edit = move || {
        user.0.get().and_then(|r| r.ok()).flatten().map(|u| u.can_edit()).unwrap_or(false)
            && feature_visible(features, Some("maintenance.history_edit"))
    };

    let filter = RwSignal::new(HistoryFilter::default());
    let refresh = RwSignal::new(0u32);
    let rows = Resource::new(
        move || (state.year.get(), filter.get(), refresh.get()),
        |(year, f, _)| list_history(year, f),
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

    let adding = RwSignal::new(false);
    let deleting = RwSignal::new(None::<HistoryItem>);
    let devices = Resource::new(
        move || adding.get(),
        |open| async move {
            if open {
                history_device_options().await
            } else {
                Ok(Vec::new())
            }
        },
    );

    // ---- Tìm kiếm và lọc ----
    let draft = RwSignal::new(String::new());
    let on_search = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = draft.get();
        filter.update(|f| {
            f.search = text;
            f.page = 1;
        });
    };
    let groups = Signal::derive(move || options.get().and_then(|r| r.ok()).map(|o| o.groups).unwrap_or_default());
    let month_options = (0..=12)
        .map(|m| {
            let label = if m == 0 { "Cả năm".to_string() } else { format!("Tháng {m}") };
            view! {
                <option class="bg-slate-900" value=m.to_string() selected=move || filter.with(|f| f.month == m)>
                    {label}
                </option>
            }
        })
        .collect_view();
    let on_month_change = move |ev: leptos::ev::Event| {
        if let Ok(m) = event_target_value(&ev).parse::<i32>() {
            filter.update(|f| {
                f.month = m;
                f.page = 1;
            });
        }
    };
    let origin_options = std::iter::once(("", "Tất cả nguồn"))
        .chain(ORIGINS.iter().map(|o| (*o, origin_label(o))))
        .map(|(code, label)| {
            view! {
                <option class="bg-slate-900" value=code selected=move || filter.with(|f| f.origin == code)>
                    {label}
                </option>
            }
        })
        .collect_view();
    let on_origin_change = move |ev: leptos::ev::Event| {
        let v = event_target_value(&ev);
        filter.update(|f| {
            f.origin = v;
            f.page = 1;
        });
    };

    view! {
        <PageHeader
            title="Lịch sử bảo trì"
            description="Các lần bảo trì đã thực hiện, lấy từ Google Sheet, file nhập hoặc nhập tay. Kế hoạch năm, Lịch tháng và Tổng quan tự tính từ dữ liệu này."
        >
            <YearSelect />
            <ExportLinks dataset="history" query=Signal::derive(move || history_query(state.year.get(), &filter.get())) />
            <Suspense fallback=|| ()>
                {move || can_edit().then(|| view! {
                    <button
                        type="button"
                        class="inline-flex h-9 items-center gap-1.5 rounded-full bg-cyan-400 px-4 text-xs font-semibold text-slate-950 transition hover:bg-cyan-300"
                        on:click=move |_| adding.set(true)
                    >
                        <Icon kind=IconKind::Plus class="size-3.5" />
                        "Thêm lần bảo trì"
                    </button>
                })}
            </Suspense>
        </PageHeader>

        <div class="space-y-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
            <form class="flex gap-2" on:submit=on_search>
                <div class="relative flex-1">
                    <span class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-slate-400">
                        <Icon kind=IconKind::Search class="size-4" />
                    </span>
                    <input
                        type="search"
                        placeholder="Tìm theo ID, tên thiết bị, nội dung hoặc người thực hiện..."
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
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-4">
                <FilterSelect
                    label="Nhóm thiết bị"
                    all_label="Tất cả nhóm"
                    value=Signal::derive(move || filter.with(|f| f.group.clone()))
                    options=groups
                    on_change=Callback::new(move |v: String| {
                        filter.update(|f| {
                            f.group = v;
                            f.page = 1;
                        })
                    })
                />
                <label class="block">
                    <span class="mb-1 block text-[11px] font-medium uppercase tracking-wide text-slate-400">"Tháng"</span>
                    <select class=SELECT_CLASS on:change=on_month_change>{month_options}</select>
                </label>
                <label class="block">
                    <span class="mb-1 block text-[11px] font-medium uppercase tracking-wide text-slate-400">"Nguồn dữ liệu"</span>
                    <select class=SELECT_CLASS on:change=on_origin_change>{origin_options}</select>
                </label>
                <div class="flex items-end">
                    <button
                        type="button"
                        class="h-10 w-full rounded-xl border border-white/10 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white"
                        on:click=move |_| {
                            draft.set(String::new());
                            filter.set(HistoryFilter::default());
                        }
                    >
                        "Xóa bộ lọc"
                    </button>
                </div>
            </div>
        </div>

        <Transition fallback=|| view! { <div class="mt-4"><TableSkeleton /></div> }>
            {move || {
                rows.get().map(|result| match result {
                    Ok(data) => {
                        let summary = data.clone();
                        let on_delete = Callback::new(move |item: HistoryItem| deleting.set(Some(item)));
                        view! {
                            <Summary data=summary />
                            <HistoryTable data=data filter=filter can_edit=can_edit() on_delete=on_delete />
                        }
                        .into_any()
                    }
                    Err(e) => view! {
                        <div class="mt-4">
                            <ErrorNotice title="Không tải được Lịch sử bảo trì." message=e.to_string() />
                        </div>
                    }
                    .into_any(),
                })
            }}
        </Transition>

        // Resource đọc khi mở hộp thoại: để trong Suspense (quy tắc hydrate)
        <Suspense fallback=|| ()>
            {move || {
                adding.get().then(|| {
                    let list = devices.get().and_then(|r| r.ok()).unwrap_or_default();
                    let today = rows.get_untracked().and_then(|r| r.ok()).map(|d| d.today).unwrap_or_default();
                    view! {
                        <AddHistoryModal
                            devices=list
                            today=today
                            on_close=Callback::new(move |_| adding.set(false))
                            on_saved=Callback::new(move |_| {
                                adding.set(false);
                                refresh.update(|n| *n += 1);
                            })
                        />
                    }
                })
            }}
        </Suspense>
        <Suspense fallback=|| ()>
            {move || {
                deleting.get().map(|item| view! {
                    <DeleteHistoryModal
                        item=item
                        on_close=Callback::new(move |_| deleting.set(None))
                        on_deleted=Callback::new(move |_| {
                            deleting.set(None);
                            refresh.update(|n| *n += 1);
                        })
                    />
                })
            }}
        </Suspense>
    }
}
