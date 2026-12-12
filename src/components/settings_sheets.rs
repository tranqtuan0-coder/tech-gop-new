//! Tab "Nguồn Google Sheet" trong Cài đặt (chỉ Admin). Dùng các hàm server trong `api::sheet_sources`.

use leptos::prelude::*;

use super::equipment_table::{ErrorNotice, TableSkeleton};
use super::modal::Modal;
use super::sheet_sync_modal::SheetSyncModal;
use super::toast::Toasts;
use crate::api::sheet_sources::{
    create_sheet_source, delete_sheet_source, list_sheet_sources, set_sheet_source_active, sheet_account_info,
    test_sheet_source, update_sheet_source, SheetCheckResult, SheetSourceInput, SheetSourceItem, KINDS,
};

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white placeholder:text-slate-500 focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
const CANCEL_CLASS: &str = "h-10 rounded-xl border border-white/10 px-4 text-sm text-slate-300 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const SUBMIT_CLASS: &str = "h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const DANGER_CLASS: &str = "h-10 rounded-xl bg-rose-300 px-5 text-sm font-semibold text-slate-950 transition hover:bg-rose-400 disabled:cursor-not-allowed disabled:opacity-60";
const SMALL_BTN_CLASS: &str = "h-9 rounded-lg border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const NETWORK_ERROR: &str = "Không kết nối được máy chủ. Vui lòng thử lại.";

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "equipment" => "Danh sách thiết bị",
        "maintenance_log" => "Lịch sử bảo trì",
        "repair_log" => "Sửa chữa",
        "banquet" => "Lịch Banquet",
        _ => "Khác",
    }
}

/// ID dài rút gọn cho dễ nhìn: `1AbCdE…xYz9`. ID chỉ gồm ký tự ASCII (đã kiểm tra ở server).
fn short_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    if chars.len() <= 14 {
        return id.to_string();
    }
    let head: String = chars[..6].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

#[component]
pub fn SheetSourcesPanel() -> impl IntoView {
    let refresh = RwSignal::new(0u32);
    let list = Resource::new(move || refresh.get(), |_| list_sheet_sources());
    let account = Resource::new(|| (), |_| sheet_account_info());
    // None = không mở; Some(None) = thêm mới; Some(Some(item)) = sửa
    let form_open = RwSignal::new(None::<Option<SheetSourceItem>>);
    let delete_target = RwSignal::new(None::<SheetSourceItem>);
    // Nguồn đang mở hộp thoại đồng bộ
    let sync_target = RwSignal::new(None::<SheetSourceItem>);
    let on_changed = Callback::new(move |_: ()| refresh.update(|n| *n += 1));

    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                account.get().map(|result| match result {
                    Ok(a) => view! { <AccountBox email=a.service_account_email /> }.into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không đọc được thông tin Service Account." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>

        <div class="mb-4 flex justify-end">
            <button type="button" class=SUBMIT_CLASS on:click=move |_| form_open.set(Some(None))>
                "+ Thêm nguồn"
            </button>
        </div>

        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || {
                list.get().map(|result| match result {
                    Ok(items) => view! {
                        <SourceGroups
                            items=items
                            form_open=form_open
                            delete_target=delete_target
                            sync_target=sync_target
                            on_changed=on_changed
                        />
                    }
                    .into_any(),
                    Err(e) => view! {
                        <ErrorNotice title="Không tải được danh sách nguồn." message=e.to_string() />
                    }
                    .into_any(),
                })
            }}
        </Transition>

        {move || {
            form_open.get().map(|target| view! {
                <SourceFormModal
                    item=target
                    on_close=Callback::new(move |_| form_open.set(None))
                    on_saved=Callback::new(move |_| {
                        form_open.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
        {move || {
            sync_target.get().map(|item| view! {
                <SheetSyncModal
                    source_id=item.id.clone()
                    kind=item.kind.clone()
                    label=item.label.clone()
                    on_close=Callback::new(move |_| sync_target.set(None))
                    on_done=on_changed
                />
            })
        }}
        {move || {
            delete_target.get().map(|item| view! {
                <DeleteSourceModal
                    item=item
                    on_close=Callback::new(move |_| delete_target.set(None))
                    on_done=Callback::new(move |_| {
                        delete_target.set(None);
                        on_changed.run(());
                    })
                />
            })
        }}
    }
}

/// Khung hiện email Service Account để người dùng chia sẻ Google Sheet cho email này.
#[component]
fn AccountBox(email: Option<String>) -> impl IntoView {
    match email {
        Some(email) => view! {
            <div class="mb-4 rounded-2xl border border-white/10 bg-slate-900/60 p-4">
                <p class="text-xs text-slate-400">
                    "Muốn ứng dụng đọc được một file Google Sheet, hãy mở file đó, bấm Chia sẻ và thêm email này với quyền Người xem:"
                </p>
                <p class="mt-2 select-all break-all font-mono text-sm text-cyan-300">{email}</p>
                <p class="mt-2 text-xs text-slate-500">
                    "Ứng dụng chỉ đọc, không ghi ngược vào sheet. Khi thêm nguồn, dán ID hoặc nguyên đường link của file đều được."
                </p>
            </div>
        }
        .into_any(),
        None => view! {
            <div class="mb-4 rounded-2xl border border-amber-400/30 bg-amber-400/10 p-4 text-sm text-amber-200" role="alert">
                "Chưa đọc được khóa Service Account (biến GOOGLE_SA_KEY_JSON hoặc GOOGLE_SA_KEY_FILE). Phải cấu hình khóa thì mới kiểm tra kết nối được."
            </div>
        }
        .into_any(),
    }
}

#[component]
fn SourceGroups(
    items: Vec<SheetSourceItem>,
    form_open: RwSignal<Option<Option<SheetSourceItem>>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let on_sync = Callback::new(move |i: SheetSourceItem| sync_target.set(Some(i)));
    let on_edit = Callback::new(move |i: SheetSourceItem| form_open.set(Some(Some(i))));
    let on_delete = Callback::new(move |i: SheetSourceItem| delete_target.set(Some(i)));

    let groups = KINDS
        .iter()
        .map(|kind| {
            let in_group: Vec<SheetSourceItem> = items.iter().filter(|i| i.kind == *kind).cloned().collect();
            let body = if in_group.is_empty() {
                view! { <p class="rounded-2xl border border-dashed border-white/10 p-4 text-sm text-slate-500">"Chưa có nguồn nào."</p> }
                    .into_any()
            } else {
                let cards = in_group
                    .into_iter()
                    .map(|item| {
                        view! { <SourceCard item=item on_edit=on_edit on_delete=on_delete on_sync=on_sync on_changed=on_changed /> }
                    })
                    .collect_view();
                view! { <div class="space-y-3">{cards}</div> }.into_any()
            };
            view! {
                <section class="mb-6">
                    <h3 class="mb-2 text-sm font-semibold text-white">{kind_label(kind)}</h3>
                    {body}
                </section>
            }
        })
        .collect_view();

    view! { {groups} }
}

#[component]
fn SourceCard(
    item: SheetSourceItem,
    on_edit: Callback<SheetSourceItem>,
    on_delete: Callback<SheetSourceItem>,
    on_sync: Callback<SheetSourceItem>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let id_for_test = item.id.clone();
    let id_for_toggle = item.id.clone();
    let is_active = item.is_active;

    let test = Action::new(move |_: &()| {
        let id = id_for_test.clone();
        async move { test_sheet_source(Some(id), None).await }
    });
    let toggle = Action::new(move |_: &()| {
        let id = id_for_toggle.clone();
        async move { set_sheet_source_active(id, !is_active).await }
    });
    let busy = Signal::derive(move || test.pending().get() || toggle.pending().get());

    // Kết quả vừa kiểm tra (kèm bảng xem trước) giữ tại thẻ; không làm mới danh sách để khỏi mất bảng này
    let live = RwSignal::new(None::<SheetCheckResult>);
    Effect::new(move |_| match test.value().get() {
        Some(Ok(r)) => live.set(Some(r)),
        Some(Err(_)) => live.set(Some(SheetCheckResult::failure(NETWORK_ERROR))),
        None => {}
    });
    Effect::new(move |_| match toggle.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_changed.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message.clone()),
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });

    let stored = item.last_check_ok.map(|ok| {
        let when = if item.last_check_at.is_empty() { String::new() } else { format!(" · {}", item.last_check_at) };
        (ok, format!("{}{when}", item.last_check_message))
    });

    let item_edit = item.clone();
    let item_delete = item.clone();
    let item_sync = item.clone();
    let badge = if is_active {
        view! { <span class="rounded-full bg-emerald-400/15 px-2.5 py-1 text-xs font-medium text-emerald-300">"Đang bật"</span> }.into_any()
    } else {
        view! { <span class="rounded-full bg-slate-400/15 px-2.5 py-1 text-xs font-medium text-slate-300">"Đã tắt"</span> }.into_any()
    };

    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <div class="flex flex-wrap items-start justify-between gap-2">
                <div class="min-w-0">
                    <p class="truncate text-sm font-semibold text-white">{item.label.clone()}</p>
                    <p class="mt-1 text-xs text-slate-400">
                        "ID " <span class="font-mono">{short_id(&item.sheet_id)}</span>
                        " · vùng đọc " <span class="font-mono">{item.sheet_range.clone()}</span>
                        " · hàng tiêu đề " {item.header_row}
                    </p>
                </div>
                {badge}
            </div>
            <div class="mt-4 flex flex-wrap gap-2">
                <button
                    type="button"
                    class=SUBMIT_CLASS
                    disabled=move || busy.get()
                    on:click=move |_| { live.set(None); test.dispatch(()); }
                >
                    {move || if test.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra kết nối" }}
                </button>
                <button
                    type="button"
                    class=SMALL_BTN_CLASS
                    disabled=move || busy.get() || !is_active
                    title=if is_active { "Đọc sheet, xem trước rồi lưu vào ứng dụng" } else { "Bật nguồn trước khi đồng bộ" }
                    on:click=move |_| on_sync.run(item_sync.clone())
                >
                    "Đồng bộ"
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| on_edit.run(item_edit.clone())>
                    "Sửa"
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| { toggle.dispatch(()); }>
                    {if is_active { "Tắt" } else { "Bật" }}
                </button>
                <button type="button" class=SMALL_BTN_CLASS disabled=move || busy.get() on:click=move |_| on_delete.run(item_delete.clone())>
                    "Xóa"
                </button>
            </div>
            {move || match live.get() {
                Some(r) => view! { <CheckResultView result=r /> }.into_any(),
                None => match stored.clone() {
                    Some((ok, text)) => {
                        let class = if ok { "text-emerald-300" } else { "text-rose-300" };
                        view! { <p class=format!("mt-3 text-xs {class}")>{"Lần kiểm tra trước: "}{text}</p> }.into_any()
                    }
                    None => view! { <p class="mt-3 text-xs text-slate-500">"Chưa kiểm tra lần nào."</p> }.into_any(),
                },
            }}
        </div>
    }
}

/// Kết quả kiểm tra: thông báo, và nếu thành công thì tiêu đề cột kèm vài dòng mẫu.
#[component]
fn CheckResultView(result: SheetCheckResult) -> impl IntoView {
    let box_class = if result.ok {
        "mt-3 rounded-xl border border-emerald-400/30 bg-emerald-400/10 px-3.5 py-2.5 text-sm text-emerald-200"
    } else {
        "mt-3 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200"
    };
    let preview = (result.ok && (!result.headers.is_empty() || !result.sample.is_empty())).then(|| {
        let chips = result
            .headers
            .iter()
            .take(40)
            .map(|(letter, text)| {
                let text = if text.is_empty() { "(trống)".to_string() } else { text.clone() };
                view! {
                    <span class="rounded-md bg-white/5 px-2 py-1 text-xs text-slate-200">
                        <b class="mr-1 text-cyan-300">{letter.clone()}</b>{text}
                    </span>
                }
            })
            .collect_view();
        let rows = result
            .sample
            .iter()
            .map(|row| {
                let cells = row
                    .iter()
                    .map(|c| view! { <td class="whitespace-nowrap px-2 py-1.5 text-slate-300">{c.clone()}</td> })
                    .collect_view();
                view! { <tr class="border-t border-white/5">{cells}</tr> }
            })
            .collect_view();
        view! {
            <div class="mt-3">
                <p class="mb-1.5 text-xs text-slate-400">"Các cột ứng dụng đọc được (cột: tiêu đề):"</p>
                <div class="flex flex-wrap gap-1.5">{chips}</div>
                <p class="mb-1.5 mt-3 text-xs text-slate-400">"Dòng mẫu:"</p>
                <div class="overflow-x-auto rounded-xl border border-white/10">
                    <table class="min-w-full text-left text-xs"><tbody>{rows}</tbody></table>
                </div>
            </div>
        }
    });
    view! {
        <div>
            <p class=box_class role="status">{result.message.clone()}</p>
            {preview}
        </div>
    }
}

#[component]
fn SourceFormModal(
    item: Option<SheetSourceItem>,
    on_close: Callback<()>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let editing_id = item.as_ref().map(|i| i.id.clone());
    let is_edit = editing_id.is_some();
    let kind = RwSignal::new(item.as_ref().map(|i| i.kind.clone()).unwrap_or_else(|| "equipment".to_string()));
    let label = RwSignal::new(item.as_ref().map(|i| i.label.clone()).unwrap_or_default());
    let sheet_input = RwSignal::new(item.as_ref().map(|i| i.sheet_id.clone()).unwrap_or_default());
    let range = RwSignal::new(item.as_ref().map(|i| i.sheet_range.clone()).unwrap_or_else(|| "A:Z".to_string()));
    let header_row = RwSignal::new(item.as_ref().map(|i| i.header_row.to_string()).unwrap_or_else(|| "1".to_string()));
    let error = RwSignal::new(None::<String>);
    let check_result = RwSignal::new(None::<SheetCheckResult>);

    let build = move || -> Result<SheetSourceInput, String> {
        let h = header_row
            .get_untracked()
            .trim()
            .parse::<i32>()
            .map_err(|_| "Hàng tiêu đề phải là số từ 0 đến 50 (0 = không có tiêu đề)".to_string())?;
        Ok(SheetSourceInput {
            kind: kind.get_untracked(),
            label: label.get_untracked(),
            sheet_input: sheet_input.get_untracked(),
            sheet_range: range.get_untracked(),
            header_row: h,
        })
    };

    let save = Action::new(move |input: &SheetSourceInput| {
        let input = input.clone();
        let id = editing_id.clone();
        async move {
            match id {
                Some(id) => update_sheet_source(id, input).await,
                None => create_sheet_source(input).await,
            }
        }
    });
    let test = Action::new(move |input: &SheetSourceInput| {
        let input = input.clone();
        async move { test_sheet_source(None, Some(input)).await }
    });
    let busy = Signal::derive(move || save.pending().get() || test.pending().get());

    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    Effect::new(move |_| match test.value().get() {
        Some(Ok(r)) => check_result.set(Some(r)),
        Some(Err(_)) => check_result.set(Some(SheetCheckResult::failure(NETWORK_ERROR))),
        None => {}
    });

    let on_test = move |_| match build() {
        Ok(input) => {
            error.set(None);
            check_result.set(None);
            test.dispatch(input);
        }
        Err(m) => error.set(Some(m)),
    };
    let on_save = move |_| match build() {
        Ok(input) => {
            error.set(None);
            save.dispatch(input);
        }
        Err(m) => error.set(Some(m)),
    };

    let kind_options = KINDS
        .iter()
        .map(|k| {
            let k = *k;
            view! { <option value=k selected=move || kind.get() == k>{kind_label(k)}</option> }
        })
        .collect_view();

    view! {
        <Modal title=if is_edit { "Sửa nguồn Google Sheet" } else { "Thêm nguồn Google Sheet" } on_close=on_close>
            <div class="space-y-4">
                <label class="block">
                    <span class=LABEL_CLASS>"Loại dữ liệu"</span>
                    <select
                        class=INPUT_CLASS
                        on:change=move |ev| kind.set(event_target_value(&ev))
                    >
                        {kind_options}
                    </select>
                </label>
                {move || (kind.get() == "banquet").then(|| view! {
                    <p class="rounded-xl border border-white/10 bg-white/5 px-3.5 py-2.5 text-xs text-slate-300">
                        "Lịch Banquet đọc theo vị trí cột, không theo tên tiêu đề: C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh. "
                        "Dòng không có ngày hợp lệ (ví dụ dòng tiêu đề) được bỏ qua. Mỗi lần đồng bộ thay toàn bộ lịch Banquet bằng nội dung sheet."
                    </p>
                })}
                <label class="block">
                    <span class=LABEL_CLASS>"Nhãn (tên gọi, không trùng nhau)"</span>
                    <input
                        type="text"
                        class=INPUT_CLASS
                        maxlength="60"
                        placeholder="Ví dụ: Danh sách thiết bị 2026"
                        prop:value=move || label.get()
                        on:input=move |ev| label.set(event_target_value(&ev))
                    />
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"ID hoặc đường link Google Sheet"</span>
                    <input
                        type="text"
                        class=INPUT_CLASS
                        autocomplete="off"
                        spellcheck="false"
                        placeholder="Dán ID hoặc link https://docs.google.com/spreadsheets/d/…"
                        prop:value=move || sheet_input.get()
                        on:input=move |ev| sheet_input.set(event_target_value(&ev))
                    />
                </label>
                <div class="grid gap-4 sm:grid-cols-[2fr_1fr]">
                    <label class="block">
                        <span class=LABEL_CLASS>"Tên tab / vùng đọc"</span>
                        <input
                            type="text"
                            class=INPUT_CLASS
                            autocomplete="off"
                            placeholder="A:Z hoặc Sheet1!A:Z"
                            prop:value=move || range.get()
                            on:input=move |ev| range.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="block">
                        <span class=LABEL_CLASS>"Hàng tiêu đề"</span>
                        <input
                            type="text"
                            inputmode="numeric"
                            class=INPUT_CLASS
                            prop:value=move || header_row.get()
                            on:input=move |ev| header_row.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <p class="text-xs text-slate-500">
                    "Chỉ ghi tên tab (ví dụ Sheet1) hoặc A:Z là ứng dụng đọc tab đầu tiên. Hàng tiêu đề 0 nghĩa là sheet không có hàng tiêu đề."
                </p>
                {move || check_result.get().map(|r| view! { <CheckResultView result=r /> })}
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            </div>
            <div class="mt-6 flex flex-wrap justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button type="button" class=CANCEL_CLASS disabled=move || busy.get() on:click=on_test>
                    {move || if test.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra kết nối" }}
                </button>
                <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() on:click=on_save>
                    {move || if save.pending().get() { "Đang lưu..." } else { "Lưu" }}
                </button>
            </div>
        </Modal>
    }
}

#[component]
fn DeleteSourceModal(item: SheetSourceItem, on_close: Callback<()>, on_done: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let error = RwSignal::new(None::<String>);
    let id = item.id.clone();
    let action = Action::new(move |_: &()| {
        let id = id.clone();
        async move { delete_sheet_source(id).await }
    });
    let pending = action.pending();

    Effect::new(move |_| match action.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            on_done.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });

    view! {
        <Modal title="Xóa nguồn Google Sheet?" on_close=on_close>
            <p class="text-sm leading-relaxed text-slate-300">
                "Chỉ xóa khai báo nguồn này trong ứng dụng. File Google Sheet và dữ liệu đã có trong ứng dụng không bị ảnh hưởng. Nếu chỉ muốn tạm dừng, hãy dùng nút Tắt."
            </p>
            <p class="mt-2 text-sm text-slate-400">
                {item.label.clone()} " · " {kind_label(&item.kind)}
            </p>
            <p class=format!("mt-4 {ERROR_CLASS}") class:hidden=move || error.get().is_none() role="alert">
                {move || error.get()}
            </p>
            <div class="mt-6 flex justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button
                    type="button"
                    class=DANGER_CLASS
                    disabled=move || pending.get()
                    on:click=move |_| { action.dispatch(()); }
                >
                    {move || if pending.get() { "Đang xóa..." } else { "Xóa nguồn" }}
                </button>
            </div>
        </Modal>
    }
}
