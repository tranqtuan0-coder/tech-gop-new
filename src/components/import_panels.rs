use leptos::prelude::*;

use super::format::fmt_int;
use crate::api::import::{kind_label, ImportLogItem, ImportPreview};

/// Ô số liệu nhỏ.
#[component]
fn Tile(
    label: &'static str,
    #[prop(into)] value: String,
    #[prop(default = "text-white")] tone: &'static str,
) -> impl IntoView {
    view! {
        <div class="rounded-xl bg-white/5 p-3">
            <p class=format!("text-lg font-semibold {tone}")>{value}</p>
            <p class="text-[11px] text-slate-400">{label}</p>
        </div>
    }
}

/// Câu tóm tắt những gì sẽ được ghi, dùng trong hộp thoại xác nhận.
pub fn summary_text(p: &ImportPreview) -> String {
    let errors = if p.errors > 0 {
        format!(" {} dòng lỗi sẽ bị bỏ qua.", fmt_int(p.errors as i64))
    } else {
        String::new()
    };
    format!(
        "Lịch sử bảo trì: thêm {} dòng mới; {} dòng đã có (giống hệt) sẽ được giữ nguyên, không bị ghi đè.{errors} \
         Kế hoạch năm, Lịch tháng và Tổng quan sẽ tự cập nhật theo dữ liệu mới.",
        fmt_int(p.new_rows as i64),
        fmt_int(p.existing_rows as i64),
    )
}

fn severity_badge(severity: &str) -> (&'static str, &'static str) {
    match severity {
        "ERROR" => (
            "shrink-0 rounded-full bg-rose-400/15 px-2 py-0.5 text-[11px] font-medium text-rose-300",
            "Lỗi",
        ),
        "WARNING" => (
            "shrink-0 rounded-full bg-amber-400/15 px-2 py-0.5 text-[11px] font-medium text-amber-300",
            "Cảnh báo",
        ),
        _ => (
            "shrink-0 rounded-full bg-slate-400/15 px-2 py-0.5 text-[11px] font-medium text-slate-300",
            "Ghi chú",
        ),
    }
}

/// Kết quả xem trước: số liệu, báo cáo lỗi theo dòng, và nút nhập.
#[component]
pub fn PreviewPanel(preview: ImportPreview, on_commit: Callback<()>) -> impl IntoView {
    let ImportPreview {
        file_name,
        total_rows,
        blank_rows,
        new_rows,
        existing_rows,
        errors,
        warnings,
        issues,
        issues_truncated,
        blocked,
    } = preview;

    let can_commit = blocked.is_none() && new_rows > 0;
    let nothing_new = blocked.is_none() && new_rows == 0;
    let error_tone = if errors > 0 { "text-rose-300" } else { "text-white" };

    let banner = blocked.map(|message| {
        view! {
            <div class="rounded-xl border border-rose-400/30 bg-rose-400/10 px-4 py-3" role="alert">
                <p class="text-sm font-medium text-rose-200">"Chưa thể nhập file này"</p>
                <p class="mt-1 text-sm text-rose-200/90">{message}</p>
            </div>
        }
    });

    let outcome = (banner_is_none(&banner)).then(|| {
        view! {
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                <Tile label="Dòng trong file" value=fmt_int(total_rows as i64) />
                <Tile label="Sẽ thêm mới" value=fmt_int(new_rows as i64) tone="text-emerald-300" />
                <Tile label="Đã có, bỏ qua" value=fmt_int(existing_rows as i64) />
                <Tile label="Lỗi, không nhập" value=errors.to_string() tone=error_tone />
            </div>
        }
    });

    let issue_section = (!issues.is_empty()).then(|| {
        let rows = issues
            .into_iter()
            .map(|i| {
                let (badge_class, label) = severity_badge(&i.severity);
                let place = if i.line == 0 { "Cả file".to_string() } else { format!("Dòng {}", i.line) };
                view! {
                    <li class="flex items-start gap-3 py-2 text-xs">
                        <span class="w-16 shrink-0 text-slate-500">{place}</span>
                        <span class=badge_class>{label}</span>
                        <span class="text-slate-300">{i.message}</span>
                    </li>
                }
            })
            .collect_view();
        view! {
            <div>
                <p class="mb-1.5 text-sm font-medium text-white">
                    {format!("Báo cáo theo dòng · {errors} lỗi · {warnings} cảnh báo")}
                </p>
                <ul class="max-h-72 divide-y divide-white/5 overflow-y-auto rounded-xl border border-white/10 bg-white/[0.02] px-3">
                    {rows}
                </ul>
                {issues_truncated.then(|| view! {
                    <p class="mt-1 text-xs text-slate-500">"Chỉ hiển thị 200 mục đầu tiên."</p>
                })}
            </div>
        }
    });

    let commit_label = format!("Nhập {} dòng", fmt_int(new_rows as i64));
    view! {
        <div class="space-y-4 rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <p class="text-sm font-semibold text-white">"Xem trước"</p>
                    <p class="text-xs text-slate-400">{file_name}</p>
                </div>
                <span class="rounded-full bg-cyan-400/15 px-3 py-1 text-xs font-medium text-cyan-300">
                    "Chưa ghi gì vào hệ thống"
                </span>
            </div>
            {banner}
            {outcome}
            {(blank_rows > 0).then(|| view! {
                <p class="text-xs text-slate-500">{format!("Đã bỏ qua {blank_rows} dòng trống.")}</p>
            })}
            {nothing_new.then(|| view! {
                <p class="text-sm text-slate-300">"File không có dòng mới nào: tất cả đã có trong Lịch sử bảo trì."</p>
            })}
            {issue_section}
            <p class="text-xs text-slate-400">
                "Dòng trùng (cùng ID, ngày, hình thức, nội dung) với dữ liệu đã có, kể cả từ Google Sheet, sẽ bị bỏ qua, nên nhập lại cùng một file hoặc nhập sau khi đã đồng bộ không bị nhân đôi."
            </p>
            <div class="flex justify-end border-t border-white/10 pt-4">
                <button
                    type="button"
                    class="h-10 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-50"
                    disabled=!can_commit
                    on:click=move |_| on_commit.run(())
                >
                    {commit_label}
                </button>
            </div>
        </div>
    }
}

fn banner_is_none<T>(banner: &Option<T>) -> bool {
    banner.is_none()
}

/// Bảng các lần nhập gần đây.
#[component]
pub fn RecentImportsTable(items: Vec<ImportLogItem>) -> impl IntoView {
    if items.is_empty() {
        return view! { <p class="py-8 text-center text-sm text-slate-500">"Chưa có lần nhập nào."</p> }.into_any();
    }
    let rows = items
        .into_iter()
        .map(|i| {
            let year = i.year.map(|y| y.to_string()).unwrap_or_else(|| "—".to_string());
            let who = i.who.unwrap_or_else(|| "Dòng lệnh".to_string());
            let status = if i.status == "COMMITTED" { "Đã nhập" } else { "Lỗi" };
            view! {
                <tr class="border-t border-white/5">
                    <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{i.when}</td>
                    <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-200">{kind_label(&i.kind)}</td>
                    <td class="max-w-[14rem] px-3 py-2"><span class="block truncate text-xs text-slate-400">{i.file_name}</span></td>
                    <td class="px-3 py-2 text-xs text-slate-300">{year}</td>
                    <td class="px-3 py-2 text-right text-xs text-slate-300">{i.total_rows}</td>
                    <td class="px-3 py-2 text-right text-xs text-emerald-300">{i.inserted_rows}</td>
                    <td class="px-3 py-2 text-right text-xs text-slate-400">{i.skipped_rows}</td>
                    <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{who}</td>
                    <td class="whitespace-nowrap px-3 py-2 text-xs text-slate-300">{status}</td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <div class="overflow-x-auto">
            <table class="w-full min-w-[48rem] text-sm">
                <thead class="text-[11px] uppercase tracking-wide text-slate-500">
                    <tr>
                        <th class="px-3 py-2 text-left font-medium">"Thời gian"</th>
                        <th class="px-3 py-2 text-left font-medium">"Loại"</th>
                        <th class="px-3 py-2 text-left font-medium">"File"</th>
                        <th class="px-3 py-2 text-left font-medium">"Năm"</th>
                        <th class="px-3 py-2 text-right font-medium">"Dòng"</th>
                        <th class="px-3 py-2 text-right font-medium">"Thêm"</th>
                        <th class="px-3 py-2 text-right font-medium">"Bỏ qua"</th>
                        <th class="px-3 py-2 text-left font-medium">"Người nhập"</th>
                        <th class="px-3 py-2 text-left font-medium">"Kết quả"</th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_mentions_counts_and_keeps_existing() {
        let p = ImportPreview { new_rows: 38, existing_rows: 11, errors: 3, ..Default::default() };
        let text = summary_text(&p);
        assert!(text.contains("thêm 38 dòng mới"));
        assert!(text.contains("11 dòng đã có"));
        assert!(text.contains("3 dòng lỗi sẽ bị bỏ qua"));
        assert!(!summary_text(&ImportPreview::default()).contains("lỗi sẽ bị bỏ qua"));
    }

    #[test]
    fn severity_badges() {
        assert_eq!(severity_badge("ERROR").1, "Lỗi");
        assert_eq!(severity_badge("WARNING").1, "Cảnh báo");
        assert_eq!(severity_badge("INFO").1, "Ghi chú");
    }
}
