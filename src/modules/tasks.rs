use super::Module;
use serde::{Deserialize, Serialize};
use std::any::Any;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub priority: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TasksModule {
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub tasks: Vec<Task>,
}

impl TasksModule {
    pub fn new() -> Self {
        Self {
            name: "tasks".to_string(),
            description: "Task and TODO management".to_string(),
            enabled: true,
            tasks: Vec::new(),
        }
    }

    pub fn add_task(&mut self, title: String) {
        self.tasks.push(Task {
            id: Uuid::new_v4().to_string(),
            title,
            completed: false,
            priority: 0,
        });
    }

    pub fn toggle_task(&mut self, index: usize) -> Option<bool> {
        if let Some(task) = self.tasks.get_mut(index) {
            task.completed = !task.completed;
            Some(task.completed)
        } else {
            None
        }
    }

    pub fn remove_task(&mut self, index: usize) -> Option<Task> {
        if index < self.tasks.len() {
            Some(self.tasks.remove(index))
        } else {
            None
        }
    }

    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    pub fn completed_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.completed).count()
    }
}

impl Module for TasksModule {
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
        let done = self.completed_count();
        let total = self.task_count();
        lines.push(format!(
            " Tasks: {}/{} completed (A=add, Enter=toggle)",
            done, total
        ));
        for (i, task) in self.tasks.iter().enumerate().take(8) {
            let check = if task.completed {
                "\u{2713}"
            } else {
                "\u{25CB}"
            };
            let idx = if i < 9 {
                format!(" {}", i + 1)
            } else {
                (i + 1).to_string()
            };
            lines.push(format!(" {}.{} {}", idx, check, task.title));
        }
        if self.tasks.len() > 8 {
            lines.push(format!("  ... and {} more", self.tasks.len() - 8));
        }
        lines
    }
}
