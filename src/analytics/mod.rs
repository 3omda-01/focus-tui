use chrono::Duration;
use chrono::{Local, NaiveDate};
use std::collections::HashMap;

use crate::models::{Session, SessionType};

#[derive(Debug, Clone, Default)]
pub struct DailyStats {
    pub date: String,
    pub total_focus_seconds: u64,
    pub sessions_completed: u32,
    pub sessions_interrupted: u32,
    pub goals_met: bool,
    pub productivity_score: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Analytics {
    pub daily_stats: HashMap<String, DailyStats>,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub total_focus_seconds_all_time: u64,
    pub total_sessions_all_time: u32,
}

impl Analytics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_sessions(sessions: &[Session]) -> Self {
        let mut analytics = Analytics::new();
        analytics.process_sessions(sessions);
        analytics
    }

    pub fn process_sessions(&mut self, sessions: &[Session]) {
        self.daily_stats.clear();
        self.total_focus_seconds_all_time = 0;
        self.total_sessions_all_time = 0;

        for session in sessions {
            let date = session.started_at.format("%Y-%m-%d").to_string();
            let entry = self.daily_stats.entry(date.clone()).or_default();
            entry.date = date;

            if session.session_type == SessionType::Focus {
                if session.completed {
                    entry.total_focus_seconds += session.duration_actual_seconds;
                    entry.sessions_completed += 1;
                    self.total_focus_seconds_all_time += session.duration_actual_seconds;
                    self.total_sessions_all_time += 1;
                } else if session.interrupted {
                    entry.sessions_interrupted += 1;
                    self.total_sessions_all_time += 1;
                }
            }
        }

        self.calculate_productivity_scores();
        self.calculate_streaks();
    }

    fn calculate_productivity_scores(&mut self) {
        for (_, stats) in self.daily_stats.iter_mut() {
            let hours = stats.total_focus_seconds as f64 / 3600.0;
            stats.productivity_score = (hours * 15.0).min(100.0);
        }
    }

    fn calculate_streaks(&mut self) {
        let mut dates: Vec<NaiveDate> = self
            .daily_stats
            .keys()
            .filter_map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .collect();
        dates.sort();
        dates.dedup();

        if dates.is_empty() {
            return;
        }

        let mut current = 0u32;
        let mut longest = 0u32;
        let today = Local::now().date_naive();
        let mut check_date = today;

        let mut seen = std::collections::HashSet::new();
        for d in &dates {
            seen.insert(*d);
        }

        while seen.contains(&check_date) {
            current += 1;
            check_date -= Duration::days(1);
            if current == 365 {
                break;
            }
        }

        let mut run = 0u32;
        let mut prev = dates.first().copied().unwrap();
        for &d in &dates {
            if d == prev || d == prev + chrono::Duration::days(1) {
                run += 1;
            } else {
                run = 1;
            }
            longest = longest.max(run);
            prev = d;
        }

        self.current_streak = current;
        self.longest_streak = longest;
    }

    pub fn today_stats(&self) -> Option<&DailyStats> {
        let today = Local::now().format("%Y-%m-%d").to_string();
        self.daily_stats.get(&today)
    }

    pub fn productiviy_score_today(&self) -> f64 {
        self.today_stats()
            .map(|s| s.productivity_score)
            .unwrap_or(0.0)
    }

    pub fn weekly_focus_seconds(&self) -> Vec<(String, u64)> {
        let today = Local::now().date_naive();
        let mut week: Vec<(String, u64)> = Vec::new();
        for i in (0..7).rev() {
            let day = today - chrono::Duration::days(i);
            let key = day.format("%Y-%m-%d").to_string();
            let secs = self
                .daily_stats
                .get(&key)
                .map(|s| s.total_focus_seconds)
                .unwrap_or(0);
            week.push((day.format("%a").to_string(), secs));
        }
        week
    }

    pub fn streak_status(&self, session: &Session, sessions: &[Session]) -> bool {
        let today = session.started_at.format("%Y-%m-%d").to_string();
        sessions.iter().any(|s| {
            s.started_at.format("%Y-%m-%d").to_string() == today
                && s.completed
                && s.session_type == SessionType::Focus
        })
    }
}
