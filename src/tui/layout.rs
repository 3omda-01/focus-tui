use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub struct LayoutManager;

impl LayoutManager {
    pub fn dashboard_layout(area: Rect) -> DashboardAreas {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(10),
                Constraint::Length(3),
            ])
            .split(area);

        let header = chunks[0];
        let main = chunks[1];
        let footer = chunks[2];

        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(main);

        let left = main_chunks[0];
        let right = main_chunks[1];

        let left_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(5),
                Constraint::Min(3),
            ])
            .split(left);

        let right_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(4),
                Constraint::Min(3),
            ])
            .split(right);

        DashboardAreas {
            header,
            footer,
            timer_preview: left_chunks[0],
            progress_panel: left_chunks[1],
            modules_panel: left_chunks[2],
            stats_panel: right_chunks[0],
            streak_panel: right_chunks[1],
            weekly_panel: right_chunks[2],
        }
    }

    pub fn timer_layout(area: Rect) -> TimerAreas {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(5),
                Constraint::Length(3),
            ])
            .split(area);

        let header = chunks[0];
        let main = chunks[1];
        let footer = chunks[2];

        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(main);

        TimerAreas {
            header,
            footer,
            timer_display: main_chunks[0],
            session_info: main_chunks[1],
        }
    }

    pub fn stats_layout(area: Rect) -> StatsAreas {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(5),
                Constraint::Length(3),
            ])
            .split(area);

        let main = chunks[1];

        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(main);

        let left_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(6), Constraint::Min(4)])
            .split(main_chunks[0]);

        let right_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(6), Constraint::Min(4)])
            .split(main_chunks[1]);

        StatsAreas {
            header: chunks[0],
            footer: chunks[2],
            summary: left_chunks[0],
            weekly_chart: left_chunks[1],
            streaks: right_chunks[0],
            history: right_chunks[1],
        }
    }

    pub fn settings_layout(area: Rect) -> SettingsAreas {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(5),
                Constraint::Length(3),
            ])
            .split(area);

        let main = chunks[1];

        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(main);

        SettingsAreas {
            header: chunks[0],
            footer: chunks[2],
            timer_settings: main_chunks[0],
            other_settings: main_chunks[1],
        }
    }

    pub fn goal_layout(area: Rect) -> GoalAreas {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(5),
                Constraint::Length(3),
            ])
            .split(area);

        GoalAreas {
            header: chunks[0],
            main: chunks[1],
            footer: chunks[2],
        }
    }
}

pub struct DashboardAreas {
    pub header: Rect,
    pub footer: Rect,
    pub timer_preview: Rect,
    pub progress_panel: Rect,
    pub modules_panel: Rect,
    pub stats_panel: Rect,
    pub streak_panel: Rect,
    pub weekly_panel: Rect,
}

pub struct TimerAreas {
    pub header: Rect,
    pub footer: Rect,
    pub timer_display: Rect,
    pub session_info: Rect,
}

pub struct StatsAreas {
    pub header: Rect,
    pub footer: Rect,
    pub summary: Rect,
    pub weekly_chart: Rect,
    pub streaks: Rect,
    pub history: Rect,
}

pub struct SettingsAreas {
    pub header: Rect,
    pub footer: Rect,
    pub timer_settings: Rect,
    pub other_settings: Rect,
}

pub struct GoalAreas {
    pub header: Rect,
    pub main: Rect,
    pub footer: Rect,
}
