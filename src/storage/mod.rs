use crate::models::{AppSettings, Session};
use crate::modules::tasks::Task;
use async_trait::async_trait;
use color_eyre::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct AppData {
    pub sessions: Vec<Session>,
    pub settings: AppSettings,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            settings: AppSettings::default(),
            tasks: Vec::new(),
        }
    }
}

#[async_trait]
pub trait Storage: Send + Sync {
    async fn load(&mut self) -> Result<()>;
    async fn save(&self) -> Result<()>;
    async fn add_session(&mut self, session: Session) -> Result<()>;
    fn sessions(&self) -> &[Session];
    fn sessions_mut(&mut self) -> &mut Vec<Session>;
    fn settings(&self) -> &AppSettings;
    fn settings_mut(&mut self) -> &mut AppSettings;
    fn tasks(&self) -> &[Task];
    fn tasks_mut(&mut self) -> &mut Vec<Task>;
}

pub struct JsonStorage {
    data: AppData,
    path: PathBuf,
}

impl JsonStorage {
    pub fn new(data_dir: PathBuf) -> Self {
        let mut path = data_dir;
        path.push("data.json");
        Self {
            data: AppData::default(),
            path,
        }
    }
}

#[async_trait]
impl Storage for JsonStorage {
    async fn load(&mut self) -> Result<()> {
        if self.path.exists() {
            let contents = fs::read_to_string(&self.path).await?;
            self.data = serde_json::from_str(&contents)?;
        }
        Ok(())
    }

    async fn save(&self) -> Result<()> {
        let contents = serde_json::to_string_pretty(&self.data)?;
        fs::write(&self.path, &contents).await?;
        Ok(())
    }

    async fn add_session(&mut self, session: Session) -> Result<()> {
        self.data.sessions.push(session);
        self.save().await?;
        Ok(())
    }

    fn sessions(&self) -> &[Session] {
        &self.data.sessions
    }

    fn sessions_mut(&mut self) -> &mut Vec<Session> {
        &mut self.data.sessions
    }

    fn settings(&self) -> &AppSettings {
        &self.data.settings
    }

    fn settings_mut(&mut self) -> &mut AppSettings {
        &mut self.data.settings
    }

    fn tasks(&self) -> &[Task] {
        &self.data.tasks
    }

    fn tasks_mut(&mut self) -> &mut Vec<Task> {
        &mut self.data.tasks
    }
}
