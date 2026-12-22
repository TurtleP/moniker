use std::fmt::Display;

use serde::{Deserialize, Deserializer, Serialize};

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
    pub year: Option<u16>,
    pub episodes: Vec<Episode>,
}

impl Series {
    pub fn new(name: impl ToString, year: Option<u16>, episodes: &[Episode]) -> Self {
        Self {
            name: name.to_string(),
            year,
            episodes: episodes.to_vec(),
        }
    }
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

impl Episode {
    pub fn matches(&self, local: &str) -> bool {
        let local = local.to_lowercase();
        let tag = format!("s{:02}e{:02}", self.season, self.number);
        let name = self.name.to_lowercase();
        local.contains(&tag) || (!name.is_empty() && local.contains(&name))
    }
}

impl Display for Episode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "S{:02}E{:02} - {}", self.season, self.number, self.name)
    }
}
