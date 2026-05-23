pub mod layout;
pub mod screens;
pub mod widgets;

use crate::utils::themes::{self, Theme};

pub enum AppScreen {
    Dashboard,
    Timer,
    Stats,
    Settings,
    GoalConfig,
    TaskInput,
}

pub enum InputMode {
    Normal,
    Editing,
}

pub struct TuiContext {
    pub screen: AppScreen,
    pub theme: Theme,
    pub input_mode: InputMode,
    pub should_quit: bool,
    pub status_message: Option<String>,
}

impl TuiContext {
    pub fn new(theme_name: &str) -> Self {
        Self {
            screen: AppScreen::Dashboard,
            theme: themes::get_theme(theme_name).clone(),
            input_mode: InputMode::Normal,
            should_quit: false,
            status_message: None,
        }
    }

    pub fn set_theme(&mut self, name: &str) {
        self.theme = themes::get_theme(name).clone();
    }
}
