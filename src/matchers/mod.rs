use anyhow::Result;
use reqwest::Client;

pub mod provider;

mod anidb;
mod models;
mod thetvdb;
mod tvmaze;

pub use models::{Episode, Series, SeriesMatch};

pub trait Backend {
    fn name(&self) -> &'static str;
    async fn search(&self, client: &Client, query: &str) -> Result<Vec<SeriesMatch>>;
}
