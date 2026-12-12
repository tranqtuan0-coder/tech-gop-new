use leptos::prelude::*;

use super::config::{KpiKind, KPIS};
use super::widgets::{ratio, ProgressBar, Ring, Sparkline};
use crate::api::dashboard::DashboardData;
use crate::components::format::{fmt_int, fmt_percent};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Good,
    Warn,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Figure {
    Spark(Vec<i64>),
    Bar(f64, Tone),
    Ring(f64),
    None,
}

#[derive(Clone, PartialEq, Debug)]
pub struct KpiView {
    pub label: String,
    /// None = no data yet; `empty` is shown instead of a number.
    pub value: Option<String>,
    pub empty: String,
    pub badge: Option<(String, Tone)>,
    pub figure: Figure,
}

pub fn kpi_view(kind: KpiKind, d: &DashboardData) -> KpiView {
    let (y, m) = (d.year, d.month);
    let e = &d.executions;
    match kind {
        KpiKind::Equipment => KpiView {
            label: "THIẾT BỊ ĐANG QUẢN LÝ".into(),
            value: Some(fmt_int(d.equipment_total)),
            empty: String::new(),
            badge: Some((format!("{} NHÓM", d.groups.len()), Tone::Good)),
            figure: if d.monthly_plan.iter().all(|v| *v == 0) {
                Figure::None
            } else {
                Figure::Spark(d.monthly_plan.clone())
            },
        },
        KpiKind::MonthDue => {
            let label = format!("CẦN BẢO TRÌ THÁNG {m}/{y}");
            let p = &d.month_plan;
            if p.devices_with_frequency == 0 {
                return KpiView {
                    label,
                    value: None,
                    empty: "Chưa có thiết bị nào có tần suất bảo trì".into(),
                    badge: None,
                    figure: Figure::None,
                };
            }
            // Tự tính từ tần suất + lịch sử bảo trì: "đã làm" là ô đã có ngày bảo trì
            let tone = if p.pending == 0 { Tone::Good } else { Tone::Warn };
            KpiView {
                label,
                value: Some(fmt_int(p.devices_in_period)),
                empty: String::new(),
                badge: Some((format!("ĐÃ LÀM: {} / {}", fmt_int(p.done), fmt_int(p.total())), tone)),
                figure: Figure::Bar(ratio(p.done, p.total()), tone),
            }
        }
        KpiKind::Overdue => {
            let label = "CÔNG VIỆC QUÁ HẠN".to_string();
            if e.total == 0 {
                return KpiView {
                    label,
                    value: None,
                    empty: format!("Chưa có công việc năm {y}"),
                    badge: None,
                    figure: Figure::None,
                };
            }
            let tone = if e.overdue == 0 { Tone::Good } else { Tone::Warn };
            KpiView {
                label,
                value: Some(fmt_int(e.overdue)),
                empty: String::new(),
                badge: Some((format!("CHƯA XONG: {}", fmt_int(e.open)), tone)),
                figure: Figure::Bar(ratio(e.overdue, e.total), Tone::Warn),
            }
        }
        KpiKind::CompletionRate => {
            let label = format!("TỈ LỆ HOÀN THÀNH NĂM {y}");
            if e.total == 0 {
                return KpiView {
                    label,
                    value: None,
                    empty: format!("Chưa có công việc năm {y}"),
                    badge: None,
                    figure: Figure::None,
                };
            }
            KpiView {
                label,
                value: Some(fmt_percent(e.completed, e.total)),
                empty: String::new(),
                badge: Some((format!("{} / {} VIỆC", fmt_int(e.completed), fmt_int(e.total)), Tone::Good)),
                figure: Figure::Ring(ratio(e.completed, e.total)),
            }
        }
    }
}

#[component]
pub fn KpiRow(data: DashboardData) -> impl IntoView {
    let cards = KPIS
        .iter()
        .map(|k| view! { <KpiCard kind=*k view=kpi_view(*k, &data) /> })
        .collect_view();
    view! { <div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-4">{cards}</div> }
}

#[component]
fn KpiCard(kind: KpiKind, view: KpiView) -> impl IntoView {
    let value_class = if kind == KpiKind::CompletionRate {
        "text-3xl font-semibold text-cyan-300"
    } else {
        "text-3xl font-semibold text-white"
    };
    let has_value = view.value.is_some();
    let body = match view.value {
        Some(v) => view! { <p class=value_class>{v}</p> }.into_any(),
        None => view! { <p class="mt-2 text-sm italic text-slate-500">{view.empty}</p> }.into_any(),
    };
    let badge = view.badge.map(|(text, tone)| {
        let cls = match tone {
            Tone::Good => "bg-emerald-400/15 text-emerald-300",
            Tone::Warn => "bg-orange-400/15 text-orange-300",
        };
        view! {
            <span class=format!("mt-2 inline-block rounded-full px-2 py-0.5 text-[11px] {cls}")>{text}</span>
        }
    });
    let figure = if has_value {
        match view.figure {
            Figure::Spark(v) => view! { <Sparkline values=v /> }.into_any(),
            Figure::Bar(r, t) => view! { <ProgressBar ratio=r tone=t /> }.into_any(),
            Figure::Ring(r) => view! { <Ring ratio=r /> }.into_any(),
            Figure::None => ().into_any(),
        }
    } else {
        ().into_any()
    };
    view! {
        <div class="flex items-end justify-between gap-3 rounded-xl border border-white/10 bg-slate-900/60 p-4">
            <div class="min-w-0">
                <p class="text-[11px] uppercase tracking-[0.18em] text-slate-400">{view.label}</p>
                {body}
                {badge}
            </div>
            {figure}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::dashboard::{ExecutionStats, GroupCount};
    use crate::api::plan::PlanStats;

    fn sample(has_plan: bool, total: i64) -> DashboardData {
        DashboardData {
            year: 2027,
            month: 3,
            equipment_total: 1324,
            groups: vec![GroupCount { name: "A".into(), count: 1 }, GroupCount { name: "B".into(), count: 2 }],
            year_plan: if has_plan {
                PlanStats { devices_with_frequency: 10, no_history: 1, devices_in_period: 9, done: 12, pending: 8, overdue: 2 }
            } else {
                PlanStats::default()
            },
            month_plan: if has_plan {
                PlanStats { devices_with_frequency: 10, no_history: 1, devices_in_period: 8, done: 6, pending: 2, overdue: 1 }
            } else {
                PlanStats::default()
            },
            executions: ExecutionStats { total, completed: if total > 0 { 5 } else { 0 }, open: if total > 0 { 3 } else { 0 }, overdue: if total > 0 { 2 } else { 0 } },
            stale_schedules: 0,
            monthly_plan: vec![1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            upcoming: vec![],
            recent: vec![],
        }
    }

    #[test]
    fn full_data() {
        let d = sample(true, 8);
        let k1 = kpi_view(KpiKind::Equipment, &d);
        assert_eq!(k1.value.as_deref(), Some("1.324"));
        assert_eq!(k1.badge, Some(("2 NHÓM".into(), Tone::Good)));
        assert!(matches!(k1.figure, Figure::Spark(_)));
        let k2 = kpi_view(KpiKind::MonthDue, &d);
        assert_eq!(k2.label, "CẦN BẢO TRÌ THÁNG 3/2027");
        assert_eq!(k2.value.as_deref(), Some("8"));
        assert_eq!(k2.badge, Some(("ĐÃ LÀM: 6 / 8".into(), Tone::Warn)));
        let k3 = kpi_view(KpiKind::Overdue, &d);
        assert_eq!(k3.value.as_deref(), Some("2"));
        assert_eq!(k3.badge, Some(("CHƯA XONG: 3".into(), Tone::Warn)));
        let k4 = kpi_view(KpiKind::CompletionRate, &d);
        assert_eq!(k4.value.as_deref(), Some("62,5%"));
        assert_eq!(k4.badge, Some(("5 / 8 VIỆC".into(), Tone::Good)));
        assert_eq!(k4.figure, Figure::Ring(0.625));
    }

    #[test]
    fn empty_data() {
        let d = sample(false, 0);
        assert!(kpi_view(KpiKind::Equipment, &d).value.is_some());
        for k in [KpiKind::MonthDue, KpiKind::Overdue, KpiKind::CompletionRate] {
            let v = kpi_view(k, &d);
            assert_eq!(v.value, None);
            assert!(v.empty.contains("Chưa có"));
        }
    }
}
