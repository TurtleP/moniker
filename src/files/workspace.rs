use std::path::PathBuf;

use anyhow::{Result, bail};
use ratatui::widgets::ListState;

use super::{
    format,
    index::MatchIndex,
    scan::{FileEntry, scan},
};
use crate::matchers::{Episode, Series};

#[derive(Default)]
pub struct RenameEntry {
    file: FileEntry,
    renamed: String,
}

impl RenameEntry {
    pub fn new(file: FileEntry, renamed: String) -> Self {
        Self { file, renamed }
    }
}

#[derive(Default)]
pub struct Workspace {
    files: Vec<FileEntry>,
    pub results: Series,
    pub state: ListState,
    pub renamed: Vec<RenameEntry>,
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

    pub fn file_for(&self, episode: &Episode) -> Option<FileEntry> {
        self.files()
            .iter()
            .find(|f| episode.matches(&f.to_string()))
            .cloned()
    }

    pub fn rename_selected(&mut self, index: usize) -> Result<()> {
        let Some(file) = self.files.get(index).cloned() else {
            bail!("No episode for this file.");
        };
        let Some(slot) = self.renamed.iter_mut().find(|r| r.file == file) else {
            bail!("No such file.");
        };
        let episode = slot.renamed.clone();
        format::rename_file(&mut self.files[index], &episode)?;
        slot.file = self.files[index].clone();
        self.index = MatchIndex::new(&self.files);
        Ok(())
    }

    pub fn is_matched(&self, name: &str) -> bool {
        self.index.matches(name)
    }

    pub fn files(&self) -> Vec<FileEntry> {
        self.files.clone()
    }

    pub fn names(&self) -> Vec<String> {
        self.renamed.iter().map(|r| r.renamed.clone()).collect()
    }
}
