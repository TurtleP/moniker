use crate::matchers::{Backend, Series};

use anyhow::Result;
use reqwest::Client;

#[derive(Clone)]
pub struct TheTvdb;

impl Backend for TheTvdb {
    fn name(&self) -> &'static str {
        "TheTVDB"
    }

    async fn search(&self, _client: &Client, _query: &str) -> Result<Vec<Series>> {
        Ok(Vec::new())
    }
}
