use std::collections::HashSet;

use super::scan::FileEntry;

#[derive(Default)]
pub struct MatchIndex {
    database: HashSet<String>,
}

impl MatchIndex {
    pub fn new(files: &[FileEntry]) -> Self {
        let database = files
            .iter()
            .filter_map(|f| f.path.file_stem()?.to_str())
            .map(Self::normalize)
            .collect();
        Self { database }
    }

    pub fn normalize(s: &str) -> String {
        s.chars()
            .flat_map(char::to_lowercase)
            .filter(|c| c.is_alphanumeric())
            .collect()
    }

    pub fn matches(&self, name: &str) -> bool {
        let name = Self::normalize(name);
        self.database.contains(&name)
    }
}
