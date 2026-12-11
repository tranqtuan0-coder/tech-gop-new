use leptos::prelude::*;

#[component]
pub fn Segmented(options: &'static [&'static str], selected: RwSignal<usize>) -> impl IntoView {
    let items = options
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let label = *label;
            view! {
                <button
                    type="button"
                    class=move || {
                        if selected.get() == i {
                            "shrink-0 whitespace-nowrap rounded-full bg-white px-4 py-1.5 text-xs font-medium text-slate-900 transition"
                        } else {
                            "shrink-0 whitespace-nowrap rounded-full px-4 py-1.5 text-xs font-medium text-slate-400 transition hover:text-white"
                        }
                    }
                    on:click=move |_| selected.set(i)
                >
                    {label}
                </button>
            }
        })
        .collect_view();

    view! {
        // `max-w-full` + `overflow-x-auto`: quá bề ngang màn hình thì kéo ngang bằng cảm ứng được (không bị cắt)
        <div class="inline-flex max-w-full touch-pan-x items-center gap-1 overflow-x-auto overscroll-x-contain rounded-full border border-white/10 bg-slate-900/60 p-1 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
            {items}
        </div>
    }
}