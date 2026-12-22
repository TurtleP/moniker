use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::PROJECT_DIRECTORIES;

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub format: String,
    pub thetvdb_key: Option<String>,
    pub anidb_key: Option<String>,
}

const ENV_FILENAME: &str = ".env";
const DEFAULT_FORMAT: &str = "{n} - {s00e00} - {t}";

impl Default for Config {
    fn default() -> Self {
        Self {
            format: String::from(DEFAULT_FORMAT),
            thetvdb_key: None,
            anidb_key: None,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        std::fs::create_dir_all(&PROJECT_DIRECTORIES.config)?;
        let filepath = PROJECT_DIRECTORIES.config.join(ENV_FILENAME);
        if !filepath.exists() {
            Self::write_defaults(&PROJECT_DIRECTORIES.config)?;
        }
        dotenvy::from_filename(filepath)?;
        Ok(envy::from_env::<Config>()?)
    }

    fn write_defaults(path: &Path) -> Result<()> {
        let config = Self::default();
        if let Some(path) = path.parent() {
            std::fs::create_dir_all(path)?;
        }
        serde_envfile::to_file(path, &config)?;
        Ok(())
    }
}
