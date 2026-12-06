use anyhow::Result;
use reqwest::Client;

use crate::matchers::{Backend, SeriesMatch, anidb::AniDb, thetvdb::TheTvdb, tvmaze::TVMaze};

#[derive(Clone)]
pub enum Provider {
    TVMaze(TVMaze),
    TheTvdb(TheTvdb),
    AniDb(AniDb),
}

impl Default for Provider {
    fn default() -> Self {
        Provider::TVMaze(TVMaze)
    }
}

impl Provider {
    pub const ALL: [Provider; 3] = [
        Provider::TVMaze(TVMaze),
        Provider::TheTvdb(TheTvdb),
        Provider::AniDb(AniDb),
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::TVMaze(s) => s.name(),
            Self::TheTvdb(s) => s.name(),
            Self::AniDb(s) => s.name(),
        }
    }

    pub async fn search(&self, client: &Client, query: &str) -> Result<Vec<SeriesMatch>> {
        match self {
            Self::TVMaze(s) => s.search(client, query).await,
            Self::TheTvdb(s) => s.search(client, query).await,
            Self::AniDb(s) => s.search(client, query).await,
        }
    }
}
