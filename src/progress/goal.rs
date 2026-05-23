use chrono::Local;
use serde::{Deserialize, Serialize};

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
