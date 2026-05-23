use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;

pub fn draw_goal_screen(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    current_goal: f64,
    input_buffer: &str,
) {
    let areas = LayoutManager::goal_layout(area);

    draw_header(frame, areas.header, " Set Daily Goal ", &ctx.theme);

    let prompt = vec![
        Line::from(Span::styled(
            "  How many hours do you plan to study/work today?",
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
        Line::from(Span::styled(
            "  Press Enter to confirm, Esc to cancel",
            Style::default().fg(ctx.theme.muted),
        )),
        Line::from(format!("  Current goal: {:.1} hours", current_goal)),
    ];

    draw_panel(frame, areas.main, "Goal", &prompt, &ctx.theme);

    draw_footer(
        frame,
        areas.footer,
        " [Enter] Confirm  [Esc] Cancel",
        &ctx.theme,
    );
}
