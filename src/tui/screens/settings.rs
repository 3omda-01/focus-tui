use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::Frame;

use crate::models::AppSettings;
use crate::tui::layout::LayoutManager;
use crate::tui::widgets::*;
use crate::tui::TuiContext;
use crate::utils::themes::Theme;

pub fn draw_settings_screen(
    frame: &mut Frame,
    area: Rect,
    ctx: &TuiContext,
    settings: &AppSettings,
) {
    let areas = LayoutManager::settings_layout(area);

    draw_header(frame, areas.header, " Settings ", &ctx.theme);

    draw_timer_settings_panel(frame, areas.timer_settings, settings, &ctx.theme);

    draw_other_settings_panel(frame, areas.other_settings, settings, &ctx.theme);

    draw_footer(
        frame,
        areas.footer,
        " [Tab] Screens  [T]heme  [+/-] Adjust  [S] Save  [Q] Quit",
        &ctx.theme,
    );
}

fn draw_timer_settings_panel(frame: &mut Frame, area: Rect, settings: &AppSettings, theme: &Theme) {
    let timer = &settings.timer;
    let content = vec![
        Line::from(format!(
            "  Focus Duration:       {} min",
            timer.focus_minutes
        )),
        Line::from(format!(
            "  Short Break:          {} min",
            timer.short_break_minutes
        )),
        Line::from(format!(
            "  Long Break:           {} min",
            timer.long_break_minutes
        )),
        Line::from(format!(
            "  Sessions til Long:    {}",
            timer.sessions_until_long_break
        )),
        Line::from(format!(
            "  Auto-start Breaks:    {}",
            if timer.auto_start_breaks { "ON" } else { "OFF" }
        )),
        Line::from(format!(
            "  Auto-start Focus:     {}",
            if timer.auto_start_focus { "ON" } else { "OFF" }
        )),
    ];
    draw_panel(frame, area, "Timer Settings", &content, theme);
}

fn draw_other_settings_panel(frame: &mut Frame, area: Rect, settings: &AppSettings, theme: &Theme) {
    let content = vec![
        Line::from(format!("  Theme:                {}", settings.theme)),
        Line::from(format!(
            "  Notifications:        {}",
            if settings.notifications { "ON" } else { "OFF" }
        )),
        Line::from(format!(
            "  Sound:                {}",
            if settings.sound_enabled { "ON" } else { "OFF" }
        )),
        Line::from(""),
        Line::from("  Daily Goal:           Set from dashboard"),
        Line::from(format!(
            "  Today's target:       {} hours",
            settings
                .daily_goal
                .as_ref()
                .map(|g| format!("{:.1}", g.predicted_hours))
                .unwrap_or_else(|| "Not set".to_string())
        )),
        Line::from(""),
        Line::from("  Built by 3omda-01"),
        Line::from("  github.com/3omda-01"),
    ];
    draw_panel(frame, area, "Other Settings", &content, theme);
}
