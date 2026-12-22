use anyhow::Result;
use itertools::Itertools;
use reqwest::Client;
use serde::Deserialize;
use tracing::info;

use super::{Backend, Episode, Series, models::year_from_date};

#[derive(Clone, Copy)]
pub struct TVMaze;

const TVMAZE_API_URL: &str = "https://api.tvmaze.com";

#[derive(Deserialize)]
struct SearchHit {
    show: TvMazeShow,
}

#[derive(Deserialize)]
struct TvMazeShow {
    name: String,
    id: u64,
    #[serde(default, deserialize_with = "year_from_date")]
    premiered: Option<u16>,
}

#[derive(Deserialize)]
struct TvMazeEpisode {
    name: String,
    number: u16,
    season: u16,
}

impl From<TvMazeEpisode> for Episode {
    fn from(value: TvMazeEpisode) -> Self {
        Self {
            name: value.name,
            number: value.number,
            season: value.season,
        }
    }
}

impl TVMaze {
    async fn get_series_id(&self, client: &Client, query: &str) -> Result<Vec<TvMazeShow>> {
        info!("Searching for show: {query}");
        let mut url = reqwest::Url::parse(&format!("{TVMAZE_API_URL}/search/shows"))?;
        url.query_pairs_mut().append_pair("q", query);

        let hits = client.get(url);
        let results: Vec<SearchHit> = hits.send().await?.error_for_status()?.json().await?;
        Ok(results.into_iter().map(|h| h.show.into()).collect())
    }

    async fn get_show_episodes(&self, client: &Client, show_id: u64) -> Result<Vec<TvMazeEpisode>> {
        let url = reqwest::Url::parse(&format!("{TVMAZE_API_URL}/shows/{show_id}/episodes"))?;
        let episodes: Vec<TvMazeEpisode> = client.get(url).send().await?.json().await?;
        Ok(episodes)
    }
}

impl Backend for TVMaze {
    fn name(&self) -> &'static str {
        "TVmaze"
    }

    async fn search(&self, client: &Client, query: &str) -> Result<Vec<Series>> {
        let shows = self.get_series_id(client, query).await?;
        let mut results = Vec::new();
        info!("Found {} results", shows.len());

        for series in shows {
            let series_id = series.id;
            let episodes = self.get_show_episodes(client, series_id).await?;
            results.push(Series::new(
                series.name,
                series.premiered,
                &episodes.into_iter().map(|e| Episode::from(e)).collect_vec(),
            ));
        }
        Ok(results)
    }
}
