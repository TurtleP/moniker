use anyhow::Result;
use sanitize_filename::sanitize;
use walkdir::WalkDir;

use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

use crate::{PROJECT_DIRECTORIES, files::index::MatchIndex, matchers::SeriesMatch};

struct CachedSeries {
    name: String,
    data: SeriesMatch,
    saved_at: SystemTime,
}

impl CachedSeries {
    pub fn new(data: SeriesMatch, saved_at: SystemTime) -> Self {
        let name = MatchIndex::normalize(&data.series.to_string());
        Self {
            name,
            data,
            saved_at,
        }
    }

    pub fn is_stale(&self, ttl: Duration) -> bool {
        self.saved_at.elapsed().map_or(true, |age| age > ttl)
    }
}

#[derive(Default)]
pub struct SeriesCache {
    dir: PathBuf,
    index: Vec<CachedSeries>,
}

impl SeriesCache {
    const TTL: Duration = Duration::from_secs(60 * 60 * 24 * 14);

    pub fn load() -> Result<Self> {
        let dir = PROJECT_DIRECTORIES.cache.clone();
        let mut index = Vec::new();
        if !dir.exists() {
            return Ok(Self { dir, index });
        }
        let walkdir = WalkDir::new(&dir)
            .sort_by_file_name()
            .into_iter()
            .filter_map(|f| f.ok())
            .filter(|e| e.file_type().is_file());
        for file_entry in walkdir {
            let Ok(text) = std::fs::read_to_string(file_entry.path()) else {
                continue;
            };
            let Ok(data) = serde_json::from_str::<SeriesMatch>(&text) else {
                continue;
            };
            let saved_at = file_entry.metadata()?.modified()?;
            index.push(CachedSeries::new(data, saved_at));
        }
        Ok(Self { dir, index })
    }

    fn is_match(query: &str, name: &str) -> bool {
        if name.contains(query) {
            return true;
        }
        strsim::jaro_winkler(query, name) >= 0.85
            || name
                .split(' ')
                .any(|w| strsim::jaro_winkler(query, w) >= 0.88)
    }

    /// Search the cache for a title
    pub fn search(&self, query: &str) -> Vec<SeriesMatch> {
        let q = MatchIndex::normalize(query);
        self.index
            .iter()
            .filter(|c| Self::is_match(&q, &c.name))
            .map(|c| c.data.clone())
            .collect()
    }

    fn needs_overwrite(cached: &CachedSeries, name: &String) -> bool {
        cached.name == *name && !cached.is_stale(Self::TTL)
    }

    pub fn save(&mut self, series_match: SeriesMatch) -> Result<()> {
        let name = MatchIndex::normalize(&series_match.series.to_string());
        if self.index.iter().any(|c| Self::needs_overwrite(c, &name)) {
            return Ok(());
        }

        let filename = sanitize(format!("{}.json", series_match.series));
        let path = self.dir.join(filename);

        std::fs::create_dir_all(&self.dir)?;
        std::fs::write(&path, serde_json::to_string_pretty(&series_match)?)?;

        let saved_at = path
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or_else(|_| SystemTime::now());

        let entry = CachedSeries::new(series_match, saved_at);
        match self.index.iter_mut().find(|c| c.name == entry.name) {
            Some(existing) => *existing = entry,
            None => self.index.push(entry),
        }
        Ok(())
    }
}
