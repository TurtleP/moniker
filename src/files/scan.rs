use infer::MatcherType;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Default, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub path: PathBuf,
}

impl std::fmt::Display for FileEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.path.file_stem() {
            Some(name) => write!(f, "{}", name.to_string_lossy()),
            None => write!(f, "{}", self.path.display()),
        }
    }
}

impl FileEntry {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

pub fn scan(directory: &Path) -> Vec<FileEntry> {
    WalkDir::new(&directory)
        .sort_by_file_name()
        .into_iter()
        .filter_map(|f| f.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let kind = infer::get_from_path(e.path()).ok().flatten()?;
            if kind.matcher_type() != MatcherType::Video {
                return None;
            }
            Some(FileEntry::new(e.path().to_path_buf()))
        })
        .collect()
}
