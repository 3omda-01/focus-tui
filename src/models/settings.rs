use chrono::Local;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimerSettings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub sessions_until_long_break: u32,
    pub auto_start_breaks: bool,
    pub auto_start_focus: bool,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            sessions_until_long_break: 4,
            auto_start_breaks: false,
            auto_start_focus: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyGoal {
    pub predicted_hours: f64,
    pub date: String,
}

impl DailyGoal {
    pub fn new(predicted_hours: f64) -> Self {
        let date = Local::now().format("%Y-%m-%d").to_string();
        Self {
            predicted_hours,
            date,
        }
    }

    pub fn progress(&self, completed_seconds: u64) -> f64 {
        let target_seconds = self.predicted_hours * 3600.0;
        if target_seconds <= 0.0 {
            return 0.0;
        }
        (completed_seconds as f64 / target_seconds).clamp(0.0, 1.0)
    }

    pub fn remaining_seconds(&self, completed_seconds: u64) -> f64 {
        let target_seconds = self.predicted_hours * 3600.0;
        (target_seconds - completed_seconds as f64).max(0.0)
    }

    pub fn is_complete(&self, completed_seconds: u64) -> bool {
        self.progress(completed_seconds) >= 1.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub timer: TimerSettings,
    pub daily_goal: Option<DailyGoal>,
    pub theme: String,
    pub notifications: bool,
    pub sound_enabled: bool,
    pub minimize_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            timer: TimerSettings::default(),
            daily_goal: None,
            theme: "nord".to_string(),
            notifications: true,
            sound_enabled: false,
            minimize_to_tray: false,
        }
    }
}
