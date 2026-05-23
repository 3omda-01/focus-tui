use super::Module;
use std::any::Any;

pub struct NotesModule {
    name: String,
    description: String,
    enabled: bool,
    notes: Vec<Note>,
}

pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: String,
}

impl NotesModule {
    pub fn new() -> Self {
        Self {
            name: "notes".to_string(),
            description: "Quick notes and ideas".to_string(),
            enabled: true,
            notes: Vec::new(),
        }
    }
}

impl Default for NotesModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for NotesModule {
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
        lines.push(format!(" Notes: {}", self.notes.len()));
        for note in self.notes.iter().take(3) {
            let preview = if note.content.len() > 40 {
                format!("{}...", &note.content[..40])
            } else {
                note.content.clone()
            };
            lines.push(format!("  {}: {}", note.title, preview));
        }
        lines
    }
}
