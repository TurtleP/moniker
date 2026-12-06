use anyhow::{Context, Result, bail};
use tracing::info;

use super::scan::FileEntry;
use crate::matchers::Episode;

use std::{ffi::OsString, fmt::Write};

pub fn render_name(format: &str, series_name: &str, episode: &Episode) -> String {
    let mut out = String::with_capacity(format.len() + 32);
    let mut remaining = format;

    while let Some(start) = remaining.find("{") {
        out.push_str(&remaining[..start]);
        let after = &remaining[start..];
        let Some(end) = after.find("}") else {
            out.push_str(after);
            return out;
        };
        match &after[..=end] {
            "{s00e00}" => {
                let _ = write!(out, "S{:02}E{:02}", episode.season, episode.number);
            }
            "{n}" => out.push_str(series_name),
            "{t}" => out.push_str(&episode.name),
            "{s}" => {
                let _ = write!(out, "{}", episode.season);
            }
            "{e}" => {
                let _ = write!(out, "{}", episode.number);
            }
            other => out.push_str(other),
        }
        remaining = &after[end + 1..];
    }
    out.push_str(remaining);
    out
}

pub fn rename_file(file: &mut FileEntry, episode: &str) -> Result<()> {
    let Some(extension) = file.path.extension() else {
        bail!("File '{file}' has no extension.");
    };

    let stem = sanitize_filename::sanitize(&episode);
    if stem.is_empty() {
        bail!("Episode name is empty after sanitizing");
    }

    let mut filename = OsString::from(stem);
    filename.push(".");
    filename.push(extension);

    let target = file.path.with_file_name(filename);
    if target == file.path || target.exists() {
        return Ok(());
    }

    std::fs::rename(&file.path, &target).with_context(|| format!("renaming {file}"))?;
    info!("Successfully Renamed {file} -> {target:#?}");
    file.path = target;
    Ok(())
}
