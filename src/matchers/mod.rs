use std::fmt::Display;

use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Deserializer, Serialize};

pub mod provider;

mod anidb;
mod thetvdb;
mod tvmaze;

pub fn year_from_date<'de, D>(deserializer: D) -> Result<Option<u16>, D::Error>
where
    D: Deserializer<'de>,
{
    let date: Option<String> = Option::deserialize(deserializer)?;
    Ok(date.and_then(|d| d.get(..4)?.parse().ok()))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Series {
    pub name: String,
    pub id: u64,
    pub year: Option<u16>,
}

impl Display for Series {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.year {
            Some(year) => write!(f, "{} ({year})", self.name),
            None => write!(f, "{}", self.name),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub name: String,
    pub number: u16,
    pub season: u16,
}

impl Display for Episode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "S{:02}E{:02} - {}", self.season, self.number, self.name)
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct SeriesMatch {
    pub series: Series,
    pub episodes: Vec<Episode>,
}

impl Display for SeriesMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.series.name)
    }
}

pub trait Backend {
    fn name(&self) -> &'static str;
    async fn search(&self, client: &Client, query: &str) -> Result<Vec<SeriesMatch>>;
}
