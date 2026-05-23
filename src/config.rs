use crate::models::AppSettings;
use color_eyre::Result;
use std::path::PathBuf;
use tokio::fs;

#[derive(Debug)]
pub struct Config {
    pub settings: AppSettings,
    pub config_path: PathBuf,
    pub data_dir: PathBuf,
}

impl Config {
    pub fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("focus-tui")
    }

    pub fn data_dir() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("focus-tui")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    pub async fn load() -> Result<Self> {
        let config_dir = Self::config_dir();
        let data_dir = Self::data_dir();
        let config_path = Self::config_path();

        fs::create_dir_all(&config_dir).await?;
        fs::create_dir_all(&data_dir).await?;

        let settings = if config_path.exists() {
            let contents = fs::read_to_string(&config_path).await?;
            toml::from_str(&contents)?
        } else {
            let default = AppSettings::default();
            let toml_string = toml::to_string_pretty(&default)?;
            fs::write(&config_path, &toml_string).await?;
            default
        };

        Ok(Self {
            settings,
            config_path,
            data_dir,
        })
    }

    pub async fn save(&self) -> Result<()> {
        let toml_string = toml::to_string_pretty(&self.settings)?;
        fs::write(&self.config_path, &toml_string).await?;
        Ok(())
    }
}
