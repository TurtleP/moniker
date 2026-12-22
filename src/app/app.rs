use std::{path::PathBuf, time::Duration};

use anyhow::Result;
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};
use reqwest::Client;
use tracing::error;

use super::cache::SeriesCache;
use crate::{
    config::Config,
    files::{
        format,
        workspace::{RenameEntry, Workspace},
    },
    keys::{action::Action, bindings},
    matchers::{Series, provider::Provider},
    ui::{
        layout::AppLayout,
        popup::{PopupKind, PopupResult, manager::PopupManager},
        ui,
    },
};

#[derive(Default)]
pub struct Application {
    client: Client,
    workspace: Workspace,
    popup: PopupManager,
    provider: Provider,
    config: Config,
    cache: SeriesCache,
    exit: bool,
}

static USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);
static TIMEOUT: Duration = Duration::from_secs(5);

impl Application {
    pub fn new(directory: PathBuf) -> Result<Self> {
        let config = Config::load()?;
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()?;
        let cache = SeriesCache::load()?;
        Ok(Self {
            client,
            workspace: Workspace::new(directory),
            config,
            cache,
            ..Default::default()
        })
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.workspace.scan();
        while !self.exit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events().await?;
        }
        Ok(())
    }

    fn apply_series(&mut self, series: Series) {
        let series_name = series.name.clone();
        let renamed = series
            .episodes
            .iter()
            .filter_map(|episode| {
                let file = self.workspace.file_for(episode)?;
                let renamed = format::render_name(&self.config.format, &series_name, episode);
                Some(RenameEntry::new(file, renamed))
            })
            .collect();
        if let Err(e) = self.cache.save(series.clone()) {
            error!("Failed to cache {series_name} ({e:#})");
        }
        self.workspace.renamed = renamed;
        self.workspace.results = series;
    }

    fn handle_series_results(&mut self, mut results: Vec<Series>) {
        match results.len() {
            0 => self.popup.open(PopupKind::info("No results found.")),
            1 => self.apply_series(results.remove(0)),
            _ => self.popup.open(PopupKind::SeriesMatch(results)),
        }
    }

    async fn lookup(&mut self, query: &str) -> Result<Vec<Series>> {
        let cached = self.cache.search(query);
        if !cached.is_empty() {
            return Ok(cached);
        }
        self.provider.search(&self.client, query).await
    }

    async fn handle_popup_result(&mut self, result: PopupResult) -> Result<()> {
        match result {
            PopupResult::Provider(p) => self.provider = p,
            PopupResult::SeriesMatch(s) => self.apply_series(s),
            PopupResult::Query(query) => match self.lookup(&query).await {
                Ok(results) => self.handle_series_results(results),
                Err(e) => {
                    error!("Search failed for '{query}': {e:#}");
                    self.popup.open(PopupKind::error("Failed to fetch data."));
                }
            },
            _ => {}
        }
        Ok(())
    }

    async fn handle_events(&mut self) -> Result<()> {
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            if self.popup.is_open() {
                let result = self.popup.keypressed(&key);
                self.handle_popup_result(result).await?;
                return Ok(());
            }
            if let Some(action) = bindings::action_for(key.code) {
                self.keypressed(action)?;
            }
        }
        Ok(())
    }

    fn keypressed(&mut self, action: Action) -> Result<()> {
        match action {
            Action::Quit => self.exit = true,
            Action::ShowHelp => self.popup.open(PopupKind::Help),
            Action::ChangeSource => self.popup.open(PopupKind::Provider),
            Action::QuerySearch => self.popup.open(PopupKind::Query),
            Action::MoveDown => self.workspace.state.select_next(),
            Action::MoveUp => self.workspace.state.select_previous(),
            Action::RenameFile => {
                let Some(index) = self.workspace.state.selected() else {
                    return Ok(());
                };
                if let Err(e) = self.workspace.rename_selected(index) {
                    self.popup.open(PopupKind::error(e));
                }
            }
            Action::RenameAllFiles => {
                let mut errors = Vec::new();
                for index in 0..self.workspace.files().len() {
                    if let Err(e) = self.workspace.rename_selected(index) {
                        error!("Failed to rename file {e}");
                        errors.push(e);
                    }
                }
                let len = self.workspace.files().len();
                let renamed = len - errors.len();
                let message = format!("Renamed {renamed}/{len} files.");
                self.popup.open(PopupKind::info(message));
            }
            _ => {}
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let layout = AppLayout::new(frame.area());
        ui::render(frame, &layout, &mut self.workspace, &self.provider);
        if self.popup.is_open() {
            self.popup.render(frame);
        }
    }
}
