# moniker

`moniker` is a terminal user interface (TUI) for matching local television episode files with online metadata and renaming them consistently.

It recursively discovers video files, searches TVMaze for a series, matches the returned episodes to local filenames, previews the resulting names, and can rename selected files or all matched files.

## Features

- Interactive file and series selection
- Series and episode lookup through TVMaze, TheTVDB, and AniDB
- Configurable output filename format
- Rename one selected file or all scanned files
- Fourteen-day local cache for previously fetched series

## Requirements

- Rust stable and Cargo
- Network access for searches that are not already cached

### Command-line options

| Option          | Description                                          |
| --------------- | ---------------------------------------------------- |
| `--dir <PATH>`  | Directory to scan; defaults to the current directory |
| `--open-config` | Open the operating system's configuration directory  |
| `--open-cache`  | Open the operating system's cache directory          |
| `--health`      | Check application health                             |

## Keyboard controls

| Key       | Action                                              |
| --------- | --------------------------------------------------- |
| `↑`       | Select the previous file or item                    |
| `↓`       | Select the next file or item                        |
| `/`       | Search for a series                                 |
| `s`       | Select a metadata provider                          |
| `r`       | Rename the selected file using the previewed name   |
| `a`       | Rename all scanned files that have a previewed name |
| `?`       | Toggle the help popup                               |
| `Enter`   | Confirm a dialog selection                          |
| `Esc`/`q` | Cancel or close a dialog                            |
| `q`       | Quit the application                                |

## Configuration

On first launch, `moniker` creates a `.env` file in the operating system's user configuration directory for the application name `moniker`. Use `--open-config` to open that directory.

The generated defaults are equivalent to:

```dotenv
FORMAT="{n} - {s00e00} - {t}"
THETVDB_KEY=""
ANIDB_KEY=""
```

The provider keys are reserved for the TheTVDB and AniDB integrations. Those providers are selectable in the UI, but their search implementations currently return no results; TVMaze is the working default provider and does not require a key.

The `FORMAT` value supports these placeholders:

| Placeholder | Meaning                              |
| ----------- | ------------------------------------ |
| `{n}`       | Series name                          |
| `{s00e00}`  | Season and episode, such as `S02E03` |
| `{s}`       | Season number                        |
| `{e}`       | Episode number                       |
| `{t}`       | Episode title                        |

For example, the default format produces:

```text
Example Show - S02E03 - Episode Title.mkv
```

## Matching and cache

The scanner uses file-type detection to find video files rather than a configurable extension list. After a series search, episodes are matched to local filenames by a season/episode marker such as `S02E03` or by the episode title.

Fetched series are stored as JSON in the operating system's cache directory for `moniker` and reused for up to 14 days. Use `--open-cache` to open that directory. Searches use normalized and fuzzy matching against cached series names.

## Logging

Logs are written to `logs/` in the current working directory. A daily rolling log file is created there, and the `RUST_LOG` environment variable controls the log level when set.

## Development

Format and check the project with:

```text
cargo fmt --check
cargo check
```

Run the application with:

```text
cargo run
```
