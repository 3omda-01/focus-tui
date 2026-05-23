// Focus TUI — a modern terminal-based focus and productivity app
// Built with Ratatui + Crossterm + Tokio
// Built by 3omda-01

mod analytics;
mod app;
mod cli;
mod config;
mod models;
mod modules;
mod progress;
mod storage;
mod timer;
mod tui;
mod utils;

use clap::Parser;
use color_eyre::Result;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

use crate::app::App;
use crate::cli::Cli;
use crate::config::Config;
use crate::models::DailyGoal;
use crate::storage::Storage;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    let mut config = Config::load().await?;

    if let Some(min) = cli.focus_minutes {
        config.settings.timer.focus_minutes = min;
    }
    if let Some(min) = cli.short_break_minutes {
        config.settings.timer.short_break_minutes = min;
    }
    if let Some(min) = cli.long_break_minutes {
        config.settings.timer.long_break_minutes = min;
    }
    if let Some(count) = cli.sessions_until_long_break {
        config.settings.timer.sessions_until_long_break = count;
    }
    if let Some(hours) = cli.goal_hours {
        config.settings.daily_goal = Some(DailyGoal::new(hours));
    }
    if let Some(theme) = cli.theme {
        config.settings.theme = theme;
    }

    if cli.debug {
        println!("{:?}", config);
        let storage = crate::storage::JsonStorage::new(config.data_dir.clone());
        let sessions = storage.sessions().to_vec();
        println!("Sessions: {}", sessions.len());
        for s in &sessions {
            println!(
                "  [{}] {} {} completed={}",
                s.started_at.format("%Y-%m-%d %H:%M"),
                s.session_type.label(),
                s.duration_minutes,
                s.completed
            );
        }
        return Ok(());
    }

    if let Some(path) = cli.export {
        let storage = crate::storage::JsonStorage::new(config.data_dir.clone());
        let data = crate::storage::AppData {
            sessions: storage.sessions().to_vec(),
            settings: config.settings.clone(),
            tasks: Vec::new(),
        };
        let json = serde_json::to_string_pretty(&data)?;
        tokio::fs::write(&path, &json).await?;
        println!("Exported session data to {}", path);
        return Ok(());
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = App::new(config).await?;
    let result = app.run(&mut terminal).await;

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    result
}
