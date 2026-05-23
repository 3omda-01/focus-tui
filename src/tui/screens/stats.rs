use ratatui::layout::Rect;

use ratatui::text::Line;
use ratatui::Frame;

use crate::analytics::Analytics;
use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;
use crate::utils::themes::Theme;

pub fn draw_stats_screen(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    analytics: &Analytics,
    all_time_sessions: u32,
    all_time_seconds: u64,
) {
    let areas = LayoutManager::stats_layout(area);

    draw_header(frame, areas.header, " Statistics & Analytics ", &ctx.theme);

    draw_summary_panel(
        frame,
        areas.summary,
        all_time_sessions,
        all_time_seconds,
        analytics,
        &ctx.theme,
    );

    draw_weekly_chart(frame, areas.weekly_chart, analytics, &ctx.theme);

    draw_streaks_panel(frame, areas.streaks, analytics, &ctx.theme);

    draw_history_panel(frame, areas.history, analytics, &ctx.theme);

    draw_footer(frame, areas.footer, " [Tab] Screens  [Q] Quit", &ctx.theme);
}

fn draw_summary_panel(
    frame: &mut Frame,
    area: Rect,
    total_sessions: u32,
    total_seconds: u64,
    analytics: &Analytics,
    theme: &Theme,
) {
    let total_hours = total_seconds as f64 / 3600.0;
    let score = analytics.productiviy_score_today();

    let content = vec![
        Line::from(format!("  Total Sessions:  {}", total_sessions)),
        Line::from(format!("  Total Time:      {:.1} hours", total_hours)),
        Line::from(format!("  Avg Session:     {:.0} min", {
            if total_sessions > 0 {
                total_seconds as f64 / 60.0 / total_sessions as f64
            } else {
                0.0
            }
        })),
        Line::from(format!("  Today\'s Score:   {:.0}/100", score)),
    ];
    draw_panel(frame, area, "Summary", &content, theme);
}

fn draw_weekly_chart(frame: &mut Frame, area: Rect, analytics: &Analytics, theme: &Theme) {
    let week_data = analytics.weekly_focus_seconds();
    let max_val = week_data.iter().map(|(_, v)| *v).max().unwrap_or(1);
    draw_weekly_bars(frame, area, &week_data, max_val, theme);
}

fn draw_streaks_panel(frame: &mut Frame, area: Rect, analytics: &Analytics, theme: &Theme) {
    let content = vec![
        Line::from(format!(
            "  Current Streak:  {} days",
            analytics.current_streak
        )),
        Line::from(format!(
            "  Longest Streak:  {} days",
            analytics.longest_streak
        )),
        Line::from(""),
        Line::from("  Keep going! Consistency is key."),
    ];
    draw_panel(frame, area, "Streaks", &content, theme);
}

fn draw_history_panel(frame: &mut Frame, area: Rect, analytics: &Analytics, theme: &Theme) {
    let mut entries: Vec<_> = analytics.daily_stats.iter().collect();
    entries.sort_by(|a, b| b.0.cmp(a.0));
    entries.truncate(10);

    let mut lines: Vec<Line> = Vec::new();
    for (date, stats) in &entries {
        let hours = stats.total_focus_seconds as f64 / 3600.0;
        let sessions = stats.sessions_completed;
        lines.push(Line::from(format!(
            "  {}: {:.1}h ({} sessions) {}",
            date,
            hours,
            sessions,
            if stats.goals_met { "GOAL MET" } else { "" },
        )));
    }
    if lines.is_empty() {
        lines.push(Line::from("  No session history yet."));
    }
    draw_panel(frame, area, "Recent History", &lines, theme);
}
