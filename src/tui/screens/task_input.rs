use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;

pub fn draw_task_input_screen(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    current_tasks: &[String],
    input_buffer: &str,
) {
    let areas = LayoutManager::goal_layout(area);

    draw_header(frame, areas.header, " Add Task ", &ctx.theme);

    let mut lines = vec![
        Line::from(Span::styled(
            "  Enter task description:",
            Style::default()
                .fg(ctx.theme.fg)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  > {} ", input_buffer),
            Style::default()
                .fg(ctx.theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    if !current_tasks.is_empty() {
        lines.push(Line::from(Span::styled(
            "  Existing tasks:",
            Style::default().fg(ctx.theme.muted),
        )));
        for t in current_tasks.iter().take(10) {
            lines.push(Line::from(format!("   {}", t)));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  [Enter] Save  [Esc] Cancel",
        Style::default().fg(ctx.theme.muted),
    )));

    draw_panel(frame, areas.main, "New Task", &lines, &ctx.theme);

    draw_footer(
        frame,
        areas.footer,
        " Type task name, Enter to confirm, Esc to cancel",
        &ctx.theme,
    );
}
