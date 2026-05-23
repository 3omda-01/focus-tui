use super::Module;
use std::any::Any;

pub struct HabitsModule {
    name: String,
    description: String,
    enabled: bool,
    habits: Vec<Habit>,
}

pub struct Habit {
    pub id: String,
    pub name: String,
    pub streak: u32,
    pub done_today: bool,
}

impl HabitsModule {
    pub fn new() -> Self {
        Self {
            name: "habits".to_string(),
            description: "Daily habit tracker".to_string(),
            enabled: true,
            habits: Vec::new(),
        }
    }
}

impl Default for HabitsModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for HabitsModule {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn enabled(&self) -> bool {
        self.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn widget_content(&self) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(" Habits:".to_string());
        for habit in self.habits.iter() {
            let status = if habit.done_today {
                "\u{2713}"
            } else {
                "\u{25CB}"
            };
            lines.push(format!(
                " {} {} ({} day streak)",
                status, habit.name, habit.streak
            ));
        }
        lines
    }
}
