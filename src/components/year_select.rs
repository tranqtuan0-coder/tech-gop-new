use leptos::prelude::*;

use crate::state::{AppState, YEARS};

/// Ô chọn năm của riêng từng trang (thay cho ô chọn năm cố định trên thanh trên).
/// Năm mặc định là năm hiện tại; đổi ở đây thì các trang cùng dùng năm đó.
#[component]
pub fn YearSelect() -> impl IntoView {
    let state = expect_context::<AppState>();
    let options = YEARS
        .iter()
        .map(|y| {
            let y = *y;
            view! {
                <option class="bg-slate-900" value=y.to_string() selected=move || state.year.get() == y>
                    {y.to_string()}
                </option>
            }
        })
        .collect_view();
    let on_change = move |ev: leptos::ev::Event| {
        if let Ok(y) = event_target_value(&ev).parse::<i32>() {
            state.year.set(y);
        }
    };
    view! {
        <label class="inline-flex items-center gap-2 text-xs text-slate-400">
            "Năm"
            <select
                class="h-9 rounded-full border border-white/10 bg-slate-900/60 px-3 text-xs font-medium text-slate-100"
                aria-label="Chọn năm"
                on:change=on_change
            >
                {options}
            </select>
        </label>
    }
}
