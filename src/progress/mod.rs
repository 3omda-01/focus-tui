pub mod goal;

use crate::models::Session;

pub struct ProgressTracker {
    pub daily_goal: crate::models::DailyGoal,
    today_sessions: Vec<Session>,
}

impl ProgressTracker {
    pub fn new(predicted_hours: f64) -> Self {
        Self {
            daily_goal: crate::models::DailyGoal::new(predicted_hours),
            today_sessions: Vec::new(),
        }
    }

    pub fn with_sessions(predicted_hours: f64, sessions: Vec<Session>) -> Self {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let today_sessions: Vec<Session> = sessions
            .into_iter()
            .filter(|s| {
                s.started_at.format("%Y-%m-%d").to_string() == today
                    && s.session_type == crate::models::SessionType::Focus
                    && s.completed
            })
            .collect();
        Self {
            daily_goal: crate::models::DailyGoal::new(predicted_hours),
            today_sessions,
        }
    }

    pub fn completed_seconds(&self) -> u64 {
        self.today_sessions
            .iter()
            .map(|s| s.duration_actual_seconds)
            .sum()
    }

    pub fn progress(&self) -> f64 {
        self.daily_goal.progress(self.completed_seconds())
    }

    pub fn remaining_seconds(&self) -> f64 {
        self.daily_goal.remaining_seconds(self.completed_seconds())
    }

    pub fn remaining_hours(&self) -> f64 {
        self.remaining_seconds() / 3600.0
    }

    pub fn is_complete(&self) -> bool {
        self.daily_goal.is_complete(self.completed_seconds())
    }

    pub fn add_session(&mut self, session: Session) {
        if session.session_type == crate::models::SessionType::Focus && session.completed {
            self.today_sessions.push(session);
        }
    }

    pub fn sessions_count(&self) -> usize {
        self.today_sessions.len()
    }
}
