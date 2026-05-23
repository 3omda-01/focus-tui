use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

use crate::analytics::Analytics;
use crate::progress::ProgressTracker;
use crate::timer::TimerEngine;
use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;
use crate::utils::format_duration;
use crate::utils::themes::Theme;

pub fn draw_dashboard(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    timer: &dyn TimerEngine,
    progress: &ProgressTracker,
    analytics: &Analytics,
    streak: u32,
    sessions_count: u32,
    modules_content: &[String],
) {
    let areas = LayoutManager::dashboard_layout(area);

    draw_header(
        frame,
        areas.header,
        &format!(" Focus TUI  |  {} Theme", ctx.theme.name),
        &ctx.theme,
    );

    draw_timer_preview(frame, areas.timer_preview, timer, &ctx.theme);

    draw_progress_panel(frame, areas.progress_panel, progress, &ctx.theme);

    draw_stats_panel(
        frame,
        areas.stats_panel,
        analytics,
        sessions_count,
        &ctx.theme,
    );

    draw_streak_panel(frame, areas.streak_panel, streak, &ctx.theme);

    draw_weekly_overview(frame, areas.weekly_panel, analytics, &ctx.theme);

    draw_modules_panel(frame, areas.modules_panel, modules_content, &ctx.theme);

    let hint =
        " [Tab] Screens  [Space] Timer  [A] Add Task  [1-9] Toggle Task  [G] Set Goal  [Q] Quit"
            .to_string();
    draw_footer(frame, areas.footer, &hint, &ctx.theme);
}

fn draw_timer_preview(frame: &mut Frame, area: Rect, timer: &dyn TimerEngine, theme: &Theme) {
    let remaining = format_duration(timer.remaining());
    let timer_state = timer.state();
    let state = timer_state.label();
    let s_type = timer.session_type();
    let content = vec![
        Line::from(Span::styled(
            format!("  {}  ", remaining),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("  Type: {}  |  Status: {}", s_type, state)),
    ];
    draw_panel(frame, area, "Timer", &content, theme);
}

fn draw_progress_panel(frame: &mut Frame, area: Rect, progress: &ProgressTracker, theme: &Theme) {
    let pct = progress.progress();
    let rem = progress.remaining_hours();
    let completed = progress.completed_seconds();
    let hours = completed as f64 / 3600.0;

    let content = vec![
        Line::from(format!(
            "  Completed: {:.1}h / {:.1}h",
            hours, progress.daily_goal.predicted_hours
        )),
        Line::from(format!("  Remaining: {:.1}h", rem)),
        Line::from(format!("  Sessions today: {}", progress.sessions_count())),
    ];
    draw_panel(frame, area, "Daily Goal", &content, theme);

    let gauge_area = Rect {
        x: area.x + 1,
        y: area.y + area.height - 2,
        width: area.width - 2,
        height: 1,
    };
    if gauge_area.width > 4 {
        draw_progress_bar(
            frame,
            Rect {
                x: gauge_area.x,
                y: gauge_area.y - 2,
                width: gauge_area.width,
                height: 3,
            },
            "Progress",
            pct,
            theme,
        );
    }
}

fn draw_stats_panel(
    frame: &mut Frame,
    area: Rect,
    analytics: &Analytics,
    sessions_count: u32,
    theme: &Theme,
) {
    let score = analytics.productiviy_score_today();
    let total_hours = analytics.total_focus_seconds_all_time as f64 / 3600.0;
    let total_sessions = analytics.total_sessions_all_time;

    let content = vec![
        Line::from(format!("  Today\'s Score: {:.0}/100", score)),
        Line::from(format!("  Sessions Today: {}", sessions_count)),
        Line::from(format!(
            "  All Time: {:.1}h across {} sessions",
            total_hours, total_sessions
        )),
    ];
    draw_panel(frame, area, "Productivity", &content, theme);
}

fn draw_streak_panel(frame: &mut Frame, area: Rect, streak: u32, theme: &Theme) {
    let fire = if streak > 0 { "\u{1F525}" } else { "" };
    let content = vec![Line::from(Span::styled(
        format!("  {} Current Streak: {} days", fire, streak),
        Style::default()
            .fg(if streak > 0 {
                theme.warning
            } else {
                theme.muted
            })
            .add_modifier(Modifier::BOLD),
    ))];
    draw_panel(frame, area, "Streak", &content, theme);
}

fn draw_weekly_overview(frame: &mut Frame, area: Rect, analytics: &Analytics, theme: &Theme) {
    let week_data = analytics.weekly_focus_seconds();
    let max_val = week_data.iter().map(|(_, v)| *v).max().unwrap_or(1);
    draw_weekly_bars(frame, area, &week_data, max_val, theme);
}

fn draw_modules_panel(frame: &mut Frame, area: Rect, modules_content: &[String], theme: &Theme) {
    let lines: Vec<Line> = if modules_content.is_empty() {
        vec![Line::from("  No modules enabled")]
    } else {
        modules_content
            .iter()
            .map(|s| Line::from(format!("  {}", s)))
            .collect()
    };
    draw_panel(frame, area, "Modules", &lines, theme);
}
