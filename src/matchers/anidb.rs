use super::{Backend, Series};

use anyhow::Result;
use reqwest::Client;

#[derive(Default, Clone, Copy)]
pub struct AniDb;

impl Backend for AniDb {
    fn name(&self) -> &'static str {
        "AniDB"
    }

    async fn search(&self, _client: &Client, _query: &str) -> Result<Vec<Series>> {
        Ok(Vec::new())
    }
}
