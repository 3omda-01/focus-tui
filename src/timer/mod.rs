pub mod pomodoro;

use chrono::Duration;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::watch;

pub type SharedTimer = Arc<Mutex<Box<dyn TimerEngine + Send>>>;

pub trait TimerEngine {
    fn state(&self) -> TimerState;
    fn elapsed(&self) -> Duration;
    fn remaining(&self) -> Duration;
    fn total_duration(&self) -> Duration;
    fn progress(&self) -> f64;
    fn session_type(&self) -> &str;
    fn subscribe(&self) -> watch::Receiver<TimerState>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerState {
    Idle,
    Running,
    Paused,
    Completed,
    Interrupted,
}

impl TimerState {
    pub fn label(&self) -> &str {
        match self {
            TimerState::Idle => "Idle",
            TimerState::Running => "Running",
            TimerState::Paused => "Paused",
            TimerState::Completed => "Completed",
            TimerState::Interrupted => "Interrupted",
        }
    }
}
