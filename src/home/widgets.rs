use leptos::prelude::*;

use super::config::Panel;
use super::kpi::Tone;

/// part / whole clamped to [0, 1]; 0.0 when whole <= 0.
pub fn ratio(part: i64, whole: i64) -> f64 {
    if whole <= 0 {
        return 0.0;
    }
    (part as f64 / whole as f64).clamp(0.0, 1.0)
}

/// Points for an SVG `<polyline>` ("x,y x,y ..."). Empty or all-zero input gives a flat line at the bottom.
pub fn sparkline_points(values: &[i64], w: f64, h: f64) -> String {
    if values.is_empty() {
        return format!("0,{h:.1} {w:.1},{h:.1}");
    }
    let max = values.iter().copied().max().unwrap_or(0).max(0);
    let step = if values.len() > 1 { w / (values.len() - 1) as f64 } else { 0.0 };
    values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let y = if max == 0 { h } else { h - (*v).max(0) as f64 / max as f64 * h };
            format!("{:.1},{:.1}", i as f64 * step, y)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn Sparkline(values: Vec<i64>) -> impl IntoView {
    let line = sparkline_points(&values, 120.0, 40.0);
    let area = format!("{line} 120,40 0,40");
    view! {
        <svg viewBox="0 0 120 40" class="h-10 w-28 shrink-0" aria-hidden="true">
            <polygon points=area class="fill-cyan-400/10" />
            <polyline points=line fill="none" stroke-width="2" class="stroke-cyan-400" />
        </svg>
    }
}

#[component]
pub fn ProgressBar(ratio: f64, tone: Tone) -> impl IntoView {
    let color = match tone {
        Tone::Good => "bg-cyan-400",
        Tone::Warn => "bg-orange-400",
    };
    view! {
        <div class="h-1.5 w-32 overflow-hidden rounded-full bg-slate-800" aria-hidden="true">
            <div class=format!("h-full rounded-full {color}") style=format!("width: {:.1}%", ratio * 100.0)></div>
        </div>
    }
}

#[component]
pub fn Ring(ratio: f64) -> impl IntoView {
    let circumference = 2.0 * std::f64::consts::PI * 22.0;
    let dash = format!("{:.1} {:.1}", ratio * circumference, circumference);
    view! {
        <svg viewBox="0 0 56 56" class="size-14 shrink-0" aria-hidden="true">
            <circle cx="28" cy="28" r="22" fill="none" stroke-width="5" class="stroke-slate-800" />
            <circle
                cx="28" cy="28" r="22" fill="none" stroke-width="5" stroke-linecap="round"
                class="stroke-cyan-400" stroke-dasharray=dash transform="rotate(-90 28 28)"
            />
            <text x="28" y="32" text-anchor="middle" class="fill-slate-200 text-[11px]">
                {format!("{:.0}%", ratio * 100.0)}
            </text>
        </svg>
    }
}

/// Placeholder frame for the chart panels (a)..(f).
#[component]
pub fn PanelFrame(panel: &'static Panel) -> impl IntoView {
    view! {
        <section class="flex min-h-64 flex-col rounded-xl border border-white/10 bg-slate-900/60 p-4">
            <h2 class="text-[12px] font-semibold uppercase tracking-[0.18em] text-slate-200">
                {format!("{} {}", panel.tag, panel.title)}
            </h2>
            <p class="mt-1 text-xs text-slate-400">{panel.description}</p>
            <div class="flex flex-1 items-center justify-center text-[11px] uppercase tracking-[0.3em] text-slate-600">
                "SẮP CÓ"
            </div>
            <div class="rounded-md border border-white/10 bg-white/[0.02] px-2 py-1 text-[11px] uppercase tracking-widest text-slate-500">
                {panel.footer}
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_is_clamped() {
        assert_eq!(ratio(1, 4), 0.25);
        assert_eq!(ratio(5, 0), 0.0);
        assert_eq!(ratio(9, 4), 1.0);
    }

    #[test]
    fn sparkline_handles_empty_and_zero() {
        assert_eq!(sparkline_points(&[], 120.0, 40.0).split(' ').count(), 2);
        let zeros = sparkline_points(&[0; 12], 120.0, 40.0);
        assert_eq!(zeros.split(' ').count(), 12);
        assert!(zeros.split(' ').all(|p| p.ends_with(",40.0")));
    }

    #[test]
    fn sparkline_scales_to_height() {
        let pts = sparkline_points(&[0, 10], 120.0, 40.0);
        assert_eq!(pts, "0.0,40.0 120.0,0.0");
    }
}
