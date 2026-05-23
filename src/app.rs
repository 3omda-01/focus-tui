use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

use crate::analytics::Analytics;
use crate::config::Config;
use crate::models::{Session, SessionType};
use crate::modules::tasks::TasksModule;
use crate::modules::ModuleManager;
use crate::progress::ProgressTracker;
use crate::storage::{JsonStorage, Storage};
use crate::timer::pomodoro::PomodoroTimer;
use crate::timer::{TimerEngine, TimerState};
use crate::tui::screens::{
    draw_dashboard, draw_goal_screen, draw_settings_screen, draw_stats_screen,
    draw_task_input_screen, draw_timer_screen,
};
use crate::tui::{AppScreen, TuiContext};

pub struct App {
    pub ctx: TuiContext,
    pub config: Config,
    pub storage: JsonStorage,
    pub analytics: Analytics,
    pub progress: ProgressTracker,
    pub module_manager: ModuleManager,
    pub timer: Box<PomodoroTimer>,
    pub sessions_done_today: u32,
    pub goal_input: String,
    pub task_input: String,
}

impl App {
    pub async fn new(config: Config) -> Result<Self> {
        let mut storage = JsonStorage::new(config.data_dir.clone());
        storage.load().await?;

        let settings = storage.settings().clone();

        let sessions: Vec<Session> = storage.sessions().to_vec();
        let predicted = settings
            .daily_goal
            .as_ref()
            .map(|g| g.predicted_hours)
            .unwrap_or(6.0);

        let analytics = Analytics::from_sessions(&sessions);
        let mut progress = ProgressTracker::with_sessions(predicted, sessions.clone());

        let sessions_done_today = progress.sessions_count() as u32;

        let mut module_manager = ModuleManager::new();
        let mut tasks_module = crate::modules::tasks::TasksModule::new();
        tasks_module.tasks = storage.tasks().to_vec();
        module_manager.register(Box::new(tasks_module));
        module_manager.register(Box::new(crate::modules::habits::HabitsModule::new()));
        module_manager.register(Box::new(crate::modules::notes::NotesModule::new()));

        let timer = Box::new(PomodoroTimer::new(
            settings.timer.focus_minutes,
            "Focus".to_string(),
        ));

        Ok(Self {
            ctx: TuiContext::new(&settings.theme),
            config,
            storage,
            analytics,
            progress,
            module_manager,
            timer,
            sessions_done_today,
            goal_input: String::new(),
            task_input: String::new(),
        })
    }

    pub async fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        loop {
            terminal.draw(|frame| {
                let area = frame.area();
                self.render(frame, area);
            })?;

            if self.ctx.should_quit {
                break;
            }

            if let Err(e) = self.handle_events().await {
                // reset to paused on error
                if let TimerState::Running = self.timer.state() {
                    self.timer.pause().await;
                }
                self.ctx.status_message = Some(format!("Error: {}", e));
            }
        }

        self.storage.save().await?;
        self.config.save().await?;
        Ok(())
    }

    pub fn render(
        &mut self,
        frame: &mut ratatui::Frame,
        area: ratatui::layout::Rect,
    ) {
        let modules_content: Vec<String> = self
            .module_manager
            .all_enabled()
            .iter()
            .flat_map(|m| m.widget_content())
            .collect();

        match self.ctx.screen {
            AppScreen::Dashboard => {
                draw_dashboard(
                    frame,
                    area,
                    &self.ctx,
                    self.timer.as_ref(),
                    &self.progress,
                    &self.analytics,
                    self.analytics.current_streak,
                    self.sessions_done_today,
                    &modules_content,
                );
            }
            AppScreen::Timer => {
                draw_timer_screen(
                    frame,
                    area,
                    &self.ctx,
                    self.timer.as_ref(),
                    self.storage.settings().timer.sessions_until_long_break,
                    self.sessions_done_today,
                );
            }
            AppScreen::Stats => {
                draw_stats_screen(
                    frame,
                    area,
                    &self.ctx,
                    &self.analytics,
                    self.analytics.total_sessions_all_time,
                    self.analytics.total_focus_seconds_all_time,
                );
            }
            AppScreen::Settings => {
                draw_settings_screen(frame, area, &self.ctx, self.storage.settings());
            }
            AppScreen::GoalConfig => {
                let current = self
                    .storage
                    .settings()
                    .daily_goal
                    .as_ref()
                    .map(|g| g.predicted_hours)
                    .unwrap_or(6.0);
                draw_goal_screen(
                    frame,
                    area,
                    &self.ctx,
                    current,
                    &self.goal_input,
                );
            }
            AppScreen::TaskInput => {
                let task_titles: Vec<String> = self
                    .get_tasks_module()
                    .map(|m| {
                        m.tasks
                            .iter()
                            .map(|t| {
                                let status = if t.completed { "\u{2713}" } else { "\u{25CB}" };
                                format!("{} {}", status, t.title)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                draw_task_input_screen(
                    frame,
                    area,
                    &self.ctx,
                    &task_titles,
                    &self.task_input,
                );
            }
        }
    }

    pub async fn handle_events(&mut self) -> Result<(), String> {
        if event::poll(std::time::Duration::from_millis(200)).map_err(|e| e.to_string())? {
            match event::read().map_err(|e| e.to_string())? {
                Event::Key(key) => {
                    self.handle_key_event(key).await.map_err(|e| e.to_string())?;
                }
                _ => {}
            }
        }
        let completed = self.timer.tick();
        if completed {
            self.complete_session().await;
        }
        Ok(())
    }

    async fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        match self.ctx.screen {
            AppScreen::GoalConfig => {
                match key.code {
                    KeyCode::Esc => {
                        self.ctx.screen = AppScreen::Dashboard;
                        self.goal_input.clear();
                    }
                    KeyCode::Enter => {
                        let trimmed = self.goal_input.trim();
                        if let Ok(hours) = trimmed.parse::<f64>() {
                            if hours > 0.0 && hours <= 24.0 {
                                self.storage
                                    .settings_mut()
                                    .daily_goal = Some(crate::models::DailyGoal::new(hours));
                                self.progress = ProgressTracker::with_sessions(
                                    hours,
                                    self.storage.sessions().to_vec(),
                                );
                                self.storage.save().await?;
                                self.ctx.status_message =
                                    Some(format!("Daily goal set to {:.1} hours", hours));
                            }
                        }
                        self.ctx.screen = AppScreen::Dashboard;
                        self.goal_input.clear();
                    }
                    KeyCode::Char(c) => {
                        if c.is_digit(10) || c == '.' {
                            self.goal_input.push(c);
                        }
                    }
                    KeyCode::Backspace => {
                        self.goal_input.pop();
                    }
                    _ => {}
                }
                return Ok(());
            }
            AppScreen::TaskInput => {
                match key.code {
                    KeyCode::Esc => {
                        self.ctx.screen = AppScreen::Dashboard;
                        self.task_input.clear();
                    }
                    KeyCode::Enter => {
                        let trimmed = self.task_input.trim().to_string();
                        if !trimmed.is_empty() {
                            if let Some(tm) = self.get_tasks_module() {
                                tm.add_task(trimmed);
                                self.sync_tasks_to_storage();
                                self.storage.save().await?;
                                self.ctx.status_message =
                                    Some("Task added!".to_string());
                            }
                        }
                        self.ctx.screen = AppScreen::Dashboard;
                        self.task_input.clear();
                    }
                    KeyCode::Char(c) => {
                        self.task_input.push(c);
                    }
                    KeyCode::Backspace => {
                        self.task_input.pop();
                    }
                    _ => {}
                }
                return Ok(());
            }
            _ => {}
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                if self.timer.state() == TimerState::Running {
                    self.timer.pause().await;
                }
                self.ctx.should_quit = true;
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                if matches!(self.ctx.screen, AppScreen::Dashboard) {
                    self.ctx.screen = AppScreen::TaskInput;
                    self.task_input.clear();
                }
            }
            KeyCode::Char('g') | KeyCode::Char('G') => {
                if matches!(self.ctx.screen, AppScreen::Dashboard) {
                    self.ctx.screen = AppScreen::GoalConfig;
                    self.goal_input.clear();
                }
            }
            KeyCode::Tab => {
                self.ctx.screen = match self.ctx.screen {
                    AppScreen::Dashboard => AppScreen::Timer,
                    AppScreen::Timer => AppScreen::Stats,
                    AppScreen::Stats => AppScreen::Settings,
                    AppScreen::Settings => AppScreen::Dashboard,
                    AppScreen::GoalConfig => AppScreen::Dashboard,
                    AppScreen::TaskInput => AppScreen::Dashboard,
                };
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if matches!(self.ctx.screen, AppScreen::Timer | AppScreen::Dashboard) {
                    self.toggle_timer().await;
                }
            }
            KeyCode::Char(c) if c.is_ascii_digit() && c != '0' => {
                if matches!(self.ctx.screen, AppScreen::Dashboard) {
                    let idx = c.to_digit(10).unwrap_or(0) as usize - 1;
                    let toggled = self
                        .module_manager
                        .get_mut("tasks")
                        .and_then(|m| m.as_any_mut().downcast_mut::<TasksModule>())
                        .map(|tm| {
                            if idx < tm.task_count() {
                                tm.toggle_task(idx);
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                    if toggled {
                        self.sync_tasks_to_storage();
                        self.storage.save().await?;
                        self.ctx.status_message = Some(format!("Task {} toggled", idx + 1));
                    }
                }
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                if self.timer.state() == TimerState::Running
                    || self.timer.state() == TimerState::Paused
                {
                    self.stop_timer().await;
                }
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                self.timer.reset();
            }
            KeyCode::Char('t') | KeyCode::Char('T') => {
                if matches!(self.ctx.screen, AppScreen::Settings) {
                    self.cycle_theme().await;
                }
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                if matches!(self.ctx.screen, AppScreen::Settings) {
                    self.adjust_focus_duration(5).await;
                }
            }
            KeyCode::Char('-') | KeyCode::Char('_') => {
                if matches!(self.ctx.screen, AppScreen::Settings) {
                    self.adjust_focus_duration(-5).await;
                }
            }
            _ => {}
        }
        Ok(())
    }

    async fn toggle_timer(&mut self) {
        match self.timer.state() {
            TimerState::Idle => {
                let duration = self.storage.settings().timer.focus_minutes;
                self.timer.set_duration(duration);
                self.timer.start().await;
                self.ctx.screen = AppScreen::Timer;
            }
            TimerState::Running => {
                self.timer.pause().await;
            }
            TimerState::Paused => {
                self.timer.resume().await;
            }
            TimerState::Completed => {
                self.complete_session().await;
            }
            TimerState::Interrupted => {
                self.timer.reset();
            }
        }
    }

    async fn stop_timer(&mut self) {
        self.timer.stop().await;
        let interrupted = Session::new(
            SessionType::Focus,
            self.storage.settings().timer.focus_minutes,
            None,
        );
        if let Err(e) = self.storage.add_session(interrupted).await {
            tracing::warn!("Failed to save interrupted session: {}", e);
        }
        self.analytics = Analytics::from_sessions(self.storage.sessions());
        self.timer.reset();
    }

    async fn complete_session(&mut self) {
        let mut session = Session::new(
            SessionType::Focus,
            self.storage.settings().timer.focus_minutes,
            None,
        );
        session.complete();
        self.sessions_done_today += 1;

        if let Err(e) = self.storage.add_session(session.clone()).await {
            tracing::warn!("Failed to save session: {}", e);
        }

        self.progress.add_session(session);
        self.analytics = Analytics::from_sessions(self.storage.sessions());

        // Auto-start break logic
        let settings = &self.storage.settings().timer;
        let is_long_break =
            self.sessions_done_today % settings.sessions_until_long_break == 0;

        let break_minutes = if is_long_break {
            settings.long_break_minutes
        } else {
            settings.short_break_minutes
        };

        let break_type = if is_long_break {
            "Long Break"
        } else {
            "Short Break"
        };

        self.timer = Box::new(PomodoroTimer::new(break_minutes, break_type.to_string()));
        if settings.auto_start_breaks {
            self.timer.start().await;
        }
        self.ctx.status_message = Some(format!(
            "Session complete! Starting {} ({} min)",
            break_type, break_minutes
        ));
    }

    async fn cycle_theme(&mut self) {
        let themes = ["nord", "dracula", "catppuccin", "monokai", "kitty"];
        let current = self.storage.settings().theme.to_lowercase();
        let next = themes
            .iter()
            .position(|t| t == &current)
            .map(|i| themes[(i + 1) % themes.len()])
            .unwrap_or("nord");
        self.storage.settings_mut().theme = next.to_string();
        self.ctx.set_theme(next);
        self.storage.save().await.ok();
        self.ctx.status_message = Some(format!("Theme: {}", next));
    }

    fn get_tasks_module(&mut self) -> Option<&mut TasksModule> {
        self.module_manager
            .get_mut("tasks")?
            .as_any_mut()
            .downcast_mut::<TasksModule>()
    }

    fn sync_tasks_to_storage(&mut self) {
        let tasks = self
            .module_manager
            .get_mut("tasks")
            .and_then(|m| m.as_any_mut().downcast_mut::<TasksModule>())
            .map(|tm| tm.tasks.clone())
            .unwrap_or_default();
        *self.storage.tasks_mut() = tasks;
    }

    async fn adjust_focus_duration(&mut self, delta: i32) {
        let current = self.storage.settings().timer.focus_minutes as i32;
        let new = (current + delta).clamp(1, 180) as u32;
        self.storage.settings_mut().timer.focus_minutes = new;
        self.storage.save().await.ok();
        self.ctx.status_message = Some(format!("Focus duration: {} min", new));
    }
}
