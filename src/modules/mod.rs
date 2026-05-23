pub mod tasks;
pub mod habits;
pub mod notes;

use std::any::Any;
use std::collections::HashMap;

pub type ModuleMap = HashMap<String, Box<dyn Module + Send>>;

pub trait Module: Send {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn widget_content(&self) -> Vec<String>;
}

pub struct ModuleManager {
    pub modules: ModuleMap,
}

impl ModuleManager {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
        }
    }

    pub fn register(&mut self, module: Box<dyn Module + Send>) {
        let name = module.name().to_string();
        self.modules.insert(name, module);
    }

    pub fn get(&self, name: &str) -> Option<&Box<dyn Module + Send>> {
        self.modules.get(name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Box<dyn Module + Send>> {
        self.modules.get_mut(name)
    }

    pub fn all_enabled(&self) -> Vec<&Box<dyn Module + Send>> {
        self.modules.values().filter(|m| m.enabled()).collect()
    }

    pub fn names(&self) -> Vec<&str> {
        self.modules.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ModuleManager {
    fn default() -> Self {
        Self::new()
    }
}
