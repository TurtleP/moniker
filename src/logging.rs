use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::PROJECT_DIRECTORIES;

const LOG_FILE_NAME: &str = "app.log";

pub fn init() -> WorkerGuard {
    let directory = PROJECT_DIRECTORIES.logging.clone();
    let appender = tracing_appender::rolling::daily(directory, LOG_FILE_NAME);
    let (writer, guard) = tracing_appender::non_blocking(appender);

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer().with_writer(writer).with_ansi(false))
        .init();

    guard
}
