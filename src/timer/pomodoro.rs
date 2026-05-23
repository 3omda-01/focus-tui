use super::{TimerEngine, TimerState};
use chrono::Duration;
use std::time::Instant;
use tokio::sync::watch;

pub struct PomodoroTimer {
    state: TimerState,
    session_type: String,
    duration_minutes: u32,
    target_duration_secs: u64,
    segment_start: Option<Instant>,
    elapsed_before_pause: u64,
    tx: watch::Sender<TimerState>,
}

impl PomodoroTimer {
    pub fn new(duration_minutes: u32, session_type: String) -> Self {
        let (tx, _) = watch::channel(TimerState::Idle);
        Self {
            state: TimerState::Idle,
            session_type,
            duration_minutes,
            target_duration_secs: duration_minutes as u64 * 60,
            segment_start: None,
            elapsed_before_pause: 0,
            tx,
        }
    }

    pub async fn start(&mut self) {
        self.state = TimerState::Running;
        self.segment_start = Some(Instant::now());
        self.elapsed_before_pause = 0;
        let _ = self.tx.send(self.state);

    }

    pub async fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
            self.elapsed_before_pause += self.current_segment_secs();
            self.segment_start = None;
            let _ = self.tx.send(self.state);

        }
    }

    pub async fn resume(&mut self) {
        if self.state == TimerState::Paused {
            self.state = TimerState::Running;
            self.segment_start = Some(Instant::now());
            let _ = self.tx.send(self.state);

        }
    }

    pub async fn stop(&mut self) {
        if self.state == TimerState::Running || self.state == TimerState::Paused {
            self.state = TimerState::Interrupted;
            let _ = self.tx.send(self.state);

        }
    }

    fn current_segment_secs(&self) -> u64 {
        self.segment_start
            .map(|start| start.elapsed().as_secs())
            .unwrap_or(0)
    }

    fn elapsed_secs(&self) -> u64 {
        self.elapsed_before_pause + self.current_segment_secs()
    }

    pub fn reset(&mut self) {
        self.state = TimerState::Idle;
        self.segment_start = None;
        self.elapsed_before_pause = 0;
        let _ = self.tx.send(self.state);
    }

    pub fn set_duration(&mut self, minutes: u32) {
        self.duration_minutes = minutes;
        self.target_duration_secs = minutes as u64 * 60;
    }

    pub fn tick(&mut self) -> bool {
        if self.state != TimerState::Running {
            return false;
        }
        if self.elapsed_secs() >= self.target_duration_secs {
            self.state = TimerState::Completed;
            let _ = self.tx.send(self.state);

            return true;
        }
        false
    }
}

impl TimerEngine for PomodoroTimer {
    fn state(&self) -> TimerState {
        self.state
    }

    fn elapsed(&self) -> Duration {
        Duration::seconds(self.elapsed_secs() as i64)
    }

    fn remaining(&self) -> Duration {
        let total = Duration::minutes(self.duration_minutes as i64);
        total - self.elapsed()
    }

    fn total_duration(&self) -> Duration {
        Duration::minutes(self.duration_minutes as i64)
    }

    fn progress(&self) -> f64 {
        if self.target_duration_secs <= 0 {
            return 0.0;
        }
        (self.elapsed_secs() as f64 / self.target_duration_secs as f64).clamp(0.0, 1.0)
    }

    fn session_type(&self) -> &str {
        &self.session_type
    }

    fn subscribe(&self) -> watch::Receiver<TimerState> {
        self.tx.subscribe()
    }
}
