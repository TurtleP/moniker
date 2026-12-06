use std::path::PathBuf;

use anyhow::{Result, bail};
use ratatui::widgets::ListState;

use crate::{
    files::{
        format,
        index::MatchIndex,
        scan::{FileEntry, scan},
    },
    matchers::SeriesMatch,
};

#[derive(Default)]
pub struct Workspace {
    files: Vec<FileEntry>,
    pub results: SeriesMatch,
    pub state: ListState,
    pub renamed: Vec<String>,
    index: MatchIndex,
    directory: PathBuf,
}

impl Workspace {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            state: ListState::default().with_selected(Some(0)),
            directory,
            ..Default::default()
        }
    }

    pub fn scan(&mut self) {
        self.files = scan(&self.directory);
        self.index = MatchIndex::new(&self.files);
    }

    pub fn rename_selected(&mut self, index: usize) -> Result<()> {
        let Some(episode) = self.renamed.get(index) else {
            bail!("No episode for this file.");
        };
        let Some(file) = self.files.get_mut(index) else {
            bail!("No such file.");
        };
        format::rename_file(file, episode)?;
        self.index = MatchIndex::new(&self.files);
        Ok(())
    }

    pub fn is_matched(&self, name: &str) -> bool {
        self.index.contains(name)
    }

    pub fn files(&self) -> Vec<FileEntry> {
        self.files.clone()
    }

    pub fn names(&self) -> Vec<String> {
        self.renamed.clone()
    }
}
