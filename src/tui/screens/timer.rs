use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

use crate::timer::TimerEngine;
use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;
use crate::utils::format_duration;
use crate::utils::themes::Theme;

pub fn draw_timer_screen(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    timer: &dyn TimerEngine,
    sessions_before_long_break: u32,
    sessions_done: u32,
) {
    let areas = LayoutManager::timer_layout(area);

    draw_header(frame, areas.header, " Focus Timer ", &ctx.theme);

    let remaining = format_duration(timer.remaining());
    let timer_state = timer.state();
    let state = timer_state.label();
    let s_type = timer.session_type();

    draw_big_timer(
        frame,
        areas.timer_display,
        &remaining,
        s_type,
        state,
        &ctx.theme,
    );

    draw_session_info(
        frame,
        areas.session_info,
        timer,
        sessions_before_long_break,
        sessions_done,
        &ctx.theme,
    );

    let hint = format!(
        " [Space] Pause/Resume  [S] Stop  [R] Reset  [Tab] Dashboard  [Q] Quit  Mode: {}",
        match ctx.input_mode {
            crate::tui::InputMode::Normal => "Normal",
            crate::tui::InputMode::Editing => "Editing",
        }
    );
    draw_footer(frame, areas.footer, &hint, &ctx.theme);
}

fn draw_session_info(
    frame: &mut Frame,
    area: Rect,
    timer: &dyn TimerEngine,
    sessions_before_long_break: u32,
    sessions_done: u32,
    theme: &Theme,
) {
    let progress_pct = timer.progress();
    let elapsed = format_duration(timer.elapsed());
    let total = format_duration(timer.total_duration());
    let sessions_until_long = sessions_before_long_break as i64 - sessions_done as i64;
    let sessions_until_long = sessions_until_long.max(0);

    let content = vec![
        Line::from(Span::styled(
            " Session Details",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("  Elapsed:    {}", elapsed)),
        Line::from(format!("  Total:      {}", total)),
        Line::from(format!("  Progress:   {:.1}%", progress_pct * 100.0)),
        Line::from(""),
        Line::from(format!("  Focus sessions done: {}", sessions_done)),
        Line::from(format!("  Until long break:    {}", sessions_until_long)),
    ];

    draw_panel(frame, area, "Info", &content, theme);

    let gauge_area = Rect {
        x: area.x + 1,
        y: area.y + area.height - 3,
        width: area.width.saturating_sub(2),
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
            "Session",
            progress_pct,
            theme,
        );
    }
}
