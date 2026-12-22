use std::{path::PathBuf, sync::LazyLock};

mod app;

mod files;
mod keys;
mod ui;

mod config;
mod logging;
mod matchers;

use anyhow::{Context, Result};
use clap::Parser;
use directories::ProjectDirs;

use crate::config::Config;

#[derive(Parser)]
struct Cli {
    // Directory to load files from
    #[arg(long, default_value = ".")]
    dir: PathBuf,
    // Open the config directory
    #[arg(long)]
    open_config: bool,
    // Open the cache directory
    #[arg(long)]
    open_cache: bool,
    // Check health
    #[arg(long)]
    health: bool,
}

pub struct AppDirectory {
    pub cache: PathBuf,
    pub logging: PathBuf,
    pub config: PathBuf,
}

impl AppDirectory {
    pub fn new(directories: ProjectDirs) -> Self {
        Self {
            cache: directories.cache_dir().into(),
            logging: PathBuf::from("logs"),
            config: directories.config_dir().into(),
        }
    }
}

const APPPLICATION_NAME: &str = env!("CARGO_PKG_NAME");
pub static PROJECT_DIRECTORIES: LazyLock<AppDirectory> = LazyLock::new(|| {
    let Some(directories) = ProjectDirs::from("", "", APPPLICATION_NAME) else {
        panic!("Cannot determine project directories.");
    };
    AppDirectory::new(directories)
});

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.health {
        Config::load().context("Health check failed")?;
        println!("Health OK.");
        return Ok(());
    }

    let _guard = logging::init();

    if cli.open_config {
        opener::open(&PROJECT_DIRECTORIES.config)?;
        return Ok(());
    }

    if cli.open_cache {
        opener::open(&PROJECT_DIRECTORIES.cache)?;
        return Ok(());
    }

    let mut app = app::Application::new(cli.dir)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    ratatui::run(|terminal| runtime.block_on(app.run(terminal)))
}
