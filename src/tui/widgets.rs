use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Gauge, Paragraph, Row, Table, Wrap};
use ratatui::Frame;

use crate::utils::themes::Theme;

pub fn draw_header(frame: &mut Frame, area: Rect, title: &str, theme: &Theme) {
    let header = Paragraph::new(Line::from(Span::styled(
        format!(" {} ", title),
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD),
    )))
    .style(Style::default().bg(theme.bg));
    frame.render_widget(header, area);
}

pub fn draw_footer(frame: &mut Frame, area: Rect, hint: &str, theme: &Theme) {
    let footer = Paragraph::new(Line::from(Span::styled(
        hint,
        Style::default().fg(theme.muted),
    )))
    .style(Style::default().bg(theme.bg))
    .block(
        Block::default()
            .borders(Borders::TOP)
            .border_type(BorderType::Plain)
            .border_style(Style::default().fg(theme.muted)),
    );
    frame.render_widget(footer, area);
}

pub fn draw_panel(frame: &mut Frame, area: Rect, title: &str, content: &[Line], theme: &Theme) {
    let lines: Vec<Line> = content.to_vec();
    let block = Block::default()
        .title(format!(" {} ", title))
        .title_style(
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));
    let paragraph = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme.fg))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

pub fn draw_progress_bar(frame: &mut Frame, area: Rect, label: &str, ratio: f64, theme: &Theme) {
    let clamped = ratio.clamp(0.0, 1.0);
    let color = if clamped >= 1.0 {
        theme.success
    } else if clamped >= 0.5 {
        theme.warning
    } else {
        theme.accent
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(format!(" {} ", label))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.muted)),
        )
        .gauge_style(
            Style::default()
                .fg(color)
                .bg(theme.surface)
                .add_modifier(Modifier::BOLD),
        )
        .percent((clamped * 100.0) as u16)
        .label(format!("{:.1}%", clamped * 100.0));
    frame.render_widget(gauge, area);
}

pub fn draw_big_timer(
    frame: &mut Frame,
    area: Rect,
    time_str: &str,
    session_type: &str,
    state_label: &str,
    theme: &Theme,
) {
    let mut block = Block::default()
        .title(format!(" {} ", session_type))
        .title_style(
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.muted));

    block = block.style(Style::default().bg(theme.bg));

    let timer_style = Style::default()
        .fg(theme.accent)
        .add_modifier(Modifier::BOLD);

    let state_style = Style::default()
        .fg(theme.muted)
        .add_modifier(Modifier::ITALIC);

    let content = vec![
        Line::from(""),
        Line::from(Span::styled(format!("  {}", time_str), timer_style)),
        Line::from(""),
        Line::from(Span::styled(format!("  {}", state_label), state_style)),
    ];

    let paragraph = Paragraph::new(content)
        .block(block)
        .style(Style::default().fg(theme.fg));
    frame.render_widget(paragraph, area);
}

pub fn draw_weekly_bars(
    frame: &mut Frame,
    area: Rect,
    data: &[(String, u64)],
    max_value: u64,
    theme: &Theme,
) {
    let block = Block::default()
        .title(" Weekly Focus ")
        .title_style(
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));

    let max = max_value.max(1);
    let bar_width = 5usize;
    let mut rows = Vec::new();

    for (day, value) in data {
        let ratio = *value as f64 / max as f64;
        let filled = (ratio * bar_width as f64).round() as usize;
        let filled = filled.min(bar_width);
        let bar: String = std::iter::repeat("\u{2588}")
            .take(filled)
            .chain(std::iter::repeat(" ").take(bar_width - filled))
            .collect();

        let hours = *value as f64 / 3600.0;
        rows.push(Row::new(vec![
            format!(" {}", day),
            format!(" {}", bar),
            format!(" {:.1}h", hours),
        ]));
    }

    let table = Table::new(
        rows,
        [
            ratatui::layout::Constraint::Length(5),
            ratatui::layout::Constraint::Length(7),
            ratatui::layout::Constraint::Length(6),
        ],
    )
    .block(block)
    .style(Style::default().fg(theme.fg));
    frame.render_widget(table, area);
}
