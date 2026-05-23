use chrono::{DateTime, Duration, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SessionType {
    Focus,
    ShortBreak,
    LongBreak,
}

impl SessionType {
    pub fn label(&self) -> &str {
        match self {
            SessionType::Focus => "Focus",
            SessionType::ShortBreak => "Short Break",
            SessionType::LongBreak => "Long Break",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub session_type: SessionType,
    pub started_at: DateTime<Local>,
    pub ended_at: Option<DateTime<Local>>,
    pub duration_minutes: u32,
    pub duration_actual_seconds: u64,
    pub completed: bool,
    pub interrupted: bool,
    pub subject: Option<String>,
    pub notes: Option<String>,
}

impl Session {
    pub fn new(session_type: SessionType, duration_minutes: u32, subject: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            session_type,
            started_at: Local::now(),
            ended_at: None,
            duration_minutes,
            duration_actual_seconds: 0,
            completed: false,
            interrupted: false,
            subject,
            notes: None,
        }
    }

    pub fn complete(&mut self) {
        self.completed = true;
        self.ended_at = Some(Local::now());
        self.duration_actual_seconds = self
            .started_at
            .signed_duration_since(Local::now())
            .num_seconds()
            .unsigned_abs();
    }

    pub fn interrupt(&mut self) {
        self.interrupted = true;
        self.ended_at = Some(Local::now());
        self.duration_actual_seconds = self
            .started_at
            .signed_duration_since(Local::now())
            .num_seconds()
            .unsigned_abs();
    }

    pub fn elapsed(&self) -> Duration {
        let end = self.ended_at.unwrap_or_else(Local::now);
        end - self.started_at
    }

    pub fn progress_ratio(&self) -> f64 {
        let total_secs = self.duration_minutes as f64 * 60.0;
        let elapsed_secs = self.elapsed().num_seconds() as f64;
        (elapsed_secs / total_secs).clamp(0.0, 1.0)
    }
}
